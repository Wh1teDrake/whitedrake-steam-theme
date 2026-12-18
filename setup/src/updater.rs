use crate::common::*;
use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

static LOCK: Mutex<()> = Mutex::new(());

extern "system" {
    fn FreeConsole() -> i32;
}

/// Mini serveur HTTP local (127.0.0.1:47821) appele par le JavaScript du theme.
pub fn serve() {
    unsafe {
        FreeConsole();
    }
    let Ok(listener) = TcpListener::bind("127.0.0.1:47821") else { return };
    for stream in listener.incoming().flatten() {
        thread::spawn(move || handle(stream));
    }
}

fn respond(s: &mut TcpStream, code: &str, body: &str) {
    let head = format!(
        "HTTP/1.1 {code}\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: *\r\nAccess-Control-Allow-Private-Network: true\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
        body.len()
    );
    let _ = s.write_all(head.as_bytes());
    let _ = s.write_all(body.as_bytes());
    let _ = s.flush();
}

fn handle(mut s: TcpStream) {
    let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
    let mut buf = Vec::new();
    let mut tmp = [0u8; 1024];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") && buf.len() < 16384 {
        match s.read(&mut tmp) {
            Ok(0) | Err(_) => break,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
        }
    }
    let text = String::from_utf8_lossy(&buf);
    let mut parts = text.lines().next().unwrap_or("").split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("").split('?').next().unwrap_or("");
    match (method, path) {
        ("OPTIONS", _) => respond(&mut s, "204 No Content", ""),
        ("GET", "/status") => respond(&mut s, "200 OK", &status().to_string()),
        ("POST", "/update") => respond(&mut s, "200 OK", &update().to_string()),
        ("GET", "/quit") => {
            respond(&mut s, "200 OK", r#"{"ok":true}"#);
            std::process::exit(0);
        }
        _ => respond(&mut s, "404 Not Found", r#"{"ok":false}"#),
    }
}

fn status() -> Value {
    let commit = find_steam()
        .ok()
        .and_then(|st| fs::read_to_string(theme_dir(&st).join("wd-version.json")).ok())
        .and_then(|t| serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).ok())
        .and_then(|v| v["commit"].as_str().map(String::from))
        .unwrap_or_default();
    json!({ "ok": true, "commit": commit })
}

fn update() -> Value {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let run = || -> Res<(String, String)> {
        let steam = find_steam()?;
        let (sha, msg) = latest_commit()?;
        install_theme_at(&steam, &sha, &msg)?;
        Ok((sha, msg))
    };
    match run() {
        Ok((sha, msg)) => json!({ "ok": true, "commit": sha, "message": msg }),
        Err(e) => json!({ "ok": false, "error": e.to_string() }),
    }
}
