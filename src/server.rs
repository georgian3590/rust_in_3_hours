//! A minimal, dependency-free HTTP server that hosts the web app and exposes
//! a small JSON API for lessons and exercise checking.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::Arc;
use std::thread;

use crate::exercise::{Cache, Exercise, Outcome, Workspace, natural_key};
use crate::term::{bold, cyan, dim};

pub fn serve(ws: Workspace, port: u16) -> i32 {
    let listener = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("cannot listen on port {port}: {e}\nTry another port: cargo run -- serve --port 8080");
            return 1;
        }
    };
    let ws = Arc::new(ws);
    let cache = Arc::new(Cache::default());
    println!();
    println!("  🦀 {}", bold("Rust in 3 Hours"));
    println!();
    println!("  Open      {}", cyan(&format!("http://localhost:{port}")));
    println!("  Exercises {}", dim(&ws.rel(&ws.dir)));
    println!("  Tip       run {} in a second terminal for instant feedback", cyan("cargo run -- watch"));
    println!();
    println!("  {}", dim("Press Ctrl+C to stop."));

    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let (ws, cache) = (ws.clone(), cache.clone());
        thread::spawn(move || {
            let _ = handle(stream, &ws, &cache);
        });
    }
    0
}

struct Resp {
    status: &'static str,
    ctype: &'static str,
    body: Vec<u8>,
}

impl Resp {
    fn json(body: String) -> Self {
        Resp { status: "200 OK", ctype: "application/json; charset=utf-8", body: body.into_bytes() }
    }
    fn error(status: &'static str, msg: &str) -> Self {
        Resp {
            status,
            ctype: "application/json; charset=utf-8",
            body: format!("{{\"error\":{}}}", q(msg)).into_bytes(),
        }
    }
}

fn handle(mut stream: TcpStream, ws: &Workspace, cache: &Cache) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header)? == 0 || header.trim().is_empty() {
            break;
        }
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let path = percent_decode(path);

    let resp = if method == "GET" {
        route(&path, query, ws, cache)
    } else {
        Resp::error("405 Method Not Allowed", "only GET is supported")
    };
    write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        resp.status,
        resp.ctype,
        resp.body.len()
    )?;
    stream.write_all(&resp.body)?;
    stream.flush()
}

fn route(path: &str, query: &str, ws: &Workspace, cache: &Cache) -> Resp {
    match path {
        "/" | "/index.html" => static_file(&ws.root.join("web"), "index.html"),
        "/api/lessons" => Resp::json(lessons_json(ws)),
        "/api/exercises" => Resp::json(exercises_json(ws, cache)),
        "/api/check" | "/api/hint" | "/api/source" | "/api/solution" => {
            let Some(name) = query_param(query, "name") else {
                return Resp::error("400 Bad Request", "missing ?name=");
            };
            let Some(ex) = ws.find(&name) else {
                return Resp::error("404 Not Found", "no such exercise");
            };
            match path {
                "/api/check" => Resp::json(outcome_json(&ex, &cache.check(ws, &ex, false))),
                "/api/hint" => {
                    let hint = ws.hint(&ex).unwrap_or_default();
                    Resp::json(format!("{{\"name\":{},\"hint\":{}}}", q(&ex.name), q(&hint)))
                }
                "/api/source" => source_json(&ex.name, &ex.path),
                _ => source_json(&ex.name, &ws.solution_path(&ex)),
            }
        }
        p if p.starts_with("/web/") => static_file(&ws.root.join("web"), &p[5..]),
        p if p.starts_with("/lessons/") => static_file(&ws.root.join("lessons"), &p[9..]),
        _ => Resp::error("404 Not Found", "not found"),
    }
}

fn static_file(base: &Path, rel: &str) -> Resp {
    if rel.split(['/', '\\']).any(|c| c == "..") || rel.starts_with('/') {
        return Resp::error("403 Forbidden", "forbidden");
    }
    match fs::read(base.join(rel)) {
        Ok(body) => Resp { status: "200 OK", ctype: content_type(rel), body },
        Err(_) => Resp::error("404 Not Found", "file not found"),
    }
}

fn content_type(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "md" => "text/markdown; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        _ => "application/octet-stream",
    }
}

fn source_json(name: &str, path: &Path) -> Resp {
    match fs::read_to_string(path) {
        Ok(src) => Resp::json(format!("{{\"name\":{},\"source\":{}}}", q(name), q(&src))),
        Err(_) => Resp::error("404 Not Found", "file not found"),
    }
}

fn lessons_json(ws: &Workspace) -> String {
    let dir = ws.root.join("lessons");
    let mut files: Vec<_> = fs::read_dir(&dir)
        .map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_else(|_| Vec::new());
    files.retain(|p| p.extension().is_some_and(|e| e == "md"));
    files.sort_by_key(|p| natural_key(&p.file_name().unwrap().to_string_lossy()));

    let items: Vec<String> = files
        .iter()
        .map(|p| {
            let id = p.file_stem().unwrap().to_string_lossy().into_owned();
            let text = fs::read_to_string(p).unwrap_or_default();
            let title = text
                .lines()
                .find_map(|l| l.strip_prefix("# "))
                .unwrap_or(&id)
                .trim()
                .to_string();
            let minutes: u32 = text
                .lines()
                .take(8)
                .find_map(|l| l.trim().strip_prefix("<!-- minutes:"))
                .and_then(|rest| rest.trim_end_matches("-->").trim().parse().ok())
                .unwrap_or(0);
            format!("{{\"id\":{},\"title\":{},\"minutes\":{minutes}}}", q(&id), q(&title))
        })
        .collect();
    format!("[{}]", items.join(","))
}

fn exercises_json(ws: &Workspace, cache: &Cache) -> String {
    let items: Vec<String> = ws
        .exercises()
        .iter()
        .map(|ex| {
            let status = cache.cached(ex).map(|o| o.status.as_str()).unwrap_or("unknown");
            format!(
                "{{\"name\":{},\"module\":{},\"title\":{},\"path\":{},\"status\":{}}}",
                q(&ex.name),
                q(&ex.module),
                q(&ex.title),
                q(&ws.rel(&ex.path)),
                q(status)
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}

fn outcome_json(ex: &Exercise, o: &Outcome) -> String {
    format!(
        "{{\"name\":{},\"status\":{},\"compile_error\":{},\"timed_out\":{},\"output\":{}}}",
        q(&ex.name),
        q(o.status.as_str()),
        o.compile_error,
        o.timed_out,
        q(&o.output)
    )
}

/// JSON-quote a string.
fn q(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn query_param(query: &str, key: &str) -> Option<String> {
    query
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| percent_decode(v))
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hex = |b: u8| (b as char).to_digit(16);
                match (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                    (Some(h), Some(l)) => {
                        out.push((h * 16 + l) as u8);
                        i += 3;
                    }
                    _ => {
                        out.push(b'%');
                        i += 1;
                    }
                }
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode() {
        assert_eq!(percent_decode("a%20b+c"), "a b c");
        assert_eq!(percent_decode("100%"), "100%");
    }

    #[test]
    fn quote() {
        assert_eq!(q("a\"b\n"), "\"a\\\"b\\n\"");
    }
}
