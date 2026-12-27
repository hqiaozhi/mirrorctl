//! 镜像模块：镜像列表、端点规则与测速。

mod branch;
mod endpoint;
mod intranet;
mod list;
mod measure;
mod official;
mod probe;
mod target;

pub use branch::{
    debian_main_branch, debian_major, debian_security_branch, openwrt_release_path,
    openwrt_uses_apk, repo_branch,
};
pub use endpoint::{
    Endpoint, OFFICIAL, Protocol, RepoBase, build_endpoint, normalize_host, official_endpoint,
};
pub use intranet::{intranet_protocol, intranet_target};
pub use list::{Group, Mirror, find, find_by_id, known_hosts, mirrors};
pub use probe::{
    ProbeResult, ProbeStatus, fastest, filter_http_path, filter_rsync_capable, measure_mirror,
    probe_all,
};
pub use target::{probe_paths, required_base_path};
