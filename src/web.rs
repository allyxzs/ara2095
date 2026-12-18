
use crate::json::{get_num, get_str};
use crate::nucleo::{demo_json, evaluate, result_json, Specimen};
use std::io::{Read, Write};
use std::net::TcpListener;
pub const PORT: u16 = 20950;
pub const PAGE: &str = include_str!("pagina.html");
pub fn route(method: &str, path: &str, body: &str) -> (u16, &'static str, String) {
    match (method, path) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGE.to_string()),
        ("GET", "/api/health") => (200, "application/json", "{\"ok\":true,\"agente\":\"ara2095\",\"porta\":20950}".into()),
        ("GET", "/api/demo") => (200, "application/json", demo_json()),
        ("POST", "/api/evaluate") => {
            let s = Specimen { name: get_str(body, "name").unwrap_or_else(|| "Specimen".into()),
                material: get_str(body, "material").unwrap_or_else(|| "concrete".into()),
                crack_mm: get_num(body, "crackMm", 0.3), dose_pct: get_num(body, "dosePct", 3.0),
                humidity_pct: get_num(body, "humidityPct", 78.0), temp_c: get_num(body, "tempC", 22.0),
                cycles: get_num(body, "cycles", 1.0) };
            (200, "application/json", result_json(&evaluate(&s)))
        }
        _ => (404, "application/json", "{\"error\":\"not found\"}".into()),
    }
}
pub fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 2095 Self Healing Materials Lab at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut st) = stream {
            std::thread::spawn(move || {
                let mut buf = [0u8; 16384];
                if let Ok(n) = st.read(&mut buf) {
                    let req = String::from_utf8_lossy(&buf[..n]).to_string();
                    let mut parts = req.splitn(2, "\r\n\r\n");
                    let head = parts.next().unwrap_or(""); let body = parts.next().unwrap_or("");
                    let mut it = head.split_whitespace();
                    let method = it.next().unwrap_or("GET"); let path = it.next().unwrap_or("/");
                    let (code, ct, payload) = route(method, path, body);
                    let _ = write!(st, "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ct, payload.len(), payload);
                }
            });
        }
    }
    Ok(())
}
