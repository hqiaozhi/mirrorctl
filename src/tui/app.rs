//! TUI 状态与事件处理。

use std::path::{Path, PathBuf};

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::DefaultTerminal;

use crate::cli::PROBE_TIMEOUT;
use crate::errors::{Error, Result};
use crate::mirror::{
    Group, OFFICIAL, ProbeStatus, Protocol, build_endpoint, filter_http_path, filter_rsync_capable,
    intranet_protocol, mirrors, official_endpoint, probe_all, probe_paths, required_base_path,
};
use crate::source::{ApplyOptions, apply, build_plan, ensure_root};
use crate::system::{CloudVendor, Distro, SystemInfo};
use crate::tui::ui;

/// 当前交互模式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,
    Confirm,
}

/// 镜像列表中的一行。
#[derive(Debug, Clone)]
pub struct RowData {
    pub host: String,
    pub label: String,
    pub status: ProbeStatus,
    pub latency_ms: Option<u64>,
}

/// 界面状态。
pub struct App {
    pub system: SystemInfo,
    pub root: PathBuf,
    pub protocol: Protocol,
    pub group: Group,
    pub rows: Vec<RowData>,
    pub selected: usize,
    pub mode: Mode,
    pub status: String,
    pub pending_probe: Option<Group>,
    pub cloud: Option<CloudVendor>,
}

impl App {
    pub fn new(
        system: SystemInfo,
        protocol: Protocol,
        group: Group,
        root: PathBuf,
        cloud: Option<CloudVendor>,
    ) -> Self {
        Self {
            system,
            root,
            protocol,
            group,
            rows: Vec::new(),
            selected: 0,
            mode: Mode::Normal,
            status: format!("Select a mirror and press Enter (group: {})", group.label()),
            pending_probe: Some(group),
            cloud,
        }
    }

    /// 事件主循环，返回 Ok 表示正常退出。
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        loop {
            if self.pending_probe.is_some() {
                terminal
                    .draw(|frame| ui::draw(frame, self))
                    .map_err(|error| Error::io("draw tui", error))?;
                let group = self.pending_probe.take().unwrap_or(self.group);
                self.probe_group(group);
                continue;
            }
            terminal
                .draw(|frame| ui::draw(frame, self))
                .map_err(|error| Error::io("draw tui", error))?;
            let event = event::read().map_err(|error| Error::io("read terminal event", error))?;
            if let Event::Key(key) = event
                && key.kind == KeyEventKind::Press
                && self.handle_key(key.code, key.modifiers)
            {
                break;
            }
        }
        Ok(())
    }

    fn probe_group(&mut self, group: Group) {
        self.group = group;
        let list = mirrors(group);
        let mut entries: Vec<(String, String)> = list
            .iter()
            .map(|mirror| (mirror.host.to_string(), mirror.label.to_string()))
            .collect();
        if group == Group::Default
            && let Some(vendor) = self.cloud
        {
            let intranet = vendor.intranet_host().to_string();
            if !entries.iter().any(|(host, _)| host == &intranet) {
                let label = list
                    .iter()
                    .find(|mirror| vendor.matches_public_host(mirror.host))
                    .map(|mirror| format!("{} (intranet)", mirror.label))
                    .unwrap_or_else(|| format!("{} (intranet)", vendor.display_name()));
                entries.push((intranet, label));
            }
        }
        let hosts: Vec<String> = entries.iter().map(|(host, _)| host.clone()).collect();
        let mut results = probe_all(
            &hosts,
            |host| probe_paths(&self.system, host),
            PROBE_TIMEOUT,
        );
        if self.system.distro == Distro::Gentoo {
            filter_rsync_capable(&mut results, "gentoo-portage", PROBE_TIMEOUT);
        }
        if let Some(path) = required_base_path(&self.system) {
            filter_http_path(&mut results, &path, PROBE_TIMEOUT);
        }
        let mut rows: Vec<RowData> = entries
            .into_iter()
            .zip(results)
            .map(|((host, label), result)| RowData {
                host,
                label,
                status: result.status,
                latency_ms: result.latency_ms,
            })
            .collect();
        rows.push(RowData {
            host: OFFICIAL.to_string(),
            label: "Official source".to_string(),
            status: ProbeStatus::Reachable,
            latency_ms: None,
        });
        // 按延迟升序排列，延迟相同已验证源优先，官方源固定放在最后。
        rows.sort_by_key(row_rank);
        self.selected = self.selected.min(rows.len().saturating_sub(1));
        self.rows = rows;
        self.status = format!(
            "Tested {} mirrors in group '{}' (lowest latency)",
            hosts.len(),
            group.label()
        );
    }

    fn handle_key(&mut self, code: KeyCode, modifiers: KeyModifiers) -> bool {
        if self.mode == Mode::Confirm {
            return self.handle_confirm_key(code);
        }
        match code {
            KeyCode::Char('q') | KeyCode::Esc => return true,
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Tab => self.switch_group(1),
            KeyCode::BackTab => self.switch_group(-1),
            KeyCode::Char('g') if modifiers.contains(KeyModifiers::CONTROL) => self.switch_group(1),
            KeyCode::Char('r') => {
                self.status = format!("Re-testing mirrors in group '{}'...", self.group.label());
                self.pending_probe = Some(self.group);
            }
            KeyCode::Char('p') => {
                self.protocol = match self.protocol {
                    Protocol::Https => Protocol::Http,
                    Protocol::Http => Protocol::Https,
                };
                self.status = format!("Protocol switched to {}", self.protocol.as_str());
            }
            KeyCode::Enter => {
                if self.rows.is_empty() {
                    self.status = "No mirror available yet".to_string();
                } else {
                    self.mode = Mode::Confirm;
                }
            }
            _ => {}
        }
        false
    }

    fn handle_confirm_key(&mut self, code: KeyCode) -> bool {
        match code {
            KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                self.mode = Mode::Normal;
                self.apply_selected();
            }
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                self.mode = Mode::Normal;
                self.status = "Cancelled".to_string();
            }
            _ => {}
        }
        false
    }

    fn move_selection(&mut self, delta: isize) {
        if self.rows.is_empty() {
            return;
        }
        let last = self.rows.len() - 1;
        let next = self.selected as isize + delta;
        self.selected = next.clamp(0, last as isize) as usize;
    }

    fn switch_group(&mut self, direction: isize) {
        let groups = Group::all();
        let index = groups.iter().position(|g| *g == self.group).unwrap_or(0) as isize;
        let count = groups.len() as isize;
        let next = (index + direction).rem_euclid(count) as usize;
        self.group = groups[next];
        self.selected = 0;
        self.rows.clear();
        self.status = format!("Testing mirrors in group '{}'...", self.group.label());
        self.pending_probe = Some(self.group);
    }

    /// 当前选中行最终使用的镜像 host 与协议（自动应用云厂商内网镜像）。
    pub fn selected_target(&self) -> (String, Protocol) {
        let Some(row) = self.rows.get(self.selected) else {
            return (String::new(), self.protocol);
        };
        if row.host == OFFICIAL {
            return (row.host.clone(), self.protocol);
        }
        self.effective_target(&row.host)
    }

    fn effective_target(&self, host: &str) -> (String, Protocol) {
        let Some(vendor) = self.cloud else {
            return (host.to_string(), self.protocol);
        };
        if host == vendor.intranet_host() {
            return (host.to_string(), intranet_protocol(vendor, self.protocol));
        }
        if vendor.matches_public_host(host) {
            let intranet = vendor.intranet_host();
            let available = self
                .rows
                .iter()
                .any(|row| row.host == intranet && row.status == ProbeStatus::Verified);
            if available {
                return (
                    intranet.to_string(),
                    intranet_protocol(vendor, self.protocol),
                );
            }
        }
        (host.to_string(), self.protocol)
    }

    fn apply_selected(&mut self) {
        let Some(row) = self.rows.get(self.selected) else {
            self.status = "No mirror selected".to_string();
            return;
        };
        let is_official = row.host == OFFICIAL;
        let endpoint = if is_official {
            official_endpoint(&self.system, self.protocol)
        } else {
            let (host, protocol) = self.selected_target();
            build_endpoint(&self.system, &host, protocol)
        };
        if self.root == Path::new("/")
            && let Err(error) = ensure_root()
        {
            self.status = format!("Apply failed: {error}");
            return;
        }
        let result = build_plan(&self.system, &endpoint, &self.root)
            .and_then(|plan| apply(&plan, &self.root, &ApplyOptions { backup: true }));
        match result {
            Ok(report) => {
                let files = report.written.len();
                self.status = match report.backup_dir {
                    Some(dir) => format!(
                        "Applied {} ({} file(s), backup: {})",
                        endpoint.display(),
                        files,
                        dir.display()
                    ),
                    None => format!("Applied {} ({} file(s))", endpoint.display(), files),
                };
            }
            Err(error) => self.status = format!("Apply failed: {error}"),
        }
    }
}

fn row_rank(row: &RowData) -> (u64, u8) {
    if row.host == OFFICIAL {
        return (u64::MAX, 3);
    }
    let latency = if row.status == ProbeStatus::Unreachable {
        u64::MAX
    } else {
        row.latency_ms.unwrap_or(u64::MAX)
    };
    let class = match row.status {
        ProbeStatus::Verified => 0,
        ProbeStatus::Reachable => 1,
        ProbeStatus::Unreachable => 2,
    };
    (latency, class)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(host: &str, status: ProbeStatus, latency_ms: Option<u64>) -> RowData {
        RowData {
            host: host.to_string(),
            label: host.to_string(),
            status,
            latency_ms,
        }
    }

    #[test]
    fn sorts_rows_by_latency_with_official_last() {
        let mut rows = [
            row("slow-verified", ProbeStatus::Verified, Some(120)),
            row("filtered", ProbeStatus::Unreachable, Some(1)),
            row("reachable", ProbeStatus::Reachable, Some(5)),
            row("fast-verified", ProbeStatus::Verified, Some(15)),
            row(OFFICIAL, ProbeStatus::Reachable, None),
        ];
        rows.sort_by_key(row_rank);
        let hosts: Vec<&str> = rows.iter().map(|row| row.host.as_str()).collect();
        assert_eq!(
            hosts,
            vec![
                "reachable",
                "fast-verified",
                "slow-verified",
                "filtered",
                OFFICIAL
            ]
        );
    }

    #[test]
    fn sorts_intranet_first_when_latency_is_lowest() {
        let mut rows = [
            row("mirrors.sjtug.sjtu.edu.cn", ProbeStatus::Verified, Some(17)),
            row("mirrors.cloud.aliyuncs.com", ProbeStatus::Verified, Some(1)),
        ];
        rows.sort_by_key(row_rank);
        assert_eq!(rows[0].host, "mirrors.cloud.aliyuncs.com");
    }
}
