use iced::{
  Alignment, Element, Length,
  widget::{column, container, text},
};
use layershell_theme::style;

use crate::state::State;

pub const WIDTH: u32 = 32;

#[expect(clippy::empty_enums, reason = "bar has no messages")]
pub enum Message {}

pub fn view(state: &State) -> Element<'_, Message> {
  let (hour, minute) = (state.time.hour(), state.time.minute());

  container(
    column![text(format!("{hour:02}")), text(format!("{minute:02}"))]
      .spacing(4)
      .align_x(Alignment::Center),
  )
  .width(Length::Fill)
  .height(Length::Fill)
  .padding(8)
  .style(style::surface)
  .into()
}
