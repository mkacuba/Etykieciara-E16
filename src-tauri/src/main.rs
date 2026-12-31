mod cups;
mod desktop;
mod geometry;
mod label;
mod pwg;

#[tauri::command]
async fn e16_status() -> Result<cups::Snapshot, String> {
    tauri::async_runtime::spawn_blocking(|| {
        if std::env::var_os("NIIMBLUE_E16_PROOF").is_some() {
            Ok(("proof", true, vec![]))
        } else {
            cups::snapshot()
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn e16_cancel(ids: Vec<u32>) -> Result<(), String> {
    if std::env::var_os("NIIMBLUE_E16_PROOF").is_some() {
        return Err("Tryb PDF".into());
    }
    tauri::async_runtime::spawn_blocking(move || cups::cancel_jobs(ids))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn e16_print(pages: Vec<Vec<u8>>, copies: u32) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(path) = std::env::var_os("NIIMBLUE_E16_PROOF") {
            use std::io::Write;
            let pdf = label::document(&pages, copies).map_err(|e| e.to_string())?;
            let mut file = std::fs::File::create_new(&path).map_err(|e| e.to_string())?;
            file.write_all(&pdf).map_err(|e| e.to_string())?;
            return Ok(format!("PDF: {}", path.to_string_lossy()));
        }
        cups::print(&pages, copies)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            e16_status,
            e16_cancel,
            e16_print,
            desktop::desktop_action
        ])
        .run(tauri::generate_context!())
        .expect("Etykieciara");
}
