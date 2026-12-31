use std::io::Write;
use std::process::{Command, Stdio};

const QUEUE: &str = "Katasymbol_E16";
const DEVICE_PREFIX: &str = "ipp://localhost:8631/ipp/print/supvan_e16_t16_";

fn local_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    cmd.env("LC_ALL", "C").args(["-h", "localhost"]);
    cmd
}

fn status(flag: &str) -> Result<String, String> {
    let result = local_command("/usr/bin/lpstat")
        .args([flag, QUEUE])
        .output()
        .map_err(|e| format!("lpstat: {e}"))?;
    if !result.status.success() {
        return Err(format!(
            "{QUEUE}: {}",
            String::from_utf8_lossy(&result.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&result.stdout).into_owned())
}

fn device_uri() -> Result<String, String> {
    parse_uri(&status("-v")?)
}

fn parse_uri(device: &str) -> Result<String, String> {
    let prefix = format!("device for {QUEUE}: {DEVICE_PREFIX}");
    let id = device.trim().strip_prefix(&prefix).unwrap_or_default();
    if id.is_empty() || !id.bytes().all(|c| c.is_ascii_alphanumeric()) {
        return Err(format!("{QUEUE}: niezgodny adres urządzenia SUPVAN E16"));
    }
    Ok(format!("{DEVICE_PREFIX}{id}"))
}

fn enabled(accepting: &str, printer: &str) -> bool {
    accepting.starts_with(&format!("{QUEUE} accepting requests "))
        && (printer.starts_with(&format!("printer {QUEUE} is "))
            || printer.starts_with(&format!("printer {QUEUE} now printing ")))
}

fn check() -> Result<(), String> {
    device_uri()?;
    if !enabled(&status("-a")?, &status("-p")?) {
        return Err(format!(
            "{QUEUE}: kolejka wstrzymana lub nie przyjmuje zadań"
        ));
    }
    Ok(())
}

type Entry = (u32, String, bool);
pub type Snapshot = (&'static str, bool, Vec<Entry>);

fn entries(list: &str, printer: &str) -> Vec<Entry> {
    let prefix = format!("{QUEUE}-");
    let active = printer
        .split_once("now printing ")
        .and_then(|(_, s)| s.split_whitespace().next());
    list.lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let name = fields.next()?;
            let id = name.strip_prefix(&prefix)?.parse::<u32>().ok()?;
            (id > 0).then(|| {
                (
                    id,
                    fields.next().unwrap_or("").to_string(),
                    active.is_some_and(|a| a.trim_end_matches('.') == name),
                )
            })
        })
        .collect()
}

pub fn snapshot() -> Result<Snapshot, String> {
    let uri = device_uri()?;
    let printer = status("-p")?;
    let accepting = enabled(&status("-a")?, &printer);
    let jobs = entries(&status("-o")?, &printer);
    Ok((device_status(&uri), accepting, jobs))
}

// Only cancel confirmed IDs that still belong to this queue. Never use cancel -a.
fn cancel_selected(
    ids: &[u32],
    jobs: &[Entry],
    mut cancel: impl FnMut(u32) -> Result<(), String>,
) -> Result<(), String> {
    if ids.is_empty() || ids.iter().any(|id| !jobs.iter().any(|j| j.0 == *id)) {
        return Err("Kolejka uległa zmianie. Sprawdź listę ponownie.".into());
    }
    for (id, _, _) in jobs {
        if ids.contains(id) {
            cancel(*id)?;
        }
    }
    Ok(())
}

pub fn cancel_jobs(ids: Vec<u32>) -> Result<(), String> {
    device_uri()?;
    let jobs = entries(&status("-o")?, "");
    cancel_selected(&ids, &jobs, |id| {
        let out = local_command("/usr/bin/cancel")
            .arg(format!("{QUEUE}-{id}"))
            .stdin(Stdio::null())
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            Ok(())
        } else {
            Err(format!(
                "CUPS #{}: {}",
                id,
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    })
}

// CUPS may be idle and accepting jobs even when the IPP backend reports offline.
fn device_status(uri: &str) -> &'static str {
    let result = Command::new("/usr/bin/ipptool")
        .env("LC_ALL", "C")
        .args(["-T", "3", "-tv", uri, "get-printer-attributes.test"])
        .output();
    match result {
        Ok(out) if out.status.success() => parse_status(&String::from_utf8_lossy(&out.stdout)),
        _ => "unknown",
    }
}

fn parse_status(report: &str) -> &'static str {
    let attr = |name: &str| {
        report
            .lines()
            .find_map(|line| line.trim().strip_prefix(name))
    };
    let state = attr("printer-state (enum) = ");
    let Some(reasons) = attr("printer-state-reasons (keyword) = ") else {
        return "unknown";
    };
    if reasons.split(',').any(|r| r.trim().starts_with("offline")) {
        return "offline";
    }
    match (state, reasons) {
        (Some("stopped"), _) => "stopped",
        (Some("processing"), "none") => "busy",
        (Some("idle"), "none") => "ready",
        (Some("idle" | "processing"), _) => "warning",
        _ => "unknown",
    }
}

fn job(copies: u32, length: usize) -> Command {
    let mut cmd = local_command("/usr/bin/lp");
    cmd.args([
        "-d",
        QUEUE,
        "-t",
        "Etykieciara",
        "-n",
        &copies.to_string(),
        "-o",
        &format!("media=Custom.15x{length}mm"),
        "-o",
        "print-scaling=none",
        "-o",
        "document-format=image/pwg-raster",
        "-o",
        "orientation-requested=3",
        "-o",
        "sides=one-sided",
        "-",
    ]);
    cmd
}

pub fn submit(raster: &[u8], copies: u32, length: usize) -> Result<String, String> {
    check()?;
    let mut child = job(copies, length)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("lp: {e}"))?;
    let sent = child.stdin.take().unwrap().write_all(raster);
    let result = child.wait_with_output().map_err(|e| e.to_string())?;
    if !result.status.success() {
        return Err(format!(
            "CUPS: {}",
            String::from_utf8_lossy(&result.stderr).trim()
        ));
    }
    sent.map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&result.stdout).trim().to_owned())
}

pub fn print(pages: &[Vec<u8>], copies: u32) -> Result<String, String> {
    // CUPS media is job-wide. Prepare every variable-length page before submitting any.
    if pages.is_empty() || copies == 0 || pages.len() > 100 / copies as usize {
        return Err("E16: 1–100 etykiet na zadanie".into());
    }
    let jobs = pages
        .iter()
        .map(|p| crate::pwg::encode(p))
        .collect::<Result<Vec<_>, _>>()?;
    let mut receipts = Vec::new();
    for (raster, length) in jobs {
        let receipt = submit(&raster, copies, length).map_err(|e| {
            format!(
                "Przekazano do CUPS: {}/{}. {e}",
                receipts.len(),
                pages.len()
            )
        })?;
        receipts.push(receipt);
    }
    Ok(receipts.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_enabled_e16_queue() {
        let device = format!("device for {QUEUE}: {DEVICE_PREFIX}t0105");
        assert!(parse_uri(&device).is_ok());
        assert!(parse_uri("").is_err());
        assert!(parse_uri(&device.replace("e16", "e11")).is_err());
        assert!(parse_uri(&device.replace("localhost", "remote")).is_err());
        let a = "Katasymbol_E16 accepting requests since ...";
        let p = "printer Katasymbol_E16 is idle. enabled since ...";
        assert!(enabled(a, p));
        assert!(enabled(
            a,
            "printer Katasymbol_E16 now printing Katasymbol_E16-3."
        ));
        assert!(!enabled("Katasymbol_E16 not accepting requests", p));
        assert!(!enabled(a, "printer Katasymbol_E16 disabled"));
    }
    #[test]
    fn ipp_device_states() {
        let read = |state: &str, reasons: &str| {
            parse_status(&format!(
                "  printer-state (enum) = {state}\n printer-state-reasons (keyword) = {reasons}"
            ))
        };
        assert_eq!(read("idle", "none"), "ready");
        assert_eq!(read("processing", "none"), "busy");
        assert_eq!(read("stopped", "offline-report"), "offline");
        assert_eq!(read("idle", "other,offline"), "offline");
        assert_eq!(read("idle", "media-low-warning"), "warning");
        assert_eq!(read("stopped", "media-empty"), "stopped");
        assert_eq!(parse_status(""), "unknown");
    }
    #[test]
    fn queue_scope() {
        let jobs = entries("Katasymbol_E16-3 user 345\nOther-4 user 22\nKatasymbol_E16-5 user 22\nKatasymbol_E16-6 user 33", "printer Katasymbol_E16 now printing Katasymbol_E16-3. enabled since ...");
        assert_eq!(jobs.len(), 3);
        assert!(jobs[0].2);
        let mut removed = vec![];
        let mut remove = |id| {
            removed.push(id);
            Ok(())
        };
        assert!(cancel_selected(&[3, 4], &jobs, &mut remove).is_err());
        assert!(cancel_selected(&[], &jobs, &mut remove).is_err());
        cancel_selected(&[3, 5], &jobs, &mut remove).unwrap();
        assert_eq!(removed, [3, 5]);
    }
    #[test]
    fn destination_and_copies_are_explicit() {
        let command = job(3, 23);
        let args: Vec<_> = command.get_args().map(|a| a.to_str().unwrap()).collect();
        assert!(args.windows(2).any(|p| p == ["-d", "Katasymbol_E16"]));
        assert!(args.windows(2).any(|p| p == ["-n", "3"]));
        assert!(args.contains(&"media=Custom.15x23mm"));
    }
    #[test]
    #[ignore = "requires the local CUPS queue; read-only"]
    fn local_queue() {
        check().unwrap();
    }
}
