mod hex;

use std::{
  env::var_os,
  fs,
  path::{Path, PathBuf},
  sync::OnceLock,
};

use iced::Color;
use misstep::{Result, ResultExt as _};
use serde::Deserialize;

pub static CONFIG: OnceLock<Config> = OnceLock::new();

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
  #[serde(default)]
  pub daemon: Daemon,
  #[serde(default)]
  pub shell: Shell,
  #[serde(default)]
  pub theme: Theme,
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Daemon {
  pub state_directory: PathBuf,
  pub cache_directory: PathBuf,
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Shell {
  pub primary_monitor: Option<String>,
}

#[derive(Deserialize)]
#[rustfmt::skip]
#[serde(default, deny_unknown_fields)]
pub struct Theme {
  #[serde(with = "hex")] pub bg0: Color,
  #[serde(with = "hex")] pub bg1: Color,
  #[serde(with = "hex")] pub bg2: Color,
  #[serde(with = "hex")] pub bg3: Color,

  #[serde(with = "hex")] pub fg0: Color,
  #[serde(with = "hex")] pub fg1: Color,

  #[serde(with = "hex")] pub red: Color,
  #[serde(with = "hex")] pub green: Color,
  #[serde(with = "hex")] pub yellow: Color,
  #[serde(with = "hex")] pub blue: Color,
  #[serde(with = "hex")] pub purple: Color,
  #[serde(with = "hex")] pub cyan: Color,
}

impl Default for Daemon {
  #[inline]
  fn default() -> Self {
    Self {
      state_directory: xdg_dir("XDG_STATE_HOME", ".local/state").join("layershell"),
      cache_directory: xdg_dir("XDG_CACHE_HOME", ".cache").join("layershell"),
    }
  }
}

impl Default for Shell {
  #[inline]
  fn default() -> Self {
    Self { primary_monitor: None }
  }
}

impl Default for Theme {
  #[inline]
  fn default() -> Self {
    Self {
      bg0: hex::parse("#050808"),
      bg1: hex::parse("#070a0a"),
      bg2: hex::parse("#0b0f10"),
      bg3: hex::parse("#101314"),

      fg0: hex::parse("#d9dfe1"),
      fg1: hex::parse("#c9cfd1"),

      red: hex::parse("#e08398"),
      green: hex::parse("#99b782"),
      yellow: hex::parse("#f5cb96"),
      blue: hex::parse("#8ba9c1"),
      purple: hex::parse("#aeaed1"),
      cyan: hex::parse("#9bb4bc"),
    }
  }
}

#[expect(clippy::missing_panics_doc, reason = "`CONFIG` is set once at startup")]
#[inline]
pub fn set(path: &Path) -> Result<()> {
  let content = fs::read_to_string(path).with_context(|| format!("failed to read config file `{}`", path.display()))?;
  let cfg: Config =
    toml::from_str(&content).with_context(|| format!("failed to parse config file `{}`", path.display()))?;

  #[expect(clippy::unwrap_used, reason = "`CONFIG` is set once at startup in `main`")]
  CONFIG.set(cfg).ok().unwrap();

  Ok(())
}

#[inline]
pub fn current() -> &'static Config {
  CONFIG.get_or_init(Config::default)
}

#[expect(clippy::panic, reason = "no usable home directory is unrecoverable")]
fn xdg_dir(xdg_var: &str, home_relative: &str) -> PathBuf {
  var_os(xdg_var)
    .map(PathBuf::from)
    .filter(|path| path.is_absolute())
    .or_else(|| {
      var_os("HOME")
        .map(|home| PathBuf::from(home).join(home_relative))
        .filter(|path| path.is_absolute())
    })
    .unwrap_or_else(|| {
      panic!("cannot determine `{xdg_var}` directory: neither ${xdg_var} nor $HOME is set to an absolute path")
    })
}
