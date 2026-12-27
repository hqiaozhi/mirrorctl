//! 并行镜像测速：优先 HTTP 实际索引文件采样，失败回退 TCP 443 延迟。

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::mirror::endpoint::normalize_host;
use crate::mirror::measure::{measure_http, rsync_module_available, tcp_latency};

/// 探测状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeStatus {
    /// HTTP 探测到有效索引文件。
    Verified,
    /// 仅 TCP 443 可连通，未验证内容。
    Reachable,
    /// 无法连通。
    Unreachable,
}

/// 单个镜像的探测结果。
#[derive(Debug, Clone)]
pub struct ProbeResult {
    pub host: String,
    pub status: ProbeStatus,
    pub latency_ms: Option<u64>,
    pub total_ms: Option<u64>,
    pub bytes: usize,
    pub detail: String,
}

impl ProbeResult {
    /// 排序键：越小越快，按延迟升序，延迟相同时已验证优先。
    pub fn rank_key(&self) -> (u64, u8) {
        let latency = if self.status == ProbeStatus::Unreachable {
            u64::MAX
        } else {
            self.latency_ms.or(self.total_ms).unwrap_or(u64::MAX)
        };
        let class = match self.status {
            ProbeStatus::Verified => 0,
            ProbeStatus::Reachable => 1,
            ProbeStatus::Unreachable => 2,
        };
        (latency, class)
    }

    /// 是否可用于换源（已验证或至少可连通）。
    pub fn is_usable(&self) -> bool {
        self.status != ProbeStatus::Unreachable
    }
}

/// 探测单个镜像：依次尝试候选路径，全部失败则回退 TCP 443 延迟探测。
pub fn measure_mirror(host: &str, paths: &[String], timeout: Duration) -> ProbeResult {
    let host = normalize_host(host);
    let (authority, prefix) = match host.split_once('/') {
        Some((authority, prefix)) => (authority.to_string(), prefix.trim_matches('/').to_string()),
        None => (host.clone(), String::new()),
    };
    let mut last_error = String::from("no probe path");
    for path in paths {
        let full_path = if prefix.is_empty() {
            path.clone()
        } else {
            format!("{prefix}/{}", path.trim_start_matches('/'))
        };
        match measure_http(&authority, &full_path, timeout) {
            Ok(sample) => {
                return ProbeResult {
                    host,
                    status: ProbeStatus::Verified,
                    latency_ms: Some(sample.latency_ms),
                    total_ms: Some(sample.total_ms),
                    bytes: sample.bytes,
                    detail: format!("/{}", full_path.trim_start_matches('/')),
                };
            }
            Err(error) => last_error = error,
        }
    }
    match tcp_latency(&host, 443, timeout) {
        Some(latency_ms) => ProbeResult {
            host,
            status: ProbeStatus::Reachable,
            latency_ms: Some(latency_ms),
            total_ms: None,
            bytes: 0,
            detail: "tcp/443 reachable".to_string(),
        },
        None => ProbeResult {
            host,
            status: ProbeStatus::Unreachable,
            latency_ms: None,
            total_ms: None,
            bytes: 0,
            detail: last_error,
        },
    }
}

/// 并行探测多个镜像，返回与输入 host 顺序一致的结果。
pub fn probe_all<F>(hosts: &[String], paths_for: F, timeout: Duration) -> Vec<ProbeResult>
where
    F: Fn(&str) -> Vec<String> + Send + Sync,
{
    let paths_for = Arc::new(paths_for);
    thread::scope(|scope| {
        let handles: Vec<_> = hosts
            .iter()
            .map(|host| {
                let paths_for = Arc::clone(&paths_for);
                let host = host.clone();
                scope.spawn(move || {
                    let paths = paths_for(&host);
                    measure_mirror(&host, &paths, timeout)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| match handle.join() {
                Ok(result) => result,
                Err(_) => ProbeResult {
                    host: String::new(),
                    status: ProbeStatus::Unreachable,
                    latency_ms: None,
                    total_ms: None,
                    bytes: 0,
                    detail: "probe thread panicked".to_string(),
                },
            })
            .collect()
    })
}

/// 过滤缺少指定仓库路径的镜像，用于需要同时校验多个仓库的发行版。
pub fn filter_http_path(results: &mut [ProbeResult], path: &str, timeout: Duration) {
    let checks: Vec<(usize, bool, String)> = thread::scope(|scope| {
        let handles: Vec<_> = results
            .iter()
            .enumerate()
            .filter(|(_, result)| result.is_usable())
            .map(|(index, result)| {
                let host = result.host.clone();
                let path = path.to_string();
                scope.spawn(move || {
                    let normalized = normalize_host(&host);
                    let (authority, prefix) = match normalized.split_once('/') {
                        Some((authority, prefix)) => {
                            (authority.to_string(), prefix.trim_matches('/').to_string())
                        }
                        None => (normalized.clone(), String::new()),
                    };
                    let full_path = if prefix.is_empty() {
                        path
                    } else {
                        format!("{prefix}/{}", path.trim_start_matches('/'))
                    };
                    let available = measure_http(&authority, &full_path, timeout).is_ok();
                    (index, available, full_path)
                })
            })
            .collect();
        handles
            .into_iter()
            .filter_map(|handle| handle.join().ok())
            .collect()
    });
    for (index, available, path) in checks {
        if !available {
            results[index].status = ProbeStatus::Unreachable;
            results[index].detail = format!("missing repo path /{path}");
        }
    }
}

/// 过滤不支持 rsync 模块的镜像（如 Gentoo 需要 gentoo-portage 同步）。
pub fn filter_rsync_capable(results: &mut [ProbeResult], module: &str, timeout: Duration) {
    let checks: Vec<(usize, bool)> = thread::scope(|scope| {
        let handles: Vec<_> = results
            .iter()
            .enumerate()
            .filter(|(_, result)| result.is_usable())
            .map(|(index, result)| {
                let host = result.host.clone();
                scope.spawn(move || (index, rsync_module_available(&host, module, timeout)))
            })
            .collect();
        handles
            .into_iter()
            .filter_map(|handle| handle.join().ok())
            .collect()
    });
    for (index, available) in checks {
        if !available {
            results[index].status = ProbeStatus::Unreachable;
            results[index].detail = format!("rsync module '{module}' unavailable");
        }
    }
}

/// 从探测结果中挑选最快的可用镜像。
pub fn fastest(results: &[ProbeResult]) -> Option<&ProbeResult> {
    results
        .iter()
        .filter(|result| result.is_usable() && !result.host.is_empty())
        .min_by_key(|result| result.rank_key())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_fastest_verified_mirror() {
        let results = vec![
            ProbeResult {
                host: "slow.example".to_string(),
                status: ProbeStatus::Verified,
                latency_ms: Some(100),
                total_ms: Some(120),
                bytes: 12,
                detail: String::new(),
            },
            ProbeResult {
                host: "fast.example".to_string(),
                status: ProbeStatus::Verified,
                latency_ms: Some(3),
                total_ms: Some(5),
                bytes: 12,
                detail: String::new(),
            },
            ProbeResult {
                host: "down.example".to_string(),
                status: ProbeStatus::Unreachable,
                latency_ms: None,
                total_ms: None,
                bytes: 0,
                detail: String::new(),
            },
        ];
        let best = fastest(&results).expect("fastest");
        assert_eq!(best.host, "fast.example");
        assert_eq!(best.total_ms, Some(5));
    }

    #[test]
    fn lowest_latency_wins_across_statuses() {
        let results = vec![
            ProbeResult {
                host: "tcp-only.example".to_string(),
                status: ProbeStatus::Reachable,
                latency_ms: Some(1),
                total_ms: None,
                bytes: 0,
                detail: String::new(),
            },
            ProbeResult {
                host: "verified.example".to_string(),
                status: ProbeStatus::Verified,
                latency_ms: Some(30),
                total_ms: Some(60),
                bytes: 100,
                detail: String::new(),
            },
        ];
        let best = fastest(&results).expect("fastest");
        assert_eq!(best.host, "tcp-only.example");
    }

    #[test]
    fn verified_wins_when_latency_is_equal() {
        let results = vec![
            ProbeResult {
                host: "tcp-only.example".to_string(),
                status: ProbeStatus::Reachable,
                latency_ms: Some(10),
                total_ms: None,
                bytes: 0,
                detail: String::new(),
            },
            ProbeResult {
                host: "verified.example".to_string(),
                status: ProbeStatus::Verified,
                latency_ms: Some(10),
                total_ms: Some(20),
                bytes: 100,
                detail: String::new(),
            },
        ];
        let best = fastest(&results).expect("fastest");
        assert_eq!(best.host, "verified.example");
    }
}
