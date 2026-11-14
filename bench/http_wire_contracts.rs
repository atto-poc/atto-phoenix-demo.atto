//! Small dependency-free, real-network HTTP/1.1 contract oracle.
//! Compile with rustc; not an Atto guest or throughput benchmark.
use std::env;
use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::time::Duration;

struct Response {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|part| part == needle)
}

fn decode_chunks(input: &[u8]) -> Result<Vec<u8>, String> {
    let mut data = input;
    let mut out = Vec::new();
    loop {
        let line_end = find(data, b"\r\n").ok_or("missing chunk-size CRLF")?;
        let line = std::str::from_utf8(&data[..line_end]).map_err(|e| e.to_string())?;
        let hex = line.split(';').next().unwrap_or("").trim();
        let size = usize::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
        data = &data[line_end + 2..];
        if size == 0 {
            if data.starts_with(b"\r\n") || find(data, b"\r\n\r\n").is_some() {
                return Ok(out);
            }
            return Err("incomplete chunk trailer".into());
        }
        if data.len() < size + 2 || &data[size..size + 2] != b"\r\n" {
            return Err("truncated chunk payload".into());
        }
        out.extend_from_slice(&data[..size]);
        data = &data[size + 2..];
    }
}

fn parse(raw: &[u8]) -> Result<Response, String> {
    let end = find(raw, b"\r\n\r\n").ok_or("missing HTTP header terminator")?;
    let head = std::str::from_utf8(&raw[..end]).map_err(|e| e.to_string())?;
    let mut lines = head.split("\r\n");
    let status_line = lines.next().ok_or("missing status line")?;
    if !status_line.starts_with("HTTP/1.") {
        return Err(format!("not HTTP/1.x: {status_line}"));
    }
    let status: u16 = status_line
        .split_ascii_whitespace()
        .nth(1)
        .ok_or("missing status code")?
        .parse::<u16>()
        .map_err(|e| e.to_string())?;
    let mut headers = Vec::new();
    for line in lines {
        let (name, value) = line.split_once(':').ok_or("bad response header")?;
        headers.push((name.trim().to_ascii_lowercase(), value.trim().to_string()));
    }
    let mut body = raw[end + 4..].to_vec();
    if headers.iter().any(|(k, v)| k == "transfer-encoding" && v.eq_ignore_ascii_case("chunked")) {
        body = decode_chunks(&body)?;
    } else if let Some((_, value)) = headers.iter().find(|(k, _)| k == "content-length") {
        let n = value.parse::<usize>().map_err(|e| e.to_string())?;
        if n != body.len() {
            return Err(format!("response body length {} != Content-Length {}", body.len(), n));
        }
    }
    Ok(Response { status, headers, body })
}

fn request(port: u16, bytes: &[u8]) -> Result<Vec<u8>, String> {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(3))
        .map_err(|e| format!("cannot connect to {addr}: {e}"))?;
    stream.set_read_timeout(Some(Duration::from_secs(8))).map_err(|e| e.to_string())?;
    stream.set_write_timeout(Some(Duration::from_secs(3))).map_err(|e| e.to_string())?;
    stream.write_all(bytes).map_err(|e| e.to_string())?;
    // Do not half-close: some HTTP servers interpret EOF as cancellation.
    let mut response = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => response.extend_from_slice(&chunk[..count]),
            // An HTTP server rejecting an oversized body can write a 413 and
            // then reset because it leaves unread request bytes in the socket.
            // Preserve those bytes; parse() still requires an actual response.
            Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset && !response.is_empty() => break,
            Err(e) => return Err(e.to_string()),
        }
    }
    let _ = stream.shutdown(Shutdown::Both);
    Ok(response)
}

fn make(method: &str, path: &str, mime: Option<&str>, body: &[u8]) -> Vec<u8> {
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n"
    ).into_bytes();
    if let Some(m) = mime {
        req.extend_from_slice(format!("Content-Type: {m}\r\n").as_bytes());
    }
    if method == "POST" {
        req.extend_from_slice(format!("Content-Length: {}\r\n", body.len()).as_bytes());
    }
    req.extend_from_slice(b"\r\n");
    req.extend_from_slice(body);
    req
}

fn check(
    port: u16, label: &str, method: &str, path: &str, mime: Option<&str>,
    body: &[u8], expected_status: u16, expected_body: &[u8]
) -> Result<(), String> {
    let response = parse(&request(port, &make(method, path, mime, body))?)
        .map_err(|e| format!("{label}: {e}"))?;
    if response.status != expected_status || response.body != expected_body {
        return Err(format!("{label}: status {}, expected {}; body size {}, expected {}. body prefix {:?}",
            response.status, expected_status, response.body.len(), expected_body.len(),
            String::from_utf8_lossy(&response.body[..response.body.len().min(100)])));
    }
    let expected_mime = "text/plain; charset=utf-8";
    if !response.headers.iter().any(|(k, v)| k == "content-type" && v.eq_ignore_ascii_case(expected_mime)) {
        return Err(format!("{label}: missing or incorrect Content-Type"));
    }
    println!("PASS {label} status={expected_status} bytes={}", expected_body.len());
    Ok(())
}

fn check_rejected(port: u16, label: &str, raw: &[u8]) -> Result<(), String> {
    // A parser may close immediately or send one 4xx; both reject ambiguity.
    match request(port, raw) {
        Err(error) if error.contains("Connection reset") || error.contains("connection reset") =>
            println!("PASS {label} rejected_by_reset"),
        Err(error) => return Err(format!("{label}: transport failure without rejection proof: {error}")),
        Ok(bytes) if bytes.is_empty() => println!("PASS {label} rejected_by_close"),
        Ok(bytes) => {
            if bytes.windows(b"HTTP/1.".len()).filter(|x| *x == b"HTTP/1.").count() > 1 {
                return Err(format!("{label}: multiple HTTP responses from ambiguous request"));
            }
            let response = parse(&bytes).map_err(|e| format!("{label}: {e}"))?;
            if !(400..500).contains(&response.status) {
                return Err(format!("{label}: expected 4xx/close, got {}", response.status));
            }
            println!("PASS {label} rejected_status={}", response.status);
        }
    }
    Ok(())
}

fn run(port: u16) -> Result<(), String> {
    let mut n = 0;
    macro_rules! ok {
        ($name:expr, $method:expr, $path:expr, $mime:expr, $payload:expr, $status:expr, $body:expr) => {{
            check(port, $name, $method, $path, $mime, $payload, $status, $body)?;
            n += 1;
        }};
    }
    ok!("health", "GET", "/healthz", None, b"", 200, b"ok");
    ok!("hello", "GET", "/hello", None, b"", 200, b"hello from attolang");
    ok!("echo_empty", "POST", "/echo", Some("text/plain"), b"", 200, b"");
    ok!("echo_ascii", "POST", "/echo", Some("text/plain"), b"ping", 200, b"ping");
    ok!("echo_utf8", "POST", "/echo", Some("text/plain"), "café".as_bytes(), 200, "café".as_bytes());
    ok!("echo_charset", "POST", "/echo", Some("text/plain; charset=utf-8"), b"ping", 200, b"ping");
    ok!("method_hello", "POST", "/hello", None, b"", 405, b"method not allowed");
    ok!("method_health", "POST", "/healthz", None, b"", 405, b"method not allowed");
    ok!("method_echo", "GET", "/echo", None, b"", 405, b"method not allowed");
    ok!("missing_route", "GET", "/missing", None, b"", 404, b"not found");
    ok!("mime_json", "POST", "/echo", Some("application/json"), b"{}", 415, b"text/plain required");
    ok!("mime_prefix", "POST", "/echo", Some("text/plainx"), b"ping", 415, b"text/plain required");
    ok!("mime_empty_param", "POST", "/echo", Some("text/plain;"), b"ping", 415, b"text/plain required");
    ok!("mime_unknown_param", "POST", "/echo", Some("text/plain; boundary=nope"), b"ping", 415, b"text/plain required");
    ok!("mime_wrong_charset", "POST", "/echo", Some("text/plain; charset=iso-8859-1"), b"ping", 415, b"text/plain required");
    let exact = vec![b'a'; 16_384];
    ok!("body_at_limit", "POST", "/echo", Some("text/plain"), &exact, 200, &exact);
    let over = vec![b'b'; 16_385];
    ok!("body_over_limit", "POST", "/echo", Some("text/plain"), &over, 413, b"payload too large");
    ok!("body_invalid_utf8", "POST", "/echo", Some("text/plain"), &[0xff, 0xfe], 400, b"invalid utf-8");
    let te_cl = b"POST /echo HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nContent-Type: text/plain\r\nContent-Length: 5\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n";
    check_rejected(port, "ambiguous_te_cl", te_cl)?;
    n += 1;
    let dup_cl = b"POST /echo HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nContent-Type: text/plain\r\nContent-Length: 0\r\nContent-Length: 4\r\n\r\nping";
    check_rejected(port, "conflicting_content_length", dup_cl)?;
    n += 1;
    println!("HTTP_WIRE_CONTRACTS_PASS cases={n} port={port}");
    Ok(())
}

fn main() {
    let mut args = env::args().skip(1);
    let port = args.next().and_then(|x| x.parse::<u16>().ok());
    if args.next().is_some() || !matches!(port, Some(8082 | 8083)) {
        eprintln!("usage: http_wire_contracts <8082|8083> (loopback only)");
        std::process::exit(64);
    }
    if let Err(err) = run(port.unwrap()) {
        eprintln!("HTTP_WIRE_CONTRACT_FAILURE: {err}");
        std::process::exit(1);
    }
}
