#![expect(clippy::pub_use, reason = "flat public paths for subsystems")]

mod runtime;
mod supervisor;

use smol::channel::Receiver;
use supervisor::{Spawner, Supervisor};

use crate::runtime::{Handle, Subsystem};

pub type Events = Receiver<Event>;

macro_rules! wire_subsystems {
  ($($module:ident :: $ty:ident),+ $(,)?) => {
    mod subsystems {
      $(pub mod $module;)+
    }
    pub use subsystems::{$($module),+};

    pub enum Event {
      $($ty(<$module::$ty as Subsystem>::Event)),+
    }

    $(
      impl From<<$module::$ty as Subsystem>::Event> for Event {
        #[inline]
        fn from(event: <$module::$ty as Subsystem>::Event) -> Self {
          Self::$ty(event)
        }
      }
    )+

    pub struct Handles {
      $(pub $module: Handle<$module::$ty>),+
    }

    impl Handles {
      #[inline]
      #[must_use]
      pub fn spawn() -> (Self, Supervisor, Events) {
        let (mut spawner, events) = Spawner::new();
        let handles = Self {
          $($module: spawner.spawn::<$module::$ty>()),+
        };
        (handles, spawner.finish(), events)
      }
    }
  };
}

wire_subsystems! {
  time::Time,
}
