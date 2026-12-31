// Bundle only Vite's output. No runtime filesystem routes or Node server.
use std::{env, fs, path::Path};
fn main() {
    println!("cargo:rerun-if-changed=../dist");
    let root = Path::new("../dist")
        .canonicalize()
        .expect("run npm run build first");
    let mut code = String::from("match path {\n");
    for folder in [root.clone(), root.join("assets")] {
        for entry in fs::read_dir(folder).unwrap() {
            let file = entry.unwrap().path();
            if !file.is_file() || file.is_symlink() {
                continue;
            }
            let mime = match file.extension().and_then(|v| v.to_str()) {
                Some("html") => "text/html; charset=utf-8",
                Some("js" | "mjs") => "text/javascript",
                Some("css") => "text/css",
                Some("woff2") => "font/woff2",
                Some("svg") => "image/svg+xml",
                Some("png") => "image/png",
                Some("ico") => "image/x-icon",
                Some("webmanifest") => "application/manifest+json",
                _ => continue,
            };
            let name = format!("/{}", file.strip_prefix(&root).unwrap().display());
            code.push_str(&format!(
                "{name:?} => Some(({mime:?}, &include_bytes!({file:?})[..])),\n"
            ));
        }
    }
    code.push_str("_ => None }");
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("assets.rs"),
        code,
    )
    .unwrap();
}
