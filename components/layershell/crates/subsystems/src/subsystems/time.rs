use std::{io, os::fd::OwnedFd};

use jiff::{Timestamp, ZonedDateTime};
use misstep::Result;
use rustix::{
  io as rustix_io,
  time::{Itimerspec, TimerfdClockId, TimerfdFlags, TimerfdTimerFlags, Timespec, timerfd_create, timerfd_settime},
};
use smol::Async;

use crate::runtime::{Io, Subsystem};

pub struct Time;

pub enum Event {
  Now(ZonedDateTime),
}

impl Subsystem for Time {
  type Event = Event;
  type Command = !;

  #[inline]
  async fn run(io: Io<Self>) -> Result<!> {
    let ticker = Ticker::new()?;
    let mut last: Option<ZonedDateTime> = None;
    loop {
      ticker.arm()?;

      let current = now();
      if last.as_ref() != Some(&current) {
        last = Some(current.clone());
        io.emit(Event::Now(current))?;
      }

      ticker.wait().await?;
    }
  }
}

#[inline]
#[must_use]
pub fn now() -> ZonedDateTime {
  let now = ZonedDateTime::now();
  now.with().second(0).subsec_nanosecond(0).build().unwrap_or(now)
}

struct Ticker {
  timer: Async<OwnedFd>,
}

impl Ticker {
  fn new() -> Result<Self, io::Error> {
    let fd = timerfd_create(TimerfdClockId::Realtime, TimerfdFlags::NONBLOCK | TimerfdFlags::CLOEXEC)?;
    Ok(Self { timer: Async::new(fd)? })
  }

  fn arm(&self) -> Result<(), io::Error> {
    let next = (Timestamp::now().as_second().div_euclid(60) + 1) * 60;

    timerfd_settime(
      self.timer.get_ref(),
      TimerfdTimerFlags::ABSTIME | TimerfdTimerFlags::CANCEL_ON_SET,
      &Itimerspec {
        it_interval: Timespec { tv_sec: 0, tv_nsec: 0 },
        it_value: Timespec {
          tv_sec: next,
          tv_nsec: 0,
        },
      },
    )?;
    Ok(())
  }

  async fn wait(&self) -> Result<(), io::Error> {
    let read = self
      .timer
      .read_with(|fd| rustix_io::read(fd, &mut [0_u8; 8]).map_err(io::Error::from))
      .await;

    match read {
      Ok(_) => Ok(()),
      Err(e) if e.raw_os_error() == Some(rustix_io::Errno::CANCELED.raw_os_error()) => Ok(()),
      Err(e) => Err(e),
    }
  }
}
