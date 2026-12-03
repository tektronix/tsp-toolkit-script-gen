//! Global status banner state, equivalent to Angular's `StatusService`.

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

use crate::model::{StatusMsg, StatusType};

#[derive(Clone, Copy)]
pub struct StatusState {
    current: Signal<Option<StatusMsg>>,
    /// Incremented on every `show` so delayed clears only remove their own message.
    generation: Signal<u64>,
}

impl StatusState {
    pub fn show(&mut self, msg: StatusMsg) {
        self.current.set(Some(msg));
        *self.generation.write() += 1;
    }

    /// Shows `msg` and clears it after its own `timeout_ms`, falling back to
    /// `default_ms`. A timeout of 0 keeps the message until the next update.
    pub fn show_temporary(&mut self, msg: StatusMsg, default_ms: u64) {
        let timeout_ms = msg.timeout_ms.unwrap_or(default_ms);
        self.show(msg);
        if timeout_ms == 0 {
            return;
        }
        let timeout_ms = u32::try_from(timeout_ms).unwrap_or(u32::MAX);
        let my_generation = *self.generation.peek();
        let mut state = *self;
        spawn(async move {
            TimeoutFuture::new(timeout_ms).await;
            if *state.generation.peek() == my_generation {
                state.clear();
            }
        });
    }

    pub fn show_error(&mut self, message: impl Into<String>) {
        self.show(StatusMsg::new(StatusType::Error, message));
    }

    pub fn clear(&mut self) {
        self.current.set(None);
        *self.generation.write() += 1;
    }

    #[must_use]
    pub fn current(&self) -> Option<StatusMsg> {
        self.current.read().clone()
    }
}

/// Creates the status state; call once in the root component.
pub fn provide_status() -> StatusState {
    use_context_provider(|| StatusState {
        current: Signal::new(None),
        generation: Signal::new(0),
    })
}

pub fn use_status() -> StatusState {
    use_context::<StatusState>()
}
