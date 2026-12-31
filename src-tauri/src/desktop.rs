use std::process::Command;
use std::sync::Mutex;

static BUSY: Mutex<()> = Mutex::new(());
const INSTALL: &str = include_str!("../../packaging/install.sh.in");
const SETUP: &str = include_str!("../../packaging/desktop.sh");
const UPDATE: &str = include_str!("../../packaging/update.sh");
const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

fn run(action: &str, tag: &str) -> Result<String, String> {
    let _guard = BUSY.try_lock().map_err(|_| "Busy")?;
    let script = match action {
        "setup" => format!(
            "{}\n{}",
            INSTALL
                .strip_suffix("main \"$@\"\n")
                .ok_or("Invalid installer")?,
            SETUP
        ),
        "info" => format!("{UPDATE}\nif portable; then printf '%s' \"$APPIMAGE\"; fi"),
        "check" if tag.is_empty() => format!("{UPDATE}\nupdate \"$1\" ''"),
        "update" if !tag.is_empty() => format!("{UPDATE}\nupdate \"$1\" \"$2\""),
        _ => return Err("Invalid request".into()),
    };
    let out = Command::new("/usr/bin/bash")
        .env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin")
        .env_remove("BASH_ENV")
        .env_remove("E16_ID")
        .args(["-c", &script, "e16", VERSION, tag])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        let detail = String::from_utf8_lossy(&out.stderr);
        return Err(detail
            .lines()
            .rev()
            .take(5)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n"));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_owned())
}

#[tauri::command]
pub async fn desktop_action(action: String, tag: String) -> Result<(String, String), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let result = run(&action, &tag)?;
        Ok((VERSION.to_owned(), result))
    })
    .await
    .map_err(|e| e.to_string())?
}
