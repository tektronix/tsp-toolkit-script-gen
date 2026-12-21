//! Global status banner state, equivalent to Angular's `StatusService`.

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

use crate::model::{StatusMsg, StatusType};

const DEFAULT_STATUS_MS: u64 = 5000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BannerEntry {
    id: u64,
    pub status: StatusMsg,
}

#[derive(Default)]
struct BannerMessages {
    events: Vec<BannerEntry>,
    conditions: Vec<BannerEntry>,
    next_id: u64,
}

impl BannerMessages {
    fn add(&mut self, msg: StatusMsg) -> BannerEntry {
        if let Some(index) = self.events.iter().position(|entry| {
            entry.status.status_type == msg.status_type && entry.status.message == msg.message
        }) {
            self.events.remove(index);
        }

        let entry = self.new_entry(msg);
        self.events.insert(0, entry.clone());
        entry
    }

    fn set_conditions(&mut self, statuses: Vec<StatusMsg>) {
        self.conditions = statuses
            .into_iter()
            .map(|status| self.new_entry(status))
            .collect();
    }

    fn remove(&mut self, entry: &BannerEntry) {
        self.events.retain(|current| current.id != entry.id);
        self.conditions.retain(|current| current.id != entry.id);
    }

    fn clear_events(&mut self) {
        self.events.clear();
    }

    fn visible(&self) -> Vec<BannerEntry> {
        self.events
            .iter()
            .chain(&self.conditions)
            .cloned()
            .collect()
    }

    fn new_entry(&mut self, status: StatusMsg) -> BannerEntry {
        let id = self.next_id;
        self.next_id = self
            .next_id
            .checked_add(1)
            .expect("status banner entry id overflow");
        BannerEntry { id, status }
    }
}

#[derive(Clone, Copy)]
pub struct StatusState {
    messages: Signal<BannerMessages>,
}

impl StatusState {
    /// Adds an event banner and removes it after its timeout (5 seconds by
    /// default). A timeout of 0 keeps the message until explicitly cleared.
    pub fn add(&mut self, msg: StatusMsg) -> BannerEntry {
        let timeout_ms = msg.timeout_ms.unwrap_or(DEFAULT_STATUS_MS);
        let entry = self.messages.write().add(msg);
        if timeout_ms == 0 {
            return entry;
        }
        let timeout_ms = u32::try_from(timeout_ms).unwrap_or(u32::MAX);
        let mut state = *self;
        let timed_entry = entry.clone();
        spawn(async move {
            TimeoutFuture::new(timeout_ms).await;
            state.remove(&timed_entry);
        });
        entry
    }

    pub fn set_conditions(&mut self, statuses: Vec<StatusMsg>) {
        self.messages.write().set_conditions(statuses);
    }

    pub fn show_error(&mut self, message: impl Into<String>) {
        let mut msg = StatusMsg::new(StatusType::Error, message);
        msg.timeout_ms = Some(0);
        self.add(msg);
    }

    pub fn clear(&mut self) {
        self.messages.write().clear_events();
    }

    #[must_use]
    pub fn entries(&self) -> Vec<BannerEntry> {
        self.messages.read().visible()
    }

    pub fn remove(&mut self, entry: &BannerEntry) {
        self.messages.write().remove(entry);
    }
}

/// Creates the status state; call once in the root component.
pub fn provide_status() -> StatusState {
    use_context_provider(|| StatusState {
        messages: Signal::new(BannerMessages::default()),
    })
}

pub fn use_status() -> StatusState {
    use_context::<StatusState>()
}

#[cfg(test)]
mod tests {
    use super::BannerMessages;
    use crate::model::{StatusMsg, StatusType};

    fn status(message: &str) -> StatusMsg {
        StatusMsg::new(StatusType::Error, message)
    }

    #[test]
    fn conditions_replace_as_a_snapshot_and_survive_event_clear() {
        let mut messages = BannerMessages::default();
        messages.set_conditions(vec![status("invalid one"), status("invalid two")]);
        messages.add(status("operation failed"));

        messages.clear_events();
        assert_eq!(
            messages
                .visible()
                .iter()
                .map(|entry| entry.status.message.as_str())
                .collect::<Vec<_>>(),
            ["invalid one", "invalid two"]
        );

        messages.set_conditions(vec![status("invalid two")]);
        assert_eq!(messages.visible().len(), 1);
        assert_eq!(messages.visible()[0].status.message, "invalid two");
    }

    #[test]
    fn replacing_an_event_gives_old_timeouts_a_stale_identity() {
        let mut messages = BannerMessages::default();
        let old = messages.add(status("same message"));
        let replacement = messages.add(status("same message"));

        messages.remove(&old);
        assert_eq!(messages.visible(), [replacement]);
    }
}
