use std::{error::Error, fmt, future::Future, mem};

use misstep::Result;
use smol::{
  channel::{Receiver, RecvError, Sender, TrySendError, bounded},
  future,
};

use crate::Event;

pub trait Subsystem: Sized + 'static {
  type Event: Into<Event> + Send + 'static;
  type Command: Send + 'static;

  fn run(io: Io<Self>) -> impl Future<Output = Result<!>> + Send;
}

#[derive(Debug)]
pub struct Closed;

impl<T> From<TrySendError<T>> for Closed {
  #[inline]
  fn from(_: TrySendError<T>) -> Self {
    Self
  }
}

impl From<RecvError> for Closed {
  #[inline]
  fn from(_: RecvError) -> Self {
    Self
  }
}

impl fmt::Display for Closed {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
    f.write_str("channel closed")
  }
}

impl Error for Closed {}

pub enum Input<C, T> {
  Command(C),
  Source(T),
}

pub struct Io<S: Subsystem> {
  events: Sender<Event>,
  commands: Receiver<S::Command>,
}

impl<S: Subsystem> Io<S> {
  pub(crate) const fn new(events: Sender<Event>, commands: Receiver<S::Command>) -> Self {
    Self { events, commands }
  }

  #[inline]
  pub fn emit(&self, event: S::Event) -> Result<(), Closed> {
    self.events.try_send(event.into()).map_err(Closed::from)
  }

  #[inline]
  pub async fn select<T, F>(&self, source: F) -> Input<S::Command, T>
  where
    F: Future<Output = T>,
  {
    let command = async {
      match self.commands.recv().await {
        Ok(command) => Input::Command(command),
        Err(RecvError) => future::pending().await,
      }
    };
    future::or(command, async { Input::Source(source.await) }).await
  }
}

pub struct Reply<R>(Sender<R>);

impl<R> Reply<R> {
  #[inline]
  pub fn send(self, value: R) {
    mem::drop(self.0.try_send(value));
  }
}

pub struct Handle<S: Subsystem>(Sender<S::Command>);

impl<S: Subsystem> Handle<S> {
  pub(crate) const fn new(commands: Sender<S::Command>) -> Self {
    Self(commands)
  }

  #[inline]
  pub fn send(&self, command: S::Command) {
    mem::drop(self.0.try_send(command));
  }

  #[inline]
  pub fn ask<R, F>(&self, command: F) -> impl Future<Output = Result<R, Closed>> + Send + 'static
  where
    F: FnOnce(Reply<R>) -> S::Command,
    R: Send + 'static,
  {
    let (tx, rx) = bounded(1);
    let sent = self.0.try_send(command(Reply(tx))).map(|()| rx).map_err(Closed::from);
    async move { sent?.recv().await.map_err(Closed::from) }
  }
}

impl<S: Subsystem> Clone for Handle<S> {
  #[inline]
  fn clone(&self) -> Self {
    Self(self.0.clone())
  }
}
