//! 国内云厂商内网镜像映射。

use crate::mirror::endpoint::{Protocol, normalize_host};
use crate::system::CloudVendor;

/// 内网镜像使用的协议：部分云厂商内网仓库仅支持 HTTP。
pub fn intranet_protocol(vendor: CloudVendor, requested: Protocol) -> Protocol {
    if vendor.intranet_http_only() {
        Protocol::Http
    } else {
        requested
    }
}

/// 将云厂商公网镜像主机自动映射为内网镜像主机；非对应云厂商主机返回 None。
pub fn intranet_target(
    vendor: CloudVendor,
    raw_host: &str,
    protocol: Protocol,
) -> Option<(String, Protocol)> {
    let normalized = normalize_host(raw_host);
    if vendor.matches_public_host(&normalized)
        || normalized.eq_ignore_ascii_case(vendor.intranet_host())
    {
        Some((
            vendor.intranet_host().to_string(),
            intranet_protocol(vendor, protocol),
        ))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_public_hosts_to_intranet_hosts() {
        let (host, protocol) =
            intranet_target(CloudVendor::Aliyun, "mirrors.aliyun.com", Protocol::Https)
                .expect("aliyun");
        assert_eq!(host, "mirrors.cloud.aliyuncs.com");
        assert_eq!(protocol, Protocol::Http);

        let (host, protocol) =
            intranet_target(CloudVendor::Tencent, "mirrors.tencent.com", Protocol::Https)
                .expect("tencent");
        assert_eq!(host, "mirrors.tencentyun.com");
        assert_eq!(protocol, Protocol::Https);

        assert!(
            intranet_target(
                CloudVendor::Aliyun,
                "mirrors.tuna.tsinghua.edu.cn",
                Protocol::Https
            )
            .is_none()
        );
    }

    #[test]
    fn keeps_intranet_host_and_adjusts_protocol() {
        let (host, protocol) = intranet_target(
            CloudVendor::Ctyun,
            "https://internal.mirrors.ctyun.cn/",
            Protocol::Https,
        )
        .expect("ctyun");
        assert_eq!(host, "internal.mirrors.ctyun.cn");
        assert_eq!(protocol, Protocol::Http);
    }
}
