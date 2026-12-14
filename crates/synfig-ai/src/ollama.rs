//! Client HTTP tối giản cho Ollama — chỉ dùng `std`, không dependency.
//! Giao tiếp HTTP/1.1 thuần qua `TcpStream` nên hoạt động với Ollama chạy
//! local (không cần TLS).

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::Duration;

pub struct Ollama {
    pub url: String,
    pub model: String,
    pub timeout: Duration,
}

impl Ollama {
    /// Ollama mặc định trên localhost.
    pub fn local(model: &str) -> Self {
        Ollama {
            url: "http://127.0.0.1:11434/api/generate".into(),
            model: model.into(),
            timeout: Duration::from_secs(240),
        }
    }

    /// Kiểm tra nhanh Ollama có đang chạy ở cổng mặc định không.
    pub fn probe_local() -> bool {
        TcpStream::connect_timeout(
            &"127.0.0.1:11434".parse::<SocketAddr>().unwrap(),
            Duration::from_millis(700),
        )
        .is_ok()
    }

    /// Gửi prompt tới `/api/generate` (stream=false), trả về trường `response`.
    pub fn generate(&self, prompt: &str) -> Result<String, String> {
        let (host, port, path) = parse_url(&self.url)?;
        let body = format!(
            r#"{{"model":{},"prompt":{},"stream":false,"options":{{"temperature":0.4,"num_predict":4096}}}}"#,
            json_str(&self.model),
            json_str(prompt)
        );
        let addr = (host.as_str(), port)
            .to_socket_addrs()
            .map_err(|e| format!("không phân giải được host {}: {e}", host))?
            .next()
            .ok_or_else(|| format!("không tìm được địa chỉ cho {}:{}", host, port))?;
        let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(10))
            .map_err(|e| format!("không kết nối được tới {}: {e}", self.url))?;
        s.set_read_timeout(Some(self.timeout)).map_err(|e| e.to_string())?;
        s.set_write_timeout(Some(self.timeout)).map_err(|e| e.to_string())?;
        let host_hdr = if port == 80 {
            host.clone()
        } else {
            format!("{}:{}", host, port)
        };
        let req = format!(
            "POST {} HTTP/1.1\r\nHost: {}\r\nUser-Agent: synfig-rs/0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            path,
            host_hdr,
            body.len(),
            body
        );
        s.write_all(req.as_bytes())
            .map_err(|e| format!("gửi yêu cầu tới LLM thất bại: {e}"))?;
        let mut resp = String::new();
        s.read_to_string(&mut resp)
            .map_err(|e| format!("đọc phản hồi LLM thất bại: {e}"))?;
        let json = resp.find("\r\n\r\n").map(|i| &resp[i + 4..]).unwrap_or(&resp);
        extract_json_string(json, "response")
            .ok_or_else(|| "LLM không trả về trường 'response' hợp lệ".to_string())
    }
}

fn parse_url(url: &str) -> Result<(String, u16, String), String> {
    let rest = url.strip_prefix("http://").ok_or_else(|| {
        "SYNFI_LLM_URL phải dùng http:// (ví dụ http://127.0.0.1:11434/api/generate)".to_string()
    })?;
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = match hostport.rfind(':') {
        Some(i) => (
            hostport[..i].to_string(),
            hostport[i + 1..]
                .parse::<u16>()
                .map_err(|_| format!("cổng không hợp lệ trong {url}"))?,
        ),
        None => (hostport.to_string(), 80),
    };
    if host.is_empty() {
        return Err(format!("host trống trong {url}"));
    }
    Ok((host, port, path.to_string()))
}

/// Escape chuỗi thành literal JSON.
pub fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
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

/// Trích chuỗi JSON của khóa `key` từ body (mini-parser, đủ cho phản hồi Ollama).
pub fn extract_json_string(body: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let start = body.find(&pat)?;
    let after = &body[start + pat.len()..];
    let colon = after.find(':')?;
    let content = after[colon + 1..].trim_start().strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = content.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000c}'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let cp = u32::from_str_radix(&hex, 16).ok()?;
                    out.push(char::from_u32(cp)?);
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_escape() {
        assert_eq!(json_str("a\"b\\c\nd"), r#""a\"b\\c\nd""#);
    }

    #[test]
    fn extract_response() {
        let json = r#"{"model":"llama3.2","response":"canvas 100 100\nbg gradient #000 #fff","done":true}"#;
        let s = extract_json_string(json, "response").unwrap();
        assert!(s.contains("canvas 100 100"));
        assert!(s.contains("bg gradient"));
    }

    #[test]
    fn parse_url_ok() {
        let (h, p, path) = parse_url("http://127.0.0.1:11434/api/generate").unwrap();
        assert_eq!(h, "127.0.0.1");
        assert_eq!(p, 11434);
        assert_eq!(path, "/api/generate");
        assert!(parse_url("https://x").is_err());
    }
}
