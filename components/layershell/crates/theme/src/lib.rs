pub mod style;

use iced::{Theme, theme::Palette};
use layershell_config::Theme as Colors;

#[inline]
#[must_use]
pub fn create(colors: &Colors) -> Theme {
  Theme::custom("ktu5".to_owned(), Palette {
    background: colors.bg0,
    text: colors.fg0,
    primary: colors.blue,
    success: colors.green,
    warning: colors.yellow,
    danger: colors.red,
  })
}
