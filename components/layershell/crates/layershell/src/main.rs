mod daemon;
mod state;
mod ui;

use std::path::PathBuf;

use daemon::Daemon;
use konst::option::unwrap_or;
use layershell_config as config;
use misstep::Result;
use pound::Parse;
use smol::channel;

const VERSION: &str = unwrap_or!(option_env!("NIX_DRV_VERSION"), env!("CARGO_PKG_VERSION"));

/// Wayland shell daemon
#[derive(Parse)]
#[expect(
  clippy::doc_paragraphs_missing_punctuation,
  reason = "doc comments are rendered as `--help` text"
)]
#[pound(version = VERSION)]
struct Args {
  /// Path to the TOML configuration file
  #[pound(long, env = "LAYERSHELL_CONFIG")]
  config: Option<PathBuf>,
}

fn main() -> Result<()> {
  misstep::install_panic_hook();

  let args = Args::parse();
  if let Some(ref config_path) = args.config {
    config::set(config_path)?;
  }

  let (fatal_tx, fatal_rx) = channel::bounded(1);
  let result = iced::daemon(move || Daemon::boot(fatal_tx.clone()), Daemon::update, Daemon::view)
    .subscription(Daemon::subscription)
    .theme(Daemon::theme)
    .run();

  if let Ok(report) = fatal_rx.try_recv() {
    return Err(report);
  }

  result.map_err(Into::into)
}
