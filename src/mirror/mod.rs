//! 镜像模块：镜像列表、端点规则与测速。

mod branch;
mod endpoint;
mod list;
mod measure;
mod official;
mod probe;
mod target;

pub use branch::{debian_major, repo_branch};
pub use endpoint::{
    Endpoint, OFFICIAL, Protocol, RepoBase, build_endpoint, normalize_host, official_endpoint,
};
pub use list::{Group, Mirror, find, find_by_id, known_hosts, mirrors};
pub use probe::{
    ProbeResult, ProbeStatus, fastest, filter_rsync_capable, measure_mirror, probe_all,
};
pub use target::probe_paths;
