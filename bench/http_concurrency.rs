//! Bounded real-network concurrency and disconnected-client regression suite.
//! Tests Phoenix now and any independently verified Atto guest later.
use std::env;
use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::Duration;

const CLIENTS: usize = 32;
const WAVES: usize = 3;

fn locate(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|part| part == needle)
}

fn decode_chunks(mut data: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    loop {
        let end = locate(data, b"\r\n").ok_or("truncated chunk size")?;
        let line = std::str::from_utf8(&data[..end]).map_err(|e| e.to_string())?;
        let n = usize::from_str_radix(line.split(';').next().unwrap_or(""), 16)
            .map_err(|e| e.to_string())?;
        data = &data[end + 2..];
        if n == 0 {
            return if data == b"\r\n" { Ok(out) } else { Err("unexpected trailers".into()) };
        }
        if data.len() < n + 2 || &data[n..n + 2] != b"\r\n" {
            return Err("truncated chunked body".into());
        }
        out.extend_from_slice(&data[..n]);
        data = &data[n + 2..];
    }
}

fn assert_response(raw: &[u8], expected: &[u8]) -> Result<(), String> {
    let end = locate(raw, b"\r\n\r\n").ok_or("missing response headers")?;
    let head = std::str::from_utf8(&raw[..end]).map_err(|e| e.to_string())?;
    let mut lines = head.split("\r\n");
    let first = lines.next().ok_or("missing status")?;
    if !first.starts_with("HTTP/1.") || first.split_ascii_whitespace().nth(1) != Some("200") {
        return Err(format!("unexpected HTTP status: {first}"));
    }
    let mut content_length = None;
    let mut chunked = false;
    let mut valid_type = false;
    for line in lines {
        let (k, v) = line.split_once(':').ok_or("malformed HTTP header")?;
        if k.eq_ignore_ascii_case("content-type") {
            if valid_type || !v.trim().eq_ignore_ascii_case("text/plain; charset=utf-8") {
                return Err("invalid/duplicate content-type".into());
            }
            valid_type = true;
        }
        if k.eq_ignore_ascii_case("content-length") {
            if content_length.is_some() { return Err("duplicate content length".into()); }
            content_length = Some(v.trim().parse::<usize>().map_err(|e| e.to_string())?);
        }
        if k.eq_ignore_ascii_case("transfer-encoding") {
            if chunked || !v.trim().eq_ignore_ascii_case("chunked") {
                return Err("unsupported transfer encoding".into());
            }
            chunked = true;
        }
    }
    if !valid_type || (chunked && content_length.is_some()) {
        return Err("missing content type or ambiguous response framing".into());
    }
    let body = if chunked { decode_chunks(&raw[end + 4..])? } else { raw[end + 4..].to_vec() };
    if let Some(n) = content_length {
        if n != body.len() { return Err("content-length mismatch".into()); }
    }
    if body != expected { return Err(format!("body mismatch: actual={} expected={}", body.len(), expected.len())); }
    Ok(())
}

fn connect(port: u16) -> Result<TcpStream, String> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let stream = TcpStream::connect_timeout(&addr, Duration::from_secs(3))
        .map_err(|e| e.to_string())?;
    stream.set_read_timeout(Some(Duration::from_secs(8))).map_err(|e| e.to_string())?;
    stream.set_write_timeout(Some(Duration::from_secs(5))).map_err(|e| e.to_string())?;
    Ok(stream)
}

fn exchange(port: u16, method: &str, path: &str, data: &[u8], expected: &[u8]) -> Result<(), String> {
    let mut stream = connect(port)?;
    let request = if method == "POST" {
        format!("POST {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n", data.len())
    } else {
        format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
    };
    stream.write_all(request.as_bytes()).map_err(|e| e.to_string())?;
    if !data.is_empty() { stream.write_all(data).map_err(|e| e.to_string())?; }
    let mut raw = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                if raw.len() + n > 131_072 { return Err("response exceeds test budget".into()); }
                raw.extend_from_slice(&chunk[..n]);
            }
            Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset && !raw.is_empty() => break,
            Err(e) => return Err(e.to_string()),
        }
    }
    assert_response(&raw, expected)
}

fn aborted_client(port: u16, number: usize) -> Result<(), String> {
    let mut stream = connect(port)?;
    let header = format!(
        "POST /echo HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: text/plain\r\nConnection: close\r\nContent-Length: 512\r\nX-Test-Abort: {number}\r\n\r\n"
    );
    stream.write_all(header.as_bytes()).map_err(|e| e.to_string())?;
    stream.write_all(b"incomplete").map_err(|e| e.to_string())?;
    // Intentional cancellation. Never score HTTP response as a successful exchange.
    stream.shutdown(Shutdown::Both).map_err(|e| e.to_string())?;
    Ok(())
}

fn run(port: u16) -> Result<(), String> {
    exchange(port, "GET", "/healthz", b"", b"ok")?;
    let mut passed = 0;
    for wave in 0..WAVES {
        let barrier = Arc::new(Barrier::new(CLIENTS + 1));
        let mut handles = Vec::new();
        for i in 0..CLIENTS {
            let wait = Arc::clone(&barrier);
            handles.push(thread::spawn(move || {
                // Release all threads before connecting: a failed connect
                // must never strand the other workers at a barrier.
                wait.wait();
                let mut stream = connect(port)?;
                let name = format!("wave-{wave}-client-{i}-\u{2713}");
                let payload = name.as_bytes();
                let req = if i % 2 == 0 {
                    format!("POST /echo HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n", payload.len())
                } else {
                    "GET /hello HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n".to_string()
                };
                stream.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
                if i % 2 == 0 { stream.write_all(payload).map_err(|e| e.to_string())?; }
                let mut raw = Vec::new();
                stream.read_to_end(&mut raw).map_err(|e| e.to_string())?;
                assert_response(&raw, if i % 2 == 0 { payload } else { b"hello from attolang" })
            }));
        }
        barrier.wait();
        for thread in handles {
            thread.join().map_err(|_| "client thread panicked")??;
            passed += 1;
        }
        exchange(port, "GET", "/healthz", b"", b"ok")?;
    }
    for i in 0..8 {
        aborted_client(port, i)?;
        exchange(port, "GET", "/healthz", b"", b"ok")?;
    }
    println!("HTTP_CONCURRENT_RECOVERY_PASS concurrent_requests={passed} aborted_clients=8 recovery_health=12 port={port}");
    Ok(())
}

fn self_test() -> Result<(), String> {
    assert_response(
        b"HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: 2\r\n\r\nok", b"ok"
    )?;
    let invalid: &[&[u8]] = &[
        b"HTTP/1.1 500 ERR\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nok",
        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok",
        b"HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: 3\r\n\r\nok",
        b"HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nTransfer-Encoding: chunked\r\nContent-Length: 2\r\n\r\nok",
    ];
    for (i, bytes) in invalid.iter().enumerate() {
        if assert_response(bytes, b"ok").is_ok() { return Err(format!("accepted malformed fixture {i}")); }
    }
    println!("HTTP_CONCURRENCY_SELF_TEST_PASS cases=5");
    Ok(())
}

fn main() {
    let mut args = env::args().skip(1);
    let first = args.next();
    if first.as_deref() == Some("--self-test") && args.next().is_none() {
        if let Err(e) = self_test() { eprintln!("HTTP_CONCURRENCY_FAILURE: {e}"); std::process::exit(1); }
        return;
    }
    let port = first.as_deref().and_then(|x| x.parse::<u16>().ok());
    if args.next().is_some() || !matches!(port, Some(8082 | 8083)) {
        eprintln!("usage: http_concurrency <8082|8083> or --self-test");
        std::process::exit(64);
    }
    if let Err(e) = run(port.unwrap()) {
        eprintln!("HTTP_CONCURRENCY_FAILURE: {e}");
        std::process::exit(1);
    }
}
