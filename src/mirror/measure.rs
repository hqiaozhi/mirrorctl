//! 纯标准库实现的最小 HTTP/1.1 测速与 TCP 延迟测量。

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

/// 单次 HTTP 探测采样结果。
#[derive(Debug, Clone)]
pub struct HttpSample {
    /// 建立连接并收到响应头耗时（毫秒）。
    pub latency_ms: u64,
    /// 读取采样数据的总耗时（毫秒）。
    pub total_ms: u64,
    /// 实际读取的响应体字节数。
    pub bytes: usize,
}

const MAX_SAMPLE_BYTES: usize = 128 * 1024;
const HEADER_LIMIT: usize = 16 * 1024;

/// 通过明文 HTTP 访问 `http://<host>/<path>`，返回耗时与采样字节数。
pub fn measure_http(host: &str, path: &str, timeout: Duration) -> Result<HttpSample, String> {
    let host_only = host.split('/').next().unwrap_or(host);
    let (authority_host, port) = split_authority(host_only);
    let addr = (authority_host, port)
        .to_socket_addrs()
        .map_err(|error| format!("resolve {host_only} failed: {error}"))?
        .next()
        .ok_or_else(|| format!("resolve {host_only} returned no address"))?;
    let start = Instant::now();
    let mut stream = TcpStream::connect_timeout(&addr, timeout)
        .map_err(|error| format!("connect {host_only}:{port} failed: {error}"))?;
    let deadline = start + timeout;
    let request = format!(
        "GET /{} HTTP/1.1\r\nHost: {host_only}\r\nUser-Agent: mirrorctl\r\nAccept: */*\r\nConnection: close\r\n\r\n",
        path.trim_start_matches('/')
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|error| format!("send request failed: {error}"))?;

    let mut buffer = [0u8; 8192];
    let mut received = Vec::new();
    let mut header_end = None;
    while header_end.is_none() && received.len() < HEADER_LIMIT {
        let remaining = remaining_timeout(deadline)?;
        set_read_timeout(&stream, remaining)?;
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                received.extend_from_slice(&buffer[..count]);
                header_end = find_header_end(&received);
            }
            Err(error) if is_timeout(&error) => break,
            Err(error) => return Err(format!("read response failed: {error}")),
        }
    }
    let header_end = header_end.ok_or_else(|| "invalid HTTP response: no headers".to_string())?;
    let latency_ms = elapsed_ms(start);
    let status = parse_status(&received[..header_end])?;
    if !(200..400).contains(&status) {
        return Err(format!("unexpected HTTP status {status}"));
    }
    // 3xx 常见于 HTTP 跳转 HTTPS，索引路径本身有效，直接视为验证通过。
    if status >= 300 {
        return Ok(HttpSample {
            latency_ms,
            total_ms: elapsed_ms(start),
            bytes: 0,
        });
    }
    let mut body_bytes = received.len().saturating_sub(header_end);
    while body_bytes < MAX_SAMPLE_BYTES {
        let remaining = match remaining_timeout(deadline) {
            Ok(value) => value,
            Err(_) => break,
        };
        set_read_timeout(&stream, remaining)?;
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => body_bytes += count,
            Err(error) if is_timeout(&error) => break,
            Err(error) => {
                if body_bytes == 0 {
                    return Err(format!("read body failed: {error}"));
                }
                break;
            }
        }
    }
    Ok(HttpSample {
        latency_ms,
        total_ms: elapsed_ms(start),
        bytes: body_bytes,
    })
}

/// 测量到指定主机端口的 TCP 连接耗时（毫秒）。
pub fn tcp_latency(host: &str, port: u16, timeout: Duration) -> Option<u64> {
    let host_only = host.split('/').next().unwrap_or(host);
    let addr = (host_only, port).to_socket_addrs().ok()?.next()?;
    let start = Instant::now();
    TcpStream::connect_timeout(&addr, timeout).ok()?;
    Some(elapsed_ms(start))
}

/// 检查镜像的 rsync 服务是否提供指定模块（Gentoo 同步 portage 树必需）。
pub fn rsync_module_available(host: &str, module: &str, timeout: Duration) -> bool {
    let host_only = host.split('/').next().unwrap_or(host);
    let (authority, port) = split_port(host_only, 873);
    let Some(addr) = (authority, port)
        .to_socket_addrs()
        .ok()
        .and_then(|mut addrs| addrs.next())
    else {
        return false;
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, timeout) else {
        return false;
    };
    let read_timeout = timeout.max(Duration::from_millis(1));
    if stream.set_read_timeout(Some(read_timeout)).is_err()
        || stream.set_write_timeout(Some(read_timeout)).is_err()
    {
        return false;
    }
    if stream.write_all(b"@RSYNCD: 31.0\n").is_err() {
        return false;
    }
    let mut buffer = [0u8; 1024];
    match stream.read(&mut buffer) {
        Ok(count) if count > 0 && buffer[..count].starts_with(b"@RSYNCD:") => {}
        _ => return false,
    }
    if stream.write_all(format!("{module}\n").as_bytes()).is_err() {
        return false;
    }
    match stream.read(&mut buffer) {
        Ok(count) if count > 0 => {
            let text = String::from_utf8_lossy(&buffer[..count]);
            !text.contains("@ERROR") && !text.contains("Unknown module")
        }
        _ => false,
    }
}

fn split_authority(authority: &str) -> (&str, u16) {
    split_port(authority, 80)
}

fn split_port(authority: &str, default_port: u16) -> (&str, u16) {
    match authority.rsplit_once(':') {
        Some((host, port)) => match port.parse::<u16>() {
            Ok(port) => (host, port),
            Err(_) => (authority, default_port),
        },
        None => (authority, default_port),
    }
}

fn remaining_timeout(deadline: Instant) -> Result<Duration, String> {
    let now = Instant::now();
    if now >= deadline {
        return Err("deadline exceeded".to_string());
    }
    Ok(deadline - now)
}

fn set_read_timeout(stream: &TcpStream, timeout: Duration) -> Result<(), String> {
    stream
        .set_read_timeout(Some(timeout.max(Duration::from_millis(1))))
        .map_err(|error| format!("set read timeout failed: {error}"))
}

fn is_timeout(error: &std::io::Error) -> bool {
    matches!(
        error.kind(),
        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
    )
}

fn elapsed_ms(start: Instant) -> u64 {
    start.elapsed().as_millis() as u64
}

fn find_header_end(data: &[u8]) -> Option<usize> {
    data.windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map(|index| index + 4)
}

fn parse_status(head: &[u8]) -> Result<u16, String> {
    let text = String::from_utf8_lossy(head);
    let first_line = text.lines().next().unwrap_or_default();
    let mut parts = first_line.split_whitespace();
    let _version = parts.next();
    let status = parts
        .next()
        .ok_or_else(|| "invalid HTTP status line".to_string())?
        .parse::<u16>()
        .map_err(|_| "invalid HTTP status code".to_string())?;
    Ok(status)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::thread;

    fn serve_once(response: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind listener");
        let port = listener.local_addr().expect("local addr").port();
        thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 512];
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(response.as_bytes());
            }
        });
        format!("127.0.0.1:{port}")
    }

    #[test]
    fn measures_ok_response() {
        let host = serve_once("HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhello");
        let sample = measure_http(&host, "/test", Duration::from_secs(2)).expect("measure http");
        assert!(sample.total_ms <= 2000);
        assert!(sample.latency_ms <= sample.total_ms);
    }

    #[test]
    fn rejects_non_200_status() {
        let host = serve_once("HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
        let error = measure_http(&host, "/missing", Duration::from_secs(2)).expect_err("must fail");
        assert!(error.contains("404"));
    }

    #[test]
    fn detects_rsync_module() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind listener");
        let port = listener.local_addr().expect("local addr").port();
        thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 256];
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(b"@RSYNCD: 31.0\n");
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(b"@RSYNCD: OK\n");
            }
        });
        let host = format!("127.0.0.1:{port}");
        assert!(rsync_module_available(
            &host,
            "gentoo-portage",
            Duration::from_secs(2)
        ));
    }

    #[test]
    fn rejects_missing_rsync_module() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind listener");
        let port = listener.local_addr().expect("local addr").port();
        thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 256];
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(b"@RSYNCD: 31.0\n");
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(b"@ERROR: Unknown module 'gentoo-portage'\n");
            }
        });
        let host = format!("127.0.0.1:{port}");
        assert!(!rsync_module_available(
            &host,
            "gentoo-portage",
            Duration::from_secs(2)
        ));
    }
}
