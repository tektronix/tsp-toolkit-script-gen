//! UI state for the main sweep view (active card, expanders, popups, colours).

use std::collections::HashMap;

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;

use crate::components::controls::dom::scroll_into_view;
use crate::components::draggable::Position;
use crate::components::plot::plot_item_id;
use crate::model::{DeviceIdentity, DeviceIdentityChange, SweepConfig};
use crate::services::websocket::{AppData, Backend};

pub const COLORS: [&str; 7] = [
    "#F6F07D", "#7FBDC6", "#C95B66", "#91CE32", "#FF9832", "#E254A6", "#00E09B",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChannelKind {
    Bias,
    Step,
    Sweep,
}

impl ChannelKind {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bias => "bias",
            Self::Step => "step",
            Self::Sweep => "sweep",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Active {
    pub kind: ChannelKind,
    pub index: usize,
}

/// Which hover tooltip is currently showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hover {
    Expander(ChannelKind),
    Add(ChannelKind),
}

#[derive(Clone, Copy)]
pub struct MainState {
    pub data: AppData,
    pub backend: Backend,
    pub active: Signal<Option<Active>>,
    pub scrolled: Signal<bool>,
    pub color_map: Signal<HashMap<String, String>>,
    pub section_expanded: Signal<HashMap<ChannelKind, bool>>,
    pub channel_expanded: Signal<HashMap<String, bool>>,
    pub show_timing: Signal<bool>,
    pub show_sweep_list: Signal<bool>,
    pub sweep_list_position: Signal<Option<Position>>,
    pub step_list_open: Signal<HashMap<String, bool>>,
    pub step_list_positions: Signal<HashMap<String, Position>>,
    pub hover: Signal<Option<Hover>>,
}

/// DOM id of a channel card, used for scroll-into-view.
#[must_use]
pub fn card_id(uuid: &str) -> String {
    format!("card-{uuid}")
}

impl MainState {
    pub fn new(data: AppData, backend: Backend) -> Self {
        Self {
            data,
            backend,
            active: Signal::new(None),
            scrolled: Signal::new(false),
            color_map: Signal::new(HashMap::new()),
            section_expanded: Signal::new(HashMap::new()),
            channel_expanded: Signal::new(HashMap::new()),
            show_timing: Signal::new(false),
            show_sweep_list: Signal::new(false),
            sweep_list_position: Signal::new(None),
            step_list_open: Signal::new(HashMap::new()),
            step_list_positions: Signal::new(HashMap::new()),
            hover: Signal::new(None),
        }
    }

    /// Assigns palette colours to any channel uuid not yet seen, in order.
    pub fn assign_colors(&mut self, config: &SweepConfig) {
        let uuids = config
            .bias_channels
            .iter()
            .map(|c| c.common_chan_attributes.uuid.clone())
            .chain(
                config
                    .step_channels
                    .iter()
                    .map(|c| c.start_stop_channel.common_chan_attributes.uuid.clone()),
            )
            .chain(
                config
                    .sweep_channels
                    .iter()
                    .map(|c| c.start_stop_channel.common_chan_attributes.uuid.clone()),
            );
        let mut map = self.color_map.write();
        for uuid in uuids {
            if !map.contains_key(&uuid) {
                let color = COLORS[map.len() % COLORS.len()];
                map.insert(uuid, color.to_string());
            }
        }
    }

    #[must_use]
    pub fn color(&self, uuid: &str) -> String {
        self.color_map
            .read()
            .get(uuid)
            .cloned()
            .unwrap_or_else(|| "gray".to_string())
    }

    #[must_use]
    pub fn is_section_expanded(&self, kind: ChannelKind) -> bool {
        self.section_expanded
            .read()
            .get(&kind)
            .copied()
            .unwrap_or(false)
    }

    pub fn set_section_expanded(&mut self, kind: ChannelKind, expanded: bool) {
        self.section_expanded.write().insert(kind, expanded);
    }

    pub fn toggle_section(&mut self, kind: ChannelKind) {
        let current = self.is_section_expanded(kind);
        self.set_section_expanded(kind, !current);
    }

    #[must_use]
    pub fn is_channel_expanded(&self, uuid: &str) -> bool {
        self.channel_expanded
            .read()
            .get(uuid)
            .copied()
            .unwrap_or(false)
    }

    pub fn toggle_channel(&mut self, uuid: &str) {
        let current = self.is_channel_expanded(uuid);
        self.channel_expanded
            .write()
            .insert(uuid.to_string(), !current);
    }

    #[must_use]
    pub fn is_active(&self, kind: ChannelKind, index: usize) -> bool {
        *self.active.read() == Some(Active { kind, index })
    }

    /// Card click: mark active, scroll the card (once) and its plot into view.
    pub fn activate(&mut self, kind: ChannelKind, index: usize, uuid: &str) {
        let target = Active { kind, index };
        if *self.active.peek() != Some(target) {
            self.scrolled.set(false);
        }
        self.active.set(Some(target));
        if !*self.scrolled.peek() {
            scroll_into_view(&card_id(uuid));
            self.scrolled.set(true);
        }
        let plot_id = plot_item_id(uuid);
        spawn(async move {
            TimeoutFuture::new(100).await;
            scroll_into_view(&plot_id);
        });
    }

    /// Finds the uuid of the active channel in `config`, if it still exists.
    /// Uses `peek` so callers inside effects don't subscribe to `active`.
    #[must_use]
    pub fn active_uuid(&self, config: &SweepConfig) -> Option<String> {
        let active = (*self.active.peek())?;
        match active.kind {
            ChannelKind::Bias => config
                .bias_channels
                .get(active.index)
                .map(|c| c.common_chan_attributes.uuid.clone()),
            ChannelKind::Step => config
                .step_channels
                .get(active.index)
                .map(|c| c.start_stop_channel.common_chan_attributes.uuid.clone()),
            ChannelKind::Sweep => config
                .sweep_channels
                .get(active.index)
                .map(|c| c.start_stop_channel.common_chan_attributes.uuid.clone()),
        }
    }

    /// Applies `f` to the shared config and sends it as `evaluate_data`.
    pub fn evaluate(&mut self, f: impl FnOnce(&mut SweepConfig)) {
        let mut config = self.data.sweep_config.write();
        if let Some(c) = config.as_mut() {
            f(c);
            self.backend.evaluate(c);
        }
    }

    /// Applies `f` to the shared config and sends it as `reallocation`.
    pub fn reallocate(&mut self, info: &str, f: impl FnOnce(&mut SweepConfig)) {
        let mut config = self.data.sweep_config.write();
        if let Some(c) = config.as_mut() {
            f(c);
            self.backend.reallocate(info, c);
        }
    }

    pub fn add_channel(&mut self, kind: ChannelKind) {
        self.reallocate(&format!("add,{}", kind.as_str()), |_| {});
    }

    pub fn remove_channel(&mut self, kind: ChannelKind, identity: &DeviceIdentity) {
        self.reallocate(
            &format!(
                "remove,{},{},{}",
                kind.as_str(),
                identity.device_id,
                identity.device_model
            ),
            |c| match kind {
                ChannelKind::Bias => c
                    .bias_channels
                    .retain(|ch| !ch.common_chan_attributes.matches_device(identity)),
                ChannelKind::Step => c.step_channels.retain(|ch| {
                    !ch.start_stop_channel
                        .common_chan_attributes
                        .matches_device(identity)
                }),
                ChannelKind::Sweep => c.sweep_channels.retain(|ch| {
                    !ch.start_stop_channel
                        .common_chan_attributes
                        .matches_device(identity)
                }),
            },
        );
    }

    pub fn change_device(&mut self, kind: ChannelKind, change: &DeviceIdentityChange) {
        self.reallocate(
            &format!(
                "update,{},{},{},{},{}",
                kind.as_str(),
                change.old.device_id,
                change.new.device_id,
                change.old.device_model,
                change.new.device_model
            ),
            |_| {},
        );
    }
}
