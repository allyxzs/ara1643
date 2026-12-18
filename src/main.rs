
use ara1643::grafico::grafico_svg;
use ara1643::nucleo::{analyze, demo_input, demo_json, parse_conversions, result_json, Conversion, Result_};
use ara1643::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;
fn show(r: &Result_) {
    println!("ARA 1643 Measurement and Units Lab — score {}/100 ({})", r.score, r.verdict_key);
    for m in &r.metrics { println!("  {}: {}", m.key, m.value); }
    for d in &r.details { println!("  {d}"); }
}
fn serve() {
    let listener = TcpListener::bind("127.0.0.1:16430").expect("bind 127.0.0.1:16430");
    println!("ARA 1643 at http://127.0.0.1:16430");
    for stream in listener.incoming() {
        let Ok(mut s) = stream else { continue };
        let mut data: Vec<u8> = Vec::new(); let mut buf = [0u8; 8192];
        loop {
            let n = s.read(&mut buf).unwrap_or(0); if n == 0 { break; }
            data.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&data).to_string();
            if let Some(hend) = text.find("\r\n\r\n") {
                let clen: usize = text[..hend].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0)))
                    .unwrap_or(0);
                if data.len() >= hend + 4 + clen { break; }
            }
            if data.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&data).to_string();
        let (code, ctype, body) = if req.starts_with("GET / ") || req.starts_with("GET / HTTP") {
            (200, "text/html; charset=utf-8", PAGE.to_string())
        } else if req.starts_with("GET /api/health") {
            (200, "application/json", r#"{"ok":true,"agente":"ara1643","porta":16430}"#.to_string())
        } else if req.starts_with("GET /api/demo") {
            (200, "application/json", demo_json())
        } else if req.starts_with("POST /api/convert") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match analyze(&parse_conversions(body)) {
                Ok(r) => (200, "application/json", result_json(&r)),
                Err(e) => (400, "application/json", format!("{{\"error\":\"{e}\"}}")),
            }
        } else { (404, "application/json", r#"{"error":"not found"}"#.to_string()) };
        let resp = format!("HTTP/1.1 {code} OK\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        let _ = s.write_all(resp.as_bytes());
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).filter(|x| !x.starts_with("--lang")).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1643 1.0.0"),
        "demo" => show(&analyze(&demo_input()).unwrap()),
        "convert" => {
            let Some(path) = args.get(1) else { eprintln!("usage: ara1643 convert <file.json>"); std::process::exit(2) };
            let text = std::fs::read_to_string(path).expect("read input file");
            let convs: Vec<Conversion> = parse_conversions(&text);
            match analyze(&convs) { Ok(r) => show(&r), Err(e) => { eprintln!("{e}"); std::process::exit(1) } }
        }
        "grafico" => {
            if let Some(path) = args.get(1) { std::fs::write(path, grafico_svg()).expect("write svg"); }
            else { print!("{}", grafico_svg()); }
        }
        "serve" => serve(),
        _ => println!("Usage: ara1643 demo | convert <file.json> | grafico [out.svg] | serve | --version  [--lang en|pt|es]"),
    }
}
