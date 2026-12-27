//! 交互式换源界面。

mod app;
mod ui;

use std::io::{IsTerminal, stdin, stdout};
use std::path::Path;

use crate::errors::{Error, Result};
use crate::mirror::{Group, Protocol};
use crate::system::{detect, detect_cloud};

/// 启动 TUI，退出时自动恢复终端。
pub fn run(root: &Path, protocol: Protocol, initial_group: Group) -> Result<()> {
    if !stdin().is_terminal() || !stdout().is_terminal() {
        return Err(Error::Input(
            "tui requires an interactive terminal (stdin and stdout must be a TTY)".to_string(),
        ));
    }
    let system = detect(root)?;
    let cloud = if root == Path::new("/") {
        detect_cloud()
    } else {
        None
    };
    let mut app = app::App::new(system, protocol, initial_group, root.to_path_buf(), cloud);
    let mut terminal = ratatui::init();
    let result = app.run(&mut terminal);
    ratatui::restore();
    result
}
