//! 国内云厂商内网镜像映射。

use crate::mirror::endpoint::{Protocol, normalize_host};
use crate::system::CloudVendor;

/// 内网镜像使用的协议：阿里云、华为云、天翼云内网源仅支持 HTTP，腾讯云与火山引擎支持 HTTPS。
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
    fn forces_http_only_for_http_only_intranet_hosts() {
        for (vendor, host, raw) in [
            (
                CloudVendor::Aliyun,
                "mirrors.cloud.aliyuncs.com",
                "mirrors.aliyun.com",
            ),
            (
                CloudVendor::Huawei,
                "mirrors.myhuaweicloud.com",
                "mirrors.huaweicloud.com",
            ),
            (
                CloudVendor::Ctyun,
                "internal.mirrors.ctyun.cn",
                "mirrors.ctyun.cn",
            ),
        ] {
            let (mapped, protocol) = intranet_target(vendor, raw, Protocol::Https).expect("mapped");
            assert_eq!(mapped, host);
            assert_eq!(protocol, Protocol::Http);
        }
    }

    #[test]
    fn keeps_https_for_https_capable_intranet_hosts() {
        for (vendor, host, raw) in [
            (
                CloudVendor::Tencent,
                "mirrors.tencentyun.com",
                "mirrors.tencent.com",
            ),
            (
                CloudVendor::Volces,
                "mirrors.ivolces.com",
                "mirrors.volces.com",
            ),
        ] {
            let (mapped, protocol) = intranet_target(vendor, raw, Protocol::Https).expect("mapped");
            assert_eq!(mapped, host);
            assert_eq!(protocol, Protocol::Https);
        }
    }
}
