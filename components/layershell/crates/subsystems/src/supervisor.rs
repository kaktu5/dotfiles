use std::{any, convert::identity, future::Future as _, panic::AssertUnwindSafe, pin::Pin, task::Poll};

use misstep::{Report, ResultExt as _, report};
use smol::{
  Task,
  channel::{Sender, unbounded},
  future,
  future::FutureExt as _,
};

use crate::{
  Event, Events,
  runtime::{Handle, Io, Subsystem},
};

type Worker = Task<misstep::Result<!>>;

pub struct Supervisor(Vec<Worker>);

impl Supervisor {
  #[inline]
  pub async fn failure(mut self) -> Report {
    future::poll_fn(|cx| {
      self
        .0
        .iter_mut()
        .find_map(|worker| match Pin::new(worker).poll(cx) {
          Poll::Ready(result) => Some(result),
          Poll::Pending => None,
        })
        .map_or(Poll::Pending, |result| {
          Poll::Ready(result.map_or_else(identity, |never| match never {}))
        })
    })
    .await
  }
}

pub struct Spawner {
  events: Sender<Event>,
  workers: Vec<Worker>,
}

impl Spawner {
  pub(crate) fn new() -> (Self, Events) {
    let (events, rx) = unbounded();
    (
      Self {
        events,
        workers: Vec::new(),
      },
      rx,
    )
  }

  pub(crate) fn spawn<S>(&mut self) -> Handle<S>
  where
    S: Subsystem,
  {
    let (commands_tx, commands) = unbounded();
    let io = Io::new(self.events.clone(), commands);
    self.workers.push(smol::spawn(async move {
      AssertUnwindSafe(async move { S::run(io).await })
        .catch_unwind()
        .await
        .unwrap_or_else(|_| Err(report!("panicked")))
        .with_context(|| format!("`{}` subsystem failed", any::type_name::<S>()))
    }));
    Handle::new(commands_tx)
  }

  pub(crate) fn finish(self) -> Supervisor {
    Supervisor(self.workers)
  }
}
