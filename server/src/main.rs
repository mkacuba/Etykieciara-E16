#[path = "../../src-tauri/src/cups.rs"]
mod cups;
#[path = "../../src-tauri/src/geometry.rs"]
mod geometry;
#[path = "../../src-tauri/src/pwg.rs"]
mod pwg;

use axum::{
    extract::{DefaultBodyLimit, State},
    http::{header, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use std::{env, net::SocketAddr, sync::Arc};

struct Config {
    key: String,
    dry: bool,
    lock: Arc<tokio::sync::Mutex<()>>,
}
type ApiError = (StatusCode, String);

async fn assets(uri: Uri) -> Response {
    let path = if uri.path() == "/" {
        "/index.html"
    } else {
        uri.path()
    };
    let asset: Option<(&str, &'static [u8])> = include!(concat!(env!("OUT_DIR"), "/assets.rs"));
    match asset {
        Some((mime, data)) => (
            [
                (header::CONTENT_TYPE, mime),
                (header::X_FRAME_OPTIONS, "DENY"),
                (header::REFERRER_POLICY, "no-referrer"),
            ],
            data,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
async fn authorize(
    State(cfg): State<Arc<Config>>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Result<Response, ApiError> {
    if req
        .headers()
        .get("x-etykieciara")
        .and_then(|v| v.to_str().ok())
        != Some(cfg.key.as_str())
    {
        return Err((
            StatusCode::FORBIDDEN,
            "Wpisz kod dostępu do drukarki.".into(),
        ));
    }
    Ok(next.run(req).await)
}

async fn status(State(cfg): State<Arc<Config>>) -> Result<Json<cups::Snapshot>, ApiError> {
    if cfg.dry {
        return Ok(Json(("proof", true, vec![])));
    }
    tokio::task::spawn_blocking(cups::snapshot)
        .await
        .map_err(internal)?
        .map(Json)
        .map_err(internal)
}
async fn cancel(State(cfg): State<Arc<Config>>, Json(ids): Json<Vec<u32>>) -> Result<(), ApiError> {
    if cfg.dry {
        return Err((StatusCode::FORBIDDEN, "Tryb testowy".into()));
    }
    let guard = cfg
        .lock
        .clone()
        .try_lock_owned()
        .map_err(|_| (StatusCode::CONFLICT, "Kolejka jest zajęta.".into()))?;
    tokio::task::spawn_blocking(move || {
        let _guard = guard;
        cups::cancel_jobs(ids)
    })
    .await
    .map_err(internal)?
    .map_err(internal)
}
fn internal(e: impl ToString) -> ApiError {
    (StatusCode::SERVICE_UNAVAILABLE, e.to_string())
}

#[derive(serde::Deserialize)]
struct Job {
    pages: Vec<Vec<u8>>,
    copies: u32,
}

async fn print(State(cfg): State<Arc<Config>>, Json(job): Json<Job>) -> Result<String, ApiError> {
    let guard = cfg
        .lock
        .clone()
        .try_lock_owned()
        .map_err(|_| (StatusCode::CONFLICT, "Trwa wysyłanie etykiet.".into()))?;
    tokio::task::spawn_blocking(move || {
        let _guard = guard;
        if cfg.dry {
            if job.copies == 0
                || job.pages.is_empty()
                || job.pages.len() > 100 / job.copies as usize
            {
                return Err("Niepoprawna liczba etykiet".into());
            }
            let sizes = job
                .pages
                .iter()
                .map(|p| pwg::encode(p).map(|(_, mm)| mm))
                .collect::<Result<Vec<_>, _>>()?;
            return Ok(format!("Test PWG · {sizes:?} mm"));
        }
        cups::print(&job.pages, job.copies)
    })
    .await
    .map_err(internal)?
    .map_err(internal)
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let addr: SocketAddr = env::var("ETY_LISTEN")
        .unwrap_or_else(|_| "127.0.0.1:17816".into())
        .parse()
        .expect("ETY_LISTEN");
    let key = env::var("ETY_KEY").unwrap_or_default();
    assert!(
        key.len() >= 16 && key.bytes().all(|b| b.is_ascii_alphanumeric()),
        "Set ETY_KEY (16+ alphanumeric characters)"
    );
    let config = Arc::new(Config {
        key,
        dry: env::var_os("ETY_DRY_RUN").is_some(),
        lock: Default::default(),
    });
    let app = Router::new()
        .route("/api/status", get(status))
        .route(
            "/api/cancel",
            post(cancel).layer(DefaultBodyLimit::max(65536)),
        )
        .route("/api/print", post(print))
        .route_layer(axum::middleware::from_fn_with_state(
            config.clone(),
            authorize,
        ))
        .layer(DefaultBodyLimit::max(40 * 1024 * 1024))
        .fallback(get(assets))
        .with_state(config);
    let listener = tokio::net::TcpListener::bind(addr).await.expect("listen");
    println!("Etykieciara http://{addr}");
    axum::serve(listener, app).await.unwrap();
}
