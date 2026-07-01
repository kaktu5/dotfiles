use iced::Color;
use konst::{
  option::{map, ok_or},
  try_,
};
use serde::{
  Deserialize as _, Deserializer,
  de::{Error as _, Unexpected},
};

#[expect(
  clippy::cast_possible_truncation,
  reason = "`to_digit(16)` returns at most 15, which fits into `u8`"
)]
const fn hex(byte: u8) -> Result<u8, ()> {
  ok_or!(map!((byte as char).to_digit(16), |d| d as u8), ())
}

const fn channel([hi, lo]: [u8; 2]) -> Result<u8, ()> {
  Ok((try_!(hex(hi)) << 4) | try_!(hex(lo)))
}

const fn try_parse(input: &str) -> Result<Color, ()> {
  let [b'#', ref rest @ ..] = *input.as_bytes() else {
    return Err(());
  };
  let (&[r, g, b], &[]) = rest.as_chunks::<2>() else {
    return Err(());
  };

  Ok(Color::from_rgb8(
    try_!(channel(r)),
    try_!(channel(g)),
    try_!(channel(b)),
  ))
}

#[expect(clippy::panic, reason = "invalid hex color panics in const context")]
pub const fn parse(str: &str) -> Color {
  match try_parse(str) {
    Ok(color) => color,
    Err(()) => panic!("invalid hex color, expected #RRGGBB"),
  }
}

pub fn deserialize<'de, D>(deserializer: D) -> Result<Color, D::Error>
where
  D: Deserializer<'de>,
{
  let str = <&str>::deserialize(deserializer)?;
  try_parse(str).map_err(|()| D::Error::invalid_value(Unexpected::Str(str), &"a color like #RRGGBB"))
}
