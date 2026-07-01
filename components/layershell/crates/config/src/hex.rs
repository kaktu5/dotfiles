use iced::Color;
use serde::{
  Deserialize as _, Deserializer,
  de::{Error as _, Unexpected},
};

const fn try_parse(input: &str) -> Result<Color, ()> {
  let mut digits = match *input.as_bytes() {
    [b'#', ref digits @ ..] if digits.len() == 6 => digits,
    _ => return Err(()),
  };

  let mut rgb = 0_u32;
  #[expect(clippy::as_conversions, reason = "u8 to char cast is loseless")]
  while let [ref byte, ref tail @ ..] = *digits {
    rgb = match (*byte as char).to_digit(16) {
      Some(digit) => (rgb << 4_u8) | digit,
      None => return Err(()),
    };
    digits = tail;
  }

  #[expect(clippy::big_endian_bytes, reason = "converts the value, not memory layout")]
  let [_, r, g, b] = rgb.to_be_bytes();
  Ok(Color::from_rgb8(r, g, b))
}

#[expect(clippy::panic, reason = "a bad literal is a programmer error")]
pub const fn parse(s: &str) -> Color {
  match try_parse(s) {
    Ok(color) => color,
    Err(()) => panic!("invalid hex color, expected #RRGGBB"),
  }
}

pub fn deserialize<'de, D>(deserializer: D) -> Result<Color, D::Error>
where
  D: Deserializer<'de>,
{
  let str = String::deserialize(deserializer)?;
  try_parse(&str).map_err(|()| D::Error::invalid_value(Unexpected::Str(&str), &"a color like #RRGGBB"))
}
