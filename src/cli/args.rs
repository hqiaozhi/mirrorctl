//! clap 命令行参数定义。

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

/// mirrorctl 命令行入口。
#[derive(Debug, Parser)]
#[command(
    name = "mirrorctl",
    version,
    about = "Automatic package mirror switcher for Linux",
    disable_help_subcommand = true
)]
pub struct Cli {
    /// Start the interactive mirror switcher
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Options for automatic mirror switching
    #[command(flatten)]
    pub options: SwitchOptions,
}

/// 自动换源选项。
#[derive(Debug, Clone, Args)]
pub struct SwitchOptions {
    /// Use a specific mirror host and skip speed test
    #[arg(short, long, value_name = "HOST")]
    pub mirror: Option<String>,

    /// Mirror group: default, edu, abroad
    #[arg(short, long, value_name = "GROUP", default_value = "default")]
    pub group: String,

    /// URL protocol: https, http
    #[arg(short, long, value_name = "PROTOCOL", default_value = "https")]
    pub protocol: String,

    /// Use the official source instead of a mirror
    #[arg(long)]
    pub official: bool,

    /// Print planned changes without writing files
    #[arg(long)]
    pub dry_run: bool,

    /// Skip backing up existing source files
    #[arg(long)]
    pub no_backup: bool,

    /// System root directory (advanced)
    #[arg(long, value_name = "DIR", default_value = "/", hide = true)]
    pub root: PathBuf,
}

/// 子命令。
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Start the interactive mirror switcher
    Tui(TuiArgs),
}

/// TUI 子命令选项。
#[derive(Debug, Clone, Args)]
pub struct TuiArgs {
    /// Mirror group: default, edu, abroad
    #[arg(short, long, value_name = "GROUP", default_value = "default")]
    pub group: String,

    /// URL protocol: https, http
    #[arg(short, long, value_name = "PROTOCOL", default_value = "https")]
    pub protocol: String,

    /// System root directory (advanced)
    #[arg(long, value_name = "DIR", default_value = "/", hide = true)]
    pub root: PathBuf,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_default_auto_mode() {
        let cli = Cli::try_parse_from(["mirrorctl"]).expect("parse");
        assert!(cli.command.is_none());
        assert!(cli.options.mirror.is_none());
        assert_eq!(cli.options.group, "default");
        assert_eq!(cli.options.protocol, "https");
        assert!(!cli.options.official);
        assert!(!cli.options.dry_run);
        assert_eq!(cli.options.root, PathBuf::from("/"));
    }

    #[test]
    fn parses_auto_options() {
        let cli = Cli::try_parse_from([
            "mirrorctl",
            "-m",
            "mirrors.ustc.edu.cn",
            "-g",
            "edu",
            "-p",
            "http",
            "--dry-run",
            "--no-backup",
        ])
        .expect("parse");
        assert!(cli.command.is_none());
        assert_eq!(cli.options.mirror.as_deref(), Some("mirrors.ustc.edu.cn"));
        assert_eq!(cli.options.group, "edu");
        assert_eq!(cli.options.protocol, "http");
        assert!(cli.options.dry_run);
        assert!(cli.options.no_backup);
    }

    #[test]
    fn parses_tui_subcommand() {
        let cli =
            Cli::try_parse_from(["mirrorctl", "tui", "-g", "abroad", "-p", "http"]).expect("parse");
        match cli.command {
            Some(Command::Tui(args)) => {
                assert_eq!(args.group, "abroad");
                assert_eq!(args.protocol, "http");
            }
            None => panic!("tui command expected"),
        }
    }
}
