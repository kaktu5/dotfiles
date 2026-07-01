use jiff::ZonedDateTime;
use layershell_subsystems::{Event, time};

pub struct State {
  pub time: ZonedDateTime,
}

impl State {
  pub fn new() -> Self {
    Self { time: time::now() }
  }

  pub fn apply(&mut self, event: &Event) {
    match *event {
      Event::Time(time::Event::Now(ref now)) => self.time = now.clone(),
    }
  }
}
