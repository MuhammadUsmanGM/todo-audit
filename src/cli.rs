use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "todo-audit",
    about = "Track and audit TODO comments across your codebase",
    version
)]
pub struct Cli {
    /// Path to scan (defaults to current directory)
    #[arg(default_value = ".")]
    pub path: String,

    /// Show only TODOs older than N days (requires git blame)
    #[arg(long, value_name = "DAYS")]
    pub stale: Option<u64>,

    /// Show only TODOs authored by the current git user
    #[arg(long)]
    pub mine: bool,

    /// Filter by tag type (e.g. TODO, FIXME, HACK)
    #[arg(long = "type", value_name = "TAG")]
    pub tag_type: Option<String>,

    /// Filter by author name (from git blame)
    #[arg(long, value_name = "NAME")]
    pub author: Option<String>,

    /// Output format
    #[arg(long, value_enum, default_value = "text")]
    pub format: OutputFormat,

    /// Disable colored output
    #[arg(long)]
    pub plain: bool,

    /// Filter by file glob pattern
    #[arg(long, value_name = "GLOB")]
    pub file: Option<String>,
}

#[derive(clap::ValueEnum, Clone, Debug)]
pub enum OutputFormat {
    Text,
    Json,
}
