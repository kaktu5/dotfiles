use iced::{Border, Theme, widget::container};
use layershell_config as config;

#[inline]
#[must_use]
pub fn surface(theme: &Theme) -> container::Style {
  let palette = theme.palette();
  container::Style {
    background: Some(palette.background.into()),
    text_color: Some(palette.text),
    ..Default::default()
  }
}

#[inline]
#[must_use]
pub fn card(_: &Theme) -> container::Style {
  let colors = &config::current().theme;
  container::Style {
    background: Some(colors.bg2.into()),
    text_color: Some(colors.fg0),
    border: Border {
      radius: 6.0.into(),
      ..Default::default()
    },
    ..Default::default()
  }
}
