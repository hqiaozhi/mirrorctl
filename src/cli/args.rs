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
    /// List available sources with id, name and address
    #[arg(short, long)]
    pub list: bool,

    /// List supported Linux distributions
    #[arg(short = 'd', long)]
    pub distros: bool,

    /// Use a source by id and skip speed test
    #[arg(
        short = 'u',
        long = "use",
        value_name = "ID",
        conflicts_with = "mirror"
    )]
    pub use_source: Option<String>,

    /// Use a specific mirror host and skip speed test
    #[arg(short, long, value_name = "HOST")]
    pub mirror: Option<String>,

    /// Mirror group: default, edu, abroad (probe all when omitted)
    #[arg(short, long, value_name = "GROUP")]
    pub group: Option<String>,

    /// URL protocol: https, http (default: https)
    #[arg(
        short,
        long,
        value_name = "PROTOCOL",
        conflicts_with_all = ["https", "http"]
    )]
    pub protocol: Option<String>,

    /// Use https protocol (default)
    #[arg(long, conflicts_with = "http")]
    pub https: bool,

    /// Use http protocol
    #[arg(long)]
    pub http: bool,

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
        assert!(!cli.options.list);
        assert!(!cli.options.distros);
        assert!(cli.options.use_source.is_none());
        assert!(cli.options.mirror.is_none());
        assert!(cli.options.group.is_none());
        assert!(cli.options.protocol.is_none());
        assert!(!cli.options.https);
        assert!(!cli.options.http);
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
        assert_eq!(cli.options.mirror.as_deref(), Some("mirrors.ustc.edu.cn"));
        assert_eq!(cli.options.group.as_deref(), Some("edu"));
        assert_eq!(cli.options.protocol.as_deref(), Some("http"));
        assert!(cli.options.dry_run);
        assert!(cli.options.no_backup);
    }

    #[test]
    fn parses_list_flag() {
        let cli = Cli::try_parse_from(["mirrorctl", "--list"]).expect("parse");
        assert!(cli.options.list);
        let short = Cli::try_parse_from(["mirrorctl", "-l"]).expect("parse");
        assert!(short.options.list);
    }

    #[test]
    fn parses_distros_flag() {
        let long = Cli::try_parse_from(["mirrorctl", "--distros"]).expect("parse");
        assert!(long.options.distros);
        let short = Cli::try_parse_from(["mirrorctl", "-d"]).expect("parse");
        assert!(short.options.distros);
    }

    #[test]
    fn parses_use_with_protocol_flags() {
        let cli = Cli::try_parse_from(["mirrorctl", "-u", "aliyun", "--http"]).expect("parse");
        assert_eq!(cli.options.use_source.as_deref(), Some("aliyun"));
        assert!(cli.options.http);
        assert!(!cli.options.https);

        let https = Cli::try_parse_from(["mirrorctl", "--use", "tuna", "--https"]).expect("parse");
        assert_eq!(https.options.use_source.as_deref(), Some("tuna"));
        assert!(https.options.https);
    }

    #[test]
    fn rejects_conflicting_options() {
        assert!(Cli::try_parse_from(["mirrorctl", "-u", "aliyun", "--http", "--https"]).is_err());
        assert!(
            Cli::try_parse_from(["mirrorctl", "-u", "aliyun", "-p", "http", "--http"]).is_err()
        );
        assert!(
            Cli::try_parse_from(["mirrorctl", "-u", "aliyun", "-m", "mirrors.aliyun.com"]).is_err()
        );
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
