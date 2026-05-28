//! `iop` — a modern iotop in Rust.
//!
//! Phase 3 deliverable. Placeholder skeleton; see DESIGN.md & ROADMAP.md.

use anyhow::Result;
use clap::Parser;

/// `iop` — eBPF-powered iotop replacement.
#[derive(Parser, Debug)]
#[command(name = "iop", version, about)]
struct Cli {
    /// Refresh interval in milliseconds.
    #[arg(long, default_value = "1000")]
    interval: u64,

    /// Show only processes with non-zero IO.
    #[arg(long)]
    only_active: bool,

    /// Group by cgroup / container / pod.
    #[arg(long, value_parser = ["none", "cgroup", "container", "pod"], default_value = "none")]
    group_by: String,

    /// Sort by column.
    #[arg(long, value_parser = ["bytes", "iops", "latency", "pid"], default_value = "bytes")]
    sort: String,

    /// Output mode: tui (default), ndjson (one event per line), summary (top-N every interval).
    #[arg(short = 'o', long, default_value = "tui")]
    output: String,

    /// Run for N seconds and exit (batch mode).
    #[arg(long)]
    duration: Option<u64>,

    /// Verbose diagnostics.
    #[arg(short = 'v', long, action = clap::ArgAction::Count)]
    verbose: u8,
}

#[tokio::main]
async fn main() -> Result<()> {
    let _cli = Cli::parse();
    anyhow::bail!("iop: not yet implemented. Phase 3 deliverable. See ROADMAP.md.")
}
