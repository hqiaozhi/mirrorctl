//! 国内云厂商实例识别。

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

use crate::constants::{
    ALIYUN_INTRANET_HOST, ALIYUN_MIRROR_HOST, CTYUN_INTRANET_HOST, CTYUN_MIRROR_HOST,
    HUAWEICLOUD_INTRANET_HOST, HUAWEICLOUD_MIRROR_HOST, TENCENT_INTRANET_HOST, TENCENT_MIRROR_HOST,
    VOLCES_INTRANET_HOST, VOLCES_MIRROR_HOST,
};

const METADATA_TIMEOUT: Duration = Duration::from_millis(800);
const MAX_RESPONSE_BYTES: usize = 64 * 1024;

const ALIYUN_METADATA_HOST: &str = "100.100.100.200";
const TENCENT_METADATA_HOST: &str = "metadata.tencentyun.com";
const VOLCES_METADATA_HOST: &str = "100.96.0.96";
const OPENSTACK_METADATA_HOST: &str = "169.254.169.254";

/// 支持内网镜像自动切换的国内云厂商。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloudVendor {
    Aliyun,
    Tencent,
    Huawei,
    Ctyun,
    Volces,
}

impl CloudVendor {
    /// 所有支持的云厂商。
    pub const ALL: [Self; 5] = [
        Self::Aliyun,
        Self::Tencent,
        Self::Huawei,
        Self::Ctyun,
        Self::Volces,
    ];

    /// 云厂商显示名。
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Aliyun => "Alibaba Cloud",
            Self::Tencent => "Tencent Cloud",
            Self::Huawei => "Huawei Cloud",
            Self::Ctyun => "CTYun",
            Self::Volces => "Volcengine",
        }
    }

    /// 对应的公网镜像主机。
    pub fn public_host(self) -> &'static str {
        match self {
            Self::Aliyun => ALIYUN_MIRROR_HOST,
            Self::Tencent => TENCENT_MIRROR_HOST,
            Self::Huawei => HUAWEICLOUD_MIRROR_HOST,
            Self::Ctyun => CTYUN_MIRROR_HOST,
            Self::Volces => VOLCES_MIRROR_HOST,
        }
    }

    /// 对应的内网镜像主机。
    pub fn intranet_host(self) -> &'static str {
        match self {
            Self::Aliyun => ALIYUN_INTRANET_HOST,
            Self::Tencent => TENCENT_INTRANET_HOST,
            Self::Huawei => HUAWEICLOUD_INTRANET_HOST,
            Self::Ctyun => CTYUN_INTRANET_HOST,
            Self::Volces => VOLCES_INTRANET_HOST,
        }
    }

    /// 根据 host 匹配对应的云厂商内网镜像主机。
    pub fn from_intranet_host(host: &str) -> Option<Self> {
        let authority = host.split('/').next().unwrap_or(host);
        Self::ALL
            .into_iter()
            .find(|vendor| authority.eq_ignore_ascii_case(vendor.intranet_host()))
    }

    /// 内网镜像是否仅支持 HTTP。
    pub fn intranet_http_only(self) -> bool {
        matches!(self, Self::Aliyun | Self::Huawei | Self::Ctyun)
    }

    /// 判断 host 是否为本云厂商的公网镜像主机。
    pub fn matches_public_host(self, host: &str) -> bool {
        let authority = host.split('/').next().unwrap_or(host);
        authority.eq_ignore_ascii_case(self.public_host())
    }
}

/// 识别当前实例所属的国内云厂商，非云主机或无法确认时返回 None。
pub fn detect_cloud() -> Option<CloudVendor> {
    std::thread::scope(|scope| {
        let checks = [
            scope.spawn(probe_aliyun),
            scope.spawn(probe_tencent),
            scope.spawn(probe_volces),
            scope.spawn(probe_openstack),
        ];
        for check in checks {
            if let Ok(Some(vendor)) = check.join() {
                return Some(vendor);
            }
        }
        None
    })
}

fn probe_aliyun() -> Option<CloudVendor> {
    let path = "/latest/meta-data/instance-id";
    let response = http_request(ALIYUN_METADATA_HOST, "GET", path, &[])?;
    if response.status == 200 && !response.body.trim().is_empty() {
        return Some(CloudVendor::Aliyun);
    }
    if response.status != 401 && response.status != 403 {
        return None;
    }
    // 加固模式需要先获取临时令牌。
    let token = http_request(
        ALIYUN_METADATA_HOST,
        "PUT",
        "/latest/api/token",
        &[("X-aliyun-ecs-metadata-token-ttl-seconds", "60")],
    )?;
    if token.status != 200 || token.body.trim().is_empty() {
        return None;
    }
    let token = token.body.trim().to_string();
    let response = http_request(
        ALIYUN_METADATA_HOST,
        "GET",
        path,
        &[("X-aliyun-ecs-metadata-token", &token)],
    )?;
    (response.status == 200 && !response.body.trim().is_empty()).then_some(CloudVendor::Aliyun)
}

fn probe_tencent() -> Option<CloudVendor> {
    let response = http_request(
        TENCENT_METADATA_HOST,
        "GET",
        "/latest/meta-data/instance-id",
        &[],
    )?;
    (response.status == 200 && !response.body.trim().is_empty()).then_some(CloudVendor::Tencent)
}

fn probe_volces() -> Option<CloudVendor> {
    let response = http_request(VOLCES_METADATA_HOST, "GET", "/latest/instance_id", &[])?;
    (response.status == 200 && !response.body.trim().is_empty()).then_some(CloudVendor::Volces)
}

fn probe_openstack() -> Option<CloudVendor> {
    let response = http_request(
        OPENSTACK_METADATA_HOST,
        "GET",
        "/openstack/latest/meta_data.json",
        &[],
    )?;
    if response.status != 200 {
        return None;
    }
    classify_openstack_metadata(&response.body)
}

fn classify_openstack_metadata(body: &str) -> Option<CloudVendor> {
    if body.contains("\"enterprise_project_id\"")
        || body.contains("\"region_id\"")
        || body.contains("cloudServiceType")
    {
        Some(CloudVendor::Huawei)
    } else if body.contains("\"uuid\"") && body.contains("\"availability_zone\"") {
        Some(CloudVendor::Ctyun)
    } else {
        None
    }
}

struct HttpResponse {
    status: u16,
    body: String,
}

fn http_request(
    authority: &str,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
) -> Option<HttpResponse> {
    let started = Instant::now();
    let mut stream = connect_http(authority, METADATA_TIMEOUT)?;
    let deadline = started + METADATA_TIMEOUT;
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nHost: {authority}\r\nUser-Agent: mirrorctl\r\nAccept: */*\r\nConnection: close\r\n"
    );
    for (name, value) in headers {
        request.push_str(&format!("{name}: {value}\r\n"));
    }
    request.push_str("\r\n");
    stream.write_all(request.as_bytes()).ok()?;
    let mut received = Vec::new();
    let mut buffer = [0u8; 4096];
    while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
        if remaining.is_zero() || stream.set_read_timeout(Some(remaining)).is_err() {
            break;
        }
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => {
                received.extend_from_slice(&buffer[..count]);
                if received.len() >= MAX_RESPONSE_BYTES {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let header_end = received.windows(4).position(|w| w == b"\r\n\r\n")? + 4;
    let head = String::from_utf8_lossy(&received[..header_end]);
    let status = head
        .lines()
        .next()?
        .split_whitespace()
        .nth(1)?
        .parse::<u16>()
        .ok()?;
    let body = String::from_utf8_lossy(&received[header_end..]).to_string();
    Some(HttpResponse { status, body })
}

fn connect_http(authority: &str, timeout: Duration) -> Option<TcpStream> {
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) => match port.parse::<u16>() {
            Ok(port) => (host, port),
            Err(_) => (authority, 80),
        },
        None => (authority, 80),
    };
    let address = (host, port).to_socket_addrs().ok()?.next()?;
    TcpStream::connect_timeout(&address, timeout).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_openstack_metadata() {
        let huawei = r#"{"uuid":"a","region_id":"cn-north-4","enterprise_project_id":"0"}"#;
        assert_eq!(
            classify_openstack_metadata(huawei),
            Some(CloudVendor::Huawei)
        );
        let ctyun = r#"{"uuid":"a","availability_zone":"cn-jn1","hostname":"ecs.novalocal"}"#;
        assert_eq!(classify_openstack_metadata(ctyun), Some(CloudVendor::Ctyun));
        assert_eq!(classify_openstack_metadata("{}"), None);
    }

    #[test]
    fn parses_metadata_http_response() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        let server = std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 512];
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\nins-1");
            }
        });
        let response =
            http_request(&format!("127.0.0.1:{port}"), "GET", "/meta", &[]).expect("response");
        server.join().expect("server");
        assert_eq!(response.status, 200);
        assert_eq!(response.body, "ins-1");
    }
}
