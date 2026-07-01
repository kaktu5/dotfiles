use std::{
  any::TypeId,
  collections::HashMap,
  hash::{Hash, Hasher},
};

use iced::{
  Element, Subscription, Task, Theme, event,
  event::wayland::{Event as WaylandEvent, OutputEvent},
  platform_specific::{
    runtime::wayland::layer_surface::{IcedOutput, SctkLayerSurfaceSettings},
    shell::wayland::commands::layer_surface::{Anchor, Layer, destroy_layer_surface, get_layer_surface},
  },
  widget::text,
  window,
};
use layershell_config as config;
use layershell_subsystems::{Event, Events, Handles};
use misstep::Report;
use smol::channel::Sender;
use wayland_client::protocol::wl_output::WlOutput;

use crate::{state::State, ui::bar};

pub enum Message {
  Subsystem(Event),
  OutputAdded(WlOutput),
  OutputRemoved(WlOutput),
  Bar(bar::Message),
  Failed(Report),
}

enum Surface {
  Bar(WlOutput),
}

impl Surface {
  fn settings(&self, id: window::Id) -> SctkLayerSurfaceSettings {
    match *self {
      Self::Bar(ref output) => SctkLayerSurfaceSettings {
        id,
        layer: Layer::Top,
        anchor: Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT,
        size: Some((Some(bar::WIDTH), None)),
        exclusive_zone: bar::WIDTH.cast_signed(),
        output: IcedOutput::Output(output.clone()),
        namespace: "layershell-bar".into(),
        ..Default::default()
      },
    }
  }
}

pub struct Daemon {
  surfaces: HashMap<window::Id, Surface>,
  state: State,
  _handles: Handles,
  events: Events,
  theme: Theme,
  fatal: Sender<Report>,
}

impl Daemon {
  pub fn boot(fatal: Sender<Report>) -> (Self, Task<Message>) {
    let (handles, supervisor, events) = Handles::spawn();
    let app = Self {
      surfaces: HashMap::new(),
      state: State::new(),
      _handles: handles,
      events,
      theme: layershell_theme::create(&config::current().theme),
      fatal,
    };
    (app, Task::perform(supervisor.failure(), Message::Failed))
  }

  pub fn update(&mut self, message: Message) -> Task<Message> {
    match message {
      Message::Subsystem(event) => {
        self.state.apply(&event);
        self.react(&event)
      },
      Message::Bar(message) => match message {},
      Message::OutputAdded(output) => match self.bar_id(&output) {
        Some(_) => Task::none(),
        None => self.open(Surface::Bar(output)),
      },
      Message::OutputRemoved(output) => match self.bar_id(&output) {
        Some(id) => {
          self.surfaces.remove(&id);
          destroy_layer_surface(id)
        },
        None => Task::none(),
      },
      Message::Failed(report) => {
        drop(self.fatal.try_send(report));
        iced::exit()
      },
    }
  }

  #[expect(clippy::needless_pass_by_ref_mut, clippy::unused_self, reason = "tmp")]
  fn react(&mut self, event: &Event) -> Task<Message> {
    match *event {
      Event::Time(_) => Task::none(),
    }
  }

  fn bar_id(&self, output: &WlOutput) -> Option<window::Id> {
    self.surfaces.iter().find_map(|(id, surface)| match *surface {
      Surface::Bar(ref o) if o == output => Some(*id),
      Surface::Bar(_) => None,
    })
  }

  fn open(&mut self, surface: Surface) -> Task<Message> {
    let id = window::Id::unique();
    let task = get_layer_surface(surface.settings(id));
    self.surfaces.insert(id, surface);
    task
  }

  pub fn view(&self, id: window::Id) -> Element<'_, Message> {
    match self.surfaces.get(&id) {
      Some(&Surface::Bar(_)) => bar::view(&self.state).map(Message::Bar),
      None => text("").into(),
    }
  }

  pub fn subscription(&self) -> Subscription<Message> {
    Subscription::batch([
      event::listen_with(on_event),
      Subscription::run_with(Feed(self.events.clone()), |feed| feed.0.clone()).map(Message::Subsystem),
    ])
  }

  pub fn theme(&self, _: window::Id) -> Theme {
    self.theme.clone()
  }
}

struct Feed(Events);

impl Hash for Feed {
  fn hash<H>(&self, state: &mut H)
  where
    H: Hasher,
  {
    TypeId::of::<Self>().hash(state);
  }
}

fn on_event(event: iced::Event, _status: event::Status, _window: window::Id) -> Option<Message> {
  let iced::Event::PlatformSpecific(event::PlatformSpecific::Wayland(WaylandEvent::Output(evt, output))) = event else {
    return None;
  };

  match evt {
    OutputEvent::Created(info) => {
      let name = info?.name?;
      (name != "FALLBACK").then_some(Message::OutputAdded(output))
    },
    OutputEvent::Removed => Some(Message::OutputRemoved(output)),
    OutputEvent::InfoUpdate(_) => None,
  }
}
