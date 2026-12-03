use std::{any::Any, collections::HashMap};

use crate::{
    instr_metadata::base_metadata::BaseMetadata,
    model::{
        chan_data::{
            channel_range::ChannelRange, default_channel::CommonChanAttributes,
            start_stop_channel::StartStopChannel,
        },
        sweep_data::{
            parameters::{ParameterFloat, ParameterString},
            sweep_config::SweepConfig,
        },
    },
};

use super::function::FunctionModel;
use script_aggregator::script_buffer::ScriptBuffer;
use script_templates::{error::Result, FunctionTemplate};
use serde::Serialize;

/// [`SweepModel`] is an aggregation of [`FunctionModel`] that represents the `Sweep()` function of the script.
/// This function executes a nested step/sweep operation and is optional in the generated script.
#[derive(Debug)]
pub struct SweepModel {
    type_: String,
    description: String,

    template: FunctionTemplate,
}

/// The values referenced by the Sweep template.
///
/// Everything that is known when the script is generated (channel locations, event IDs, loop
/// counts, which trigger-model blocks are needed, etc.) is resolved here so that the template
/// can emit straight-line TSP code for each channel.
#[derive(Debug, Serialize)]
struct SweepContext {
    /// Messages for configuration problems that must stop the script before it runs.
    errors: Vec<String>,

    /// The number of points of the step channels, if there are any.
    step_points: Option<String>,
    /// The number of points of the sweep channels, if there are any.
    sweep_points: Option<String>,
    /// Only present if there are both step and sweep channels.
    step_to_sweep_delay: Option<String>,
    nplc: Option<String>,
    aperture: Option<String>,
    source_delay: Option<String>,
    measure_delay: Option<String>,
    measure_count: String,

    /// The number of iterations of the step loop, if there are step channels.
    step_count: Option<String>,
    /// The number of iterations of the sweep loop, if there are sweep channels.
    sweep_count: Option<String>,
    /// The total number of points, used by the bias channels.
    total_count: String,

    /// The number of nodes passed to `tsplink.initialize()`. Only present if a channel is on a
    /// remote node.
    tsplink_node_count: Option<usize>,
    /// The nodes used by the channels, starting with the node of the leader.
    nodes: Vec<NodeContext>,

    /// The bias, step and sweep channels, in that order. The first channel is the leader.
    channels: Vec<ChannelContext>,

    /// Events stored in the script's `sync` table (e.g., `sync.meas_start`).
    sync_events: Vec<SyncEventContext>,
    /// TSP-Link trigger lines driven directly by a single event.
    drivers: Vec<DriverContext>,
    /// Events that combine several events with trigger blenders.
    blenders: Vec<BlenderContext>,

    /// Whether there are bias channels (without them there is no bias phase).
    has_bias: bool,
    /// Whether the leader has other channels to wait for in each phase.
    wait_bias_done: bool,
    wait_step_done: bool,
    wait_sweep_done: bool,
    wait_meas_done: bool,

    /// The header line of the results table.
    results_header: String,
    /// The buffers that make up the columns of the results table.
    results: Vec<ResultContext>,
}

/// A column of the results table.
#[derive(Debug, Serialize)]
struct ResultContext {
    /// The name of the channel in the script (e.g., bias1)
    channel: String,
    /// e.g., defbuffer1
    buffer: &'static str,
}

/// A node used by the channels and the modes of the TSP-Link trigger lines it uses.
#[derive(Debug, Serialize)]
struct NodeContext {
    /// e.g., localnode, node[2]
    name: String,
    lines: Vec<LineModeContext>,
}

/// The mode of a TSP-Link trigger line of a node.
#[derive(Debug, Serialize)]
struct LineModeContext {
    /// The script constant holding the line number (e.g., `ALL_STEP_DONE`)
    line: &'static str,
    /// e.g., `MODE_SYNCHRONOUS_MASTER`
    mode: &'static str,
}

/// An entry of the script's `sync` table.
#[derive(Debug, Serialize)]
struct SyncEventContext {
    name: String,
    expr: String,
}

/// A TSP-Link trigger line driven by a single event.
#[derive(Debug, Serialize)]
struct DriverContext {
    node: String,
    line: &'static str,
    stimulus: String,
}

/// An entry of the script's `sync` table that is the AND of several events.
#[derive(Debug, Serialize)]
struct BlenderContext {
    name: String,
    /// The node whose blenders are used.
    node: String,
    /// The numbers of the blenders of `node` used to combine the events (chained in order).
    pool: Vec<usize>,
    stimuli: Vec<String>,
    /// The TSP-Link trigger line driven by the result, if any.
    line: Option<&'static str>,
}

/// The values referenced by the Sweep template for a single bias, step or sweep channel.
#[derive(Debug, Serialize)]
struct ChannelContext {
    /// "bias", "step" or "sweep"
    role: &'static str,
    /// The 1-based index of the channel within its role.
    role_index: usize,
    #[serde(skip)]
    kind: Role,
    /// The name of the channel in the script (e.g., bias1, step1, sweep1)
    name: String,
    /// e.g., localnode, node[2]
    node: String,
    /// 0 for localnode, otherwise the TSP-Link node number.
    node_idx: usize,
    /// Whether this channel coordinates all of the other channels.
    is_leader: bool,
    /// "Bias", "Step" or "Sweep"
    role_title: &'static str,
    slot_idx: usize,
    channel_idx: usize,
    /// The channel table of the slot ("smu" or "psu")
    channel_type: &'static str,
    /// Whether this is the first channel to use its slot, which is responsible for checking the
    /// installed module and aborting the slot's trigger models.
    first_in_slot: bool,
    model: String,
    is_smu: bool,

    /// The number of notify events of the channel's slot.
    #[serde(skip)]
    available_events: usize,
    /// The numbers of this channel's notify events (`EVENT_NOTIFY<n>` of its slot), if available.
    /// The measure event is absent if the channel uses its source event for both.
    source_event_id: Option<usize>,
    measure_event_id: Option<usize>,

    /// The events that start the source and measure actions of the channel (not set for the
    /// leader).
    src_start: Option<String>,
    meas_start: Option<String>,
    /// Whether a non-bias channel on a remote node must report that it is ready during the bias
    /// phase, and the event that starts the bias phase on its node.
    notify_bias_done: bool,
    bias_start: Option<String>,

    sense: Option<String>,

    /// Only set for SMUs.
    source_func: Option<String>,
    /// The suffix of the source attributes and functions for the source function ("v" or "i").
    source_unit: Option<&'static str>,
    source_autorange: bool,
    source_range: Option<String>,
    limiti: Option<String>,
    limitv: Option<String>,

    /// Exactly one of these is present for a valid channel.
    level: Option<String>,
    list: Option<String>,
    sweep: Option<SweepValuesContext>,

    /// The suffix of `trigger.measure.*()` ("i", "v" or "iv")
    measure_func: &'static str,
    /// The suffix of the measure range attributes ("v" or "i"), absent for combined I/V.
    measure_unit: Option<&'static str>,
    measure_autorange: bool,
    measure_range: Option<String>,
}

/// A linear or log source sweep.
#[derive(Debug, Serialize)]
struct SweepValuesContext {
    /// "linear" or "log"
    kind: &'static str,
    start: String,
    stop: String,
    count: String,
}

/// The role a channel plays in the sweep.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Bias,
    Step,
    Sweep,
}

impl Role {
    const fn name(self) -> &'static str {
        match self {
            Self::Bias => "bias",
            Self::Step => "step",
            Self::Sweep => "sweep",
        }
    }

    const fn title(self) -> &'static str {
        match self {
            Self::Bias => "Bias",
            Self::Step => "Step",
            Self::Sweep => "Sweep",
        }
    }

    /// The TSP-Link trigger line that starts this role's source action on remote nodes and
    /// reports that it is done.
    const fn line(self) -> &'static str {
        match self {
            Self::Bias => LINE_BIAS_MEAS,
            Self::Step => LINE_STEP,
            Self::Sweep => LINE_SWEEP,
        }
    }
}

/// The script constants holding the TSP-Link trigger lines used for synchronization.
const LINE_BIAS_MEAS: &str = "ALL_BIAS_MEAS_DONE";
const LINE_STEP: &str = "ALL_STEP_DONE";
const LINE_SWEEP: &str = "ALL_SWEEP_DONE";
const LINES: [&str; 3] = [LINE_BIAS_MEAS, LINE_STEP, LINE_SWEEP];

const MODE_MASTER: &str = "MODE_SYNCHRONOUS_MASTER";
const MODE_ACCEPTOR: &str = "MODE_SYNCHRONOUS_ACCEPTOR";

/// The number of stimulus inputs of a trigger blender.
const BLENDER_INPUTS: usize = 4;
/// The number of trigger blenders of a node.
///
/// ASSUMPTION: The MP5103 documentation available to this project does not state the number of
/// trigger blenders, so this matches the 2600B series (`trigger.blender[1]` to `[6]`).
const MAX_BLENDERS: usize = 6;

/// The synchronization values of the template computed by
/// [`SweepModel::define_synchronization`].
#[derive(Default)]
struct Synchronization {
    tsplink_node_count: Option<usize>,
    nodes: Vec<NodeContext>,
    sync_events: Vec<SyncEventContext>,
    drivers: Vec<DriverContext>,
    blenders: Vec<BlenderContext>,
    has_bias: bool,
    wait_bias_done: bool,
    wait_step_done: bool,
    wait_sweep_done: bool,
    wait_meas_done: bool,
    /// The number of trigger blenders assigned on each node.
    used_blenders: HashMap<String, usize>,
}

impl Synchronization {
    fn add_event(&mut self, name: &str, expr: String) {
        self.sync_events.push(SyncEventContext {
            name: name.to_string(),
            expr,
        });
    }

    /// Combines `stimuli` into a single event: `sync.<name>` if `line` is `None`, otherwise the
    /// given TSP-Link trigger line of `node`. Trigger blenders of `node` are assigned if there is
    /// more than one stimulus.
    ///
    /// Returns `false` if there are no stimuli, in which case there is nothing to wait for.
    fn combine(
        &mut self,
        name: &str,
        node: &str,
        stimuli: Vec<String>,
        line: Option<&'static str>,
        errors: &mut Vec<String>,
    ) -> bool {
        match (stimuli.len(), line) {
            (0, _) => return false,
            (1, None) => self.add_event(name, stimuli.concat()),
            (1, Some(line)) => self.drivers.push(DriverContext {
                node: node.to_string(),
                line,
                stimulus: stimuli.concat(),
            }),
            (count, _) => {
                let used = self.used_blenders.entry(node.to_string()).or_default();
                let first = *used + 1;
                *used += SweepModel::blenders_needed(count);
                if *used > MAX_BLENDERS && first <= MAX_BLENDERS {
                    errors.push(format!(
                        "Unable to synchronize the channels: {node} does not have enough trigger blenders ({MAX_BLENDERS} available)."
                    ));
                }
                self.blenders.push(BlenderContext {
                    name: name.to_string(),
                    node: node.to_string(),
                    pool: (first..=*used).collect(),
                    stimuli,
                    line,
                });
            }
        }
        true
    }
}

/// How a step or sweep channel sources its values.
struct StartStopValues<'a> {
    channel: &'a StartStopChannel,
    is_list: bool,
    points: usize,
    /// The script variable holding the number of points.
    points_name: &'static str,
}

/// Assigns the trigger-model notify events of each slot, in order of use.
#[derive(Default)]
struct EventAllocator {
    used: HashMap<String, usize>,
}

impl EventAllocator {
    /// Returns the number of the next notify event of `slot`, or `None` if all `available`
    /// events are in use.
    fn next(&mut self, slot: &str, available: usize) -> Option<usize> {
        let used = self.used.entry(slot.to_string()).or_default();
        if *used < available {
            *used += 1;
            Some(*used)
        } else {
            None
        }
    }
}

impl FunctionModel for SweepModel {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn get_type(&self) -> &str {
        self.type_.as_str()
    }

    fn get_description(&self) -> &str {
        self.description.as_str()
    }

    fn get_template(&self) -> &FunctionTemplate {
        &self.template
    }

    fn to_script(
        &mut self,
        sweep_config: &SweepConfig,
        script_buffer: &mut ScriptBuffer,
    ) -> Result<()> {
        if sweep_config.step_channels.is_empty() && sweep_config.sweep_channels.is_empty() {
            script_buffer.postamble_append(&String::from(
                "-- no sweep ... requires at least 1 step channel or 1 sweep channel",
            ));
            Ok(())
        } else {
            let context = self.define_context(sweep_config);
            self.build(script_buffer, &context)
        }
    }
}

impl SweepModel {
    const DESCRIPTION: &'static str = "Configures a sweeping test.";
    // const NEGATIVE_NUMBER_NEAR_ZERO: f64 = -1.0e-30;

    /// The number of trigger-model notify events available in a slot containing an SMU.
    const SMU_EVENTS: usize = 8;
    /// The number of trigger-model notify events available in a slot containing a PSU.
    const PSU_EVENTS: usize = 16;

    pub fn new(template: FunctionTemplate) -> Self {
        Self {
            type_: template.type_().to_string(),
            description: Self::DESCRIPTION.to_string(),
            template,
        }
    }

    fn define_context(&self, sweep_config: &SweepConfig) -> SweepContext {
        let step_global = &sweep_config.step_global_parameters;
        let sweep_global = &sweep_config.sweep_global_parameters;

        let mut errors = Vec::new();

        // Channels are defined in the order biases, steps, sweeps so that notify events are
        // assigned in that order.
        let mut biases = Vec::new();
        for (index, bias_channel) in (1..).zip(&sweep_config.bias_channels) {
            let mut channel = self.define_channel(
                Role::Bias,
                index,
                &bias_channel.common_chan_attributes,
                &mut errors,
            );
            channel.level = Some(self.format(bias_channel.bias.value));
            biases.push(channel);
        }

        let mut steps = Vec::new();
        let mut step_count = None;
        for (index, step_channel) in (1..).zip(&sweep_config.step_channels) {
            let values = StartStopValues {
                channel: &step_channel.start_stop_channel,
                is_list: step_global.list_step,
                points: step_global.step_points.value as usize,
                points_name: "numberOfSteps",
            };
            let (channel, count) =
                self.define_start_stop_channel(Role::Step, index, &values, &mut errors);
            step_count.get_or_insert(count);
            steps.push(channel);
        }

        let mut sweeps = Vec::new();
        let mut sweep_count = None;
        for (index, sweep_channel) in (1..).zip(&sweep_config.sweep_channels) {
            let values = StartStopValues {
                channel: &sweep_channel.start_stop_channel,
                is_list: sweep_global.list_sweep,
                points: sweep_global.sweep_points.value as usize,
                points_name: "numberOfSweeps",
            };
            let (channel, count) =
                self.define_start_stop_channel(Role::Sweep, index, &values, &mut errors);
            sweep_count.get_or_insert(count);
            sweeps.push(channel);
        }

        let total_count = match (&step_count, &sweep_count) {
            (Some(step), Some(sweep)) => format!("{step} * {sweep}"),
            (Some(count), None) | (None, Some(count)) => count.clone(),
            (None, None) => String::from("0"),
        };

        let timing = &sweep_config.global_parameters.sweep_timing_config;
        let smu_timing = &timing.smu_timing;
        let (nplc, aperture) = if smu_timing.nplc_type.value == "NPLC" {
            (Some(self.format(smu_timing.nplc.value)), None)
        } else {
            (None, Some(self.format(smu_timing.aperture.value)))
        };
        let measure_delay = (smu_timing.measure_auto_delay.value == BaseMetadata::OFF_VALUE)
            .then(|| self.format(smu_timing.measure_delay.value));
        let source_delay = (smu_timing.source_auto_delay.value == BaseMetadata::OFF_VALUE)
            .then(|| self.format(smu_timing.source_delay.value));

        let mut channels: Vec<ChannelContext> =
            biases.into_iter().chain(steps).chain(sweeps).collect();

        let sync = Self::define_synchronization(&mut channels, &mut errors);

        let mut slots: Vec<(String, usize)> = Vec::new();
        let mut results_header = String::from("Reading Number");
        let mut results = Vec::new();
        for channel in &mut channels {
            let slot = (channel.node.clone(), channel.slot_idx);
            if !slots.contains(&slot) {
                slots.push(slot);
                channel.first_in_slot = true;
            }
            for &(heading, buffer) in Self::measure_buffers(channel.measure_func) {
                let column = format!("{}[{}]", channel.role, channel.role_index);
                results_header.push_str(&format!(",{column}.timestamps,{column}.{heading}"));
                results.push(ResultContext {
                    channel: channel.name.clone(),
                    buffer,
                });
            }
        }

        SweepContext {
            errors,

            step_points: step_count
                .is_some()
                .then(|| step_global.step_points.value.to_string()),
            sweep_points: sweep_count
                .is_some()
                .then(|| sweep_global.sweep_points.value.to_string()),
            step_to_sweep_delay: (step_count.is_some() && sweep_count.is_some())
                .then(|| self.format(step_global.step_to_sweep_delay.value)),
            nplc,
            aperture,
            source_delay,
            measure_delay,
            measure_count: self.format(timing.measure_count.value.into()),

            step_count,
            sweep_count,
            total_count,

            tsplink_node_count: sync.tsplink_node_count,
            nodes: sync.nodes,
            channels,

            sync_events: sync.sync_events,
            drivers: sync.drivers,
            blenders: sync.blenders,

            has_bias: sync.has_bias,
            wait_bias_done: sync.wait_bias_done,
            wait_step_done: sync.wait_step_done,
            wait_sweep_done: sync.wait_sweep_done,
            wait_meas_done: sync.wait_meas_done,

            results_header,
            results,
        }
    }

    /// Builds the template values common to bias, step and sweep channels.
    fn define_channel(
        &self,
        role: Role,
        index: usize,
        attributes: &CommonChanAttributes,
        errors: &mut Vec<String>,
    ) -> ChannelContext {
        let name = format!("{}{index}", role.name());
        let device = &attributes.device;
        let id = device.get_id();
        let (node_idx, slot_idx, channel_idx) = Self::extract_indices(&id).unwrap_or_else(|| {
            errors.push(format!(
                "Unable to determine the location of channel '{id}'"
            ));
            (0, 0, 0)
        });

        let node = if node_idx == 0 {
            String::from("localnode")
        } else {
            if node_idx > 63 {
                errors.push(format!(
                    "The given node index '{node_idx}' is not a valid node index"
                ));
            }
            format!("node[{node_idx}]")
        };

        let model = device.get_model();
        let is_smu = if model.contains("MPSU") {
            false
        } else {
            if !model.contains("MSMU") {
                errors.push(format!("Unable to determine device model of '{id}'"));
            }
            true
        };

        //sense mode exists only for SMU
        let sense = attributes
            .sense_mode
            .as_ref()
            .filter(|_| is_smu)
            .and_then(|sense_mode| attributes.get_name_for(&format!("sense={}", sense_mode.value)))
            .filter(|sense| !sense.is_empty() && *sense != BaseMetadata::UNDEFINED)
            .map(str::to_string);

        let format_limit =
            |limit: &Option<ParameterFloat>| limit.as_ref().map(|limit| self.format(limit.value));

        // PSUs only source voltage and have no source function, range or voltage limit settings.
        let source_function = Self::get_function_value(&attributes.source_function);
        let source_unit = if is_smu {
            Self::unit(&source_function)
        } else {
            Some("v")
        };
        let is_voltage_source = source_function == "FUNC_DC_VOLTAGE";
        let is_current_source = source_function == "FUNC_DC_CURRENT";
        let (source_autorange, source_range) = if is_smu && source_unit.is_some() {
            Self::get_range_value(&attributes.source_range)
        } else {
            (false, None)
        };

        let measure_function = Self::get_function_value(&attributes.meas_function);
        let measure_unit = Self::unit(&measure_function);
        let (measure_autorange, measure_range) = if is_smu && measure_unit.is_some() {
            Self::get_range_value(&attributes.meas_range)
        } else {
            (false, None)
        };

        ChannelContext {
            available_events: if is_smu {
                Self::SMU_EVENTS
            } else {
                Self::PSU_EVENTS
            },
            // Assigned by `define_synchronization`.
            source_event_id: None,
            measure_event_id: None,
            src_start: None,
            meas_start: None,
            notify_bias_done: false,
            bias_start: None,
            is_leader: false,

            role: role.name(),
            kind: role,
            role_index: index,
            role_title: role.title(),
            name,
            node,
            node_idx,
            slot_idx,
            channel_idx,
            channel_type: if is_smu { "smu" } else { "psu" },
            first_in_slot: false,
            model,
            is_smu,

            sense,

            source_func: source_unit.filter(|_| is_smu).map(|_| source_function),
            source_unit,
            source_autorange,
            source_range,
            limiti: if is_voltage_source {
                format_limit(&attributes.source_limiti)
            } else {
                None
            },
            limitv: if is_current_source && is_smu {
                format_limit(&attributes.source_limitv)
            } else {
                None
            },

            level: None,
            list: None,
            sweep: None,

            measure_func: match measure_function.as_str() {
                "FUNC_DC_VOLTAGE" => "v",
                "FUNC_DC_CURRENT" => "i",
                _ => "iv",
            },
            measure_unit,
            measure_autorange,
            measure_range,
        }
    }

    /// Builds the template values for a step or sweep channel.
    ///
    /// Returns the channel and the number of points it sources.
    fn define_start_stop_channel(
        &self,
        role: Role,
        index: usize,
        values: &StartStopValues,
        errors: &mut Vec<String>,
    ) -> (ChannelContext, String) {
        let channel = values.channel;
        let mut context = self.define_channel(role, index, &channel.common_chan_attributes, errors);

        let count = if values.is_list {
            let list: Vec<String> = channel
                .list
                .iter()
                .take(values.points)
                .map(|item| item.value.to_string())
                .collect();
            context.list = Some(format!("{{ {} }}", list.join(", ")));
            list.len().to_string()
        } else {
            let kind = match channel.style.value.as_str() {
                BaseMetadata::STYLE_LIN => Some("linear"),
                BaseMetadata::STYLE_LOG => Some("log"),
                style => {
                    errors.push(format!(
                        "Unknown source style '{style}' for {}",
                        context.name
                    ));
                    None
                }
            };
            context.sweep = kind.map(|kind| SweepValuesContext {
                kind,
                start: self.format(channel.start.value),
                stop: self.format(channel.stop.value),
                count: values.points_name.to_string(),
            });
            values.points_name.to_string()
        };

        (context, count)
    }

    /// Resolves how the channels are synchronized: the leader, the notify events of each
    /// channel, the events that start each channel's actions, the TSP-Link trigger lines and the
    /// trigger blenders.
    ///
    /// `channels` must be in the order biases, steps, sweeps. The first channel is the leader,
    /// which tells each phase (bias, step, sweep, measure) when to start and waits for the other
    /// channels of the phase to be done:
    /// * Channels on the leader's node wait directly on the leader's events and the leader waits
    ///   on theirs.
    /// * The leader's node drives the TSP-Link trigger lines (as the synchronous master) to start
    ///   the phases on the other nodes. Each other node (as a synchronous acceptor) holds a line
    ///   until all of its channels have notified that they are done with the phase:
    ///   `ALL_BIAS_MEAS_DONE` for the bias and measure phases, `ALL_STEP_DONE` and
    ///   `ALL_SWEEP_DONE` for the step and sweep phases.
    fn define_synchronization(
        channels: &mut [ChannelContext],
        errors: &mut Vec<String>,
    ) -> Synchronization {
        let mut sync = Synchronization::default();
        let has_role = |role| channels.iter().any(|c| c.kind == role);
        let has_step = has_role(Role::Step);
        let has_sweep = has_role(Role::Sweep);
        sync.has_bias = has_role(Role::Bias);

        let Some(leader) = channels.first_mut() else {
            return sync;
        };
        leader.is_leader = true;
        let leader_name = leader.name.clone();
        let leader_node = leader.node.clone();

        // Assign the notify events of each channel. The leader uses its source event to start the
        // bias and measure phases, its measure event to start the step phase and a third event to
        // start the sweep phase. Bias channels on other nodes report both their bias and measure
        // completion on the same TSP-Link line, so they need only one event.
        let mut events = EventAllocator::default();
        let mut sweep_start_id = None;
        for (index, channel) in channels.iter_mut().enumerate() {
            let slot = format!("{}.slot[{}]", channel.node, channel.slot_idx);
            let (name, available) = (channel.name.clone(), channel.available_events);
            let mut next = || {
                events.next(&slot, available).or_else(|| {
                    errors.push(format!(
                        "Unable to assign event IDs to {name}: all event IDs for {slot} have been consumed."
                    ));
                    None
                })
            };
            let is_remote = channel.node != leader_node;
            let needs_measure_event = if index == 0 {
                has_step
            } else {
                !(is_remote && channel.kind == Role::Bias)
            };
            channel.source_event_id = next();
            if needs_measure_event {
                channel.measure_event_id = next();
            }
            if index == 0 && has_sweep {
                sweep_start_id = next();
            }
        }

        // The events the leader uses to start each phase.
        let leader_src_event = format!("{leader_name}.src_event");
        if sync.has_bias {
            sync.add_event("bias_start", leader_src_event.clone());
        }
        if has_step {
            sync.add_event("step_start", format!("{leader_name}.meas_event"));
        }
        if has_sweep {
            sync.add_event(
                "sweep_start",
                sweep_start_id.map_or_else(
                    || String::from("nil"),
                    |id| format!("{leader_name}.tm.EVENT_NOTIFY{id}"),
                ),
            );
        }
        sync.add_event("meas_start", leader_src_event);
        let start_events = ["sync.meas_start", "sync.step_start", "sync.sweep_start"];

        // The events that the other channels on the leader's node notify when they are done with
        // each phase, indexed by line (bias, step, sweep), and when they are done measuring.
        let mut local_done: [Vec<String>; 3] = Default::default();
        let mut local_meas_done = Vec::new();
        // The events that the channels on each other node notify on each line, in order of the
        // node's first use.
        let mut remote: Vec<(String, [Vec<String>; 3])> = Vec::new();
        for channel in channels.iter_mut().skip(1) {
            let src_event = format!("{}.src_event", channel.name);
            let meas_event = format!("{}.meas_event", channel.name);
            let line_index = LINES
                .iter()
                .position(|line| *line == channel.kind.line())
                .unwrap_or_default();
            if channel.node == leader_node {
                channel.src_start = Some(format!("sync.{}_start", channel.role));
                channel.meas_start = Some(String::from("sync.meas_start"));
                local_done[line_index].push(src_event);
                local_meas_done.push(meas_event);
            } else {
                let node = channel.node.clone();
                let line_event = |line: &str| format!("{node}.tsplink.trigger[{line}].EVENT_ID");
                channel.src_start = Some(line_event(channel.kind.line()));
                channel.meas_start = Some(line_event(LINE_BIAS_MEAS));
                // The bias and measure phases share a line, so every channel on the node must
                // report that it is done with the bias phase.
                channel.notify_bias_done = sync.has_bias && channel.kind != Role::Bias;
                if channel.notify_bias_done {
                    channel.bias_start = Some(line_event(LINE_BIAS_MEAS));
                }

                let index = remote
                    .iter()
                    .position(|(n, _)| *n == node)
                    .unwrap_or_else(|| {
                        remote.push((node, Default::default()));
                        remote.len() - 1
                    });
                let lines = &mut remote[index].1;
                lines[0].push(meas_event);
                if channel.kind != Role::Bias {
                    lines[line_index].push(src_event);
                }
            }
        }

        // The leader's node drives the lines that the other nodes use.
        let line_used: Vec<bool> = (0..LINES.len())
            .map(|i| remote.iter().any(|(_, lines)| !lines[i].is_empty()))
            .collect();
        let mut leader_lines = Vec::new();
        for (i, line) in LINES.into_iter().enumerate().filter(|(i, _)| line_used[*i]) {
            leader_lines.push(LineModeContext {
                line,
                mode: MODE_MASTER,
            });
            sync.drivers.push(DriverContext {
                node: leader_node.clone(),
                line,
                stimulus: start_events[i].to_string(),
            });
        }
        sync.nodes.push(NodeContext {
            name: leader_node.clone(),
            lines: leader_lines,
        });

        // The leader waits for the other channels of its node and for the lines of the other nodes.
        let leader_line_event = |i: usize| {
            line_used[i].then(|| format!("{leader_node}.tsplink.trigger[{}].EVENT_ID", LINES[i]))
        };
        let [bias_done, step_done, sweep_done] = local_done;
        let mut wait = |sync: &mut Synchronization, name: &str, i: usize, local: Vec<String>| {
            let stimuli = leader_line_event(i).into_iter().chain(local).collect();
            sync.combine(name, &leader_node, stimuli, None, errors)
        };
        sync.wait_bias_done = sync.has_bias && wait(&mut sync, "bias_done", 0, bias_done);
        sync.wait_step_done = wait(&mut sync, "step_done", 1, step_done);
        sync.wait_sweep_done = wait(&mut sync, "sweep_done", 2, sweep_done);
        sync.wait_meas_done = wait(&mut sync, "meas_done", 0, local_meas_done);

        // The other nodes report on the lines when all of their channels are done.
        for (node, lines) in remote {
            let mut modes = Vec::new();
            for (line, stimuli) in LINES.into_iter().zip(lines) {
                if stimuli.is_empty() {
                    continue;
                }
                modes.push(LineModeContext {
                    line,
                    mode: MODE_ACCEPTOR,
                });
                let name = format!("{}_{}", node.replace(['[', ']'], ""), line.to_lowercase());
                sync.combine(&name, &node, stimuli, Some(line), errors);
            }
            sync.nodes.push(NodeContext {
                name: node,
                lines: modes,
            });
        }

        if sync.nodes.iter().any(|node| node.name != "localnode") {
            let has_localnode = sync.nodes.iter().any(|node| node.name == "localnode");
            sync.tsplink_node_count = Some(sync.nodes.len() + usize::from(!has_localnode));
        }

        sync
    }

    /// The number of trigger blenders needed to combine `events` events. Each blender combines
    /// up to 4 events, and each additional blender uses one of its inputs for the previous one.
    const fn blenders_needed(events: usize) -> usize {
        if events <= BLENDER_INPUTS {
            1
        } else {
            1 + (events - BLENDER_INPUTS).div_ceil(BLENDER_INPUTS - 1)
        }
    }

    /// The results-table headings and buffer names for the given measure function.
    fn measure_buffers(measure_func: &str) -> &'static [(&'static str, &'static str)] {
        match measure_func {
            "iv" => &[("CURRENT", "defbuffer1"), ("VOLTAGE", "defbuffer2")],
            "v" => &[("VOLTAGE", "defbuffer1")],
            _ => &[("CURRENT", "defbuffer1")],
        }
    }

    /// The suffix of the source/measure attributes for the given function, if it has one.
    fn unit(function: &str) -> Option<&'static str> {
        match function {
            "FUNC_DC_VOLTAGE" => Some("v"),
            "FUNC_DC_CURRENT" => Some("i"),
            _ => None,
        }
    }

    /// Returns whether the range is auto and, if not, the range value used in the script.
    fn get_range_value(channel_range: &ChannelRange) -> (bool, Option<String>) {
        if channel_range.is_range_auto() {
            (true, None)
        } else {
            (false, Some(Self::format_range(channel_range.clone())))
        }
    }

    //Returns the value used in the script
    fn get_function_value(source_function: &ParameterString) -> String {
        if source_function.value.to_lowercase() == BaseMetadata::FUNCTION_VOLTAGE.to_lowercase() {
            "FUNC_DC_VOLTAGE".to_string()
        } else if source_function.value.to_lowercase()
            == BaseMetadata::FUNCTION_CURRENT.to_lowercase()
        {
            "FUNC_DC_CURRENT".to_string()
        } else {
            "FUNC_DC_IV_COMBINED".to_string()
        }
    }

    /// Formats the value of a `ChannelRange` object into a string.
    ///
    /// # Arguments
    /// * `range` - A `ChannelRange` object containing the range value.
    ///
    /// # Returns
    /// A formatted string representing the range value. If the range is set to auto or follow limit,
    /// the original value is returned. Otherwise, the scaled value is formatted with 3 decimal places.
    fn format_range(range: ChannelRange) -> String {
        let result = if range.is_range_auto() || range.is_range_follow_limiti() {
            range.value
        } else {
            let range_value = range.get_scaled_value();
            range_value.map_or_else(
                || "NaN".to_string(),
                |value| {
                    if value.abs() < 1e-3 || value.abs() >= 1e3 {
                        format!("{value:.3e}")
                    } else {
                        format!("{value:.3}")
                    }
                },
            )
        };

        result
    }

    /// Extracts numeric indices from a formatted string containing bracketed numbers.
    ///
    /// # Arguments
    /// * `input` - A string slice containing the input string, such as `"node[37].slot[1].smu[1]"`
    ///   or `"localnode.slot[1].smu[1]"`.
    ///
    /// # Returns
    /// An `Option` containing a tuple `(node_idx, slot_idx, channel_idx)`:
    /// - `node_idx`: The number inside the `node[...]` part, or `0` if the input starts with `"localnode"`.
    /// - `slot_idx`: The number inside the `slot[...]` part.
    /// - `channel_idx`: The number inside the last part (e.g., `smu[...]` or `psu[...]`).
    ///
    /// Returns `None` if the input string does not contain exactly three bracketed numbers.
    ///
    /// # Behavior
    /// - If the input starts with `"localnode"`, `node_idx` is set to `0`.
    /// - Iterates through the input string and extracts numeric values enclosed in square brackets (`[...]`).
    /// - Parses the extracted numbers into `usize` values.
    /// - Ensures that exactly three numbers are found; otherwise, returns `None`.
    fn extract_indices(input: &str) -> Option<(usize, usize, usize)> {
        let mut numbers = Vec::new();

        // Check if the input starts with "localnode"
        if input.starts_with("localnode") {
            numbers.push(0); // Add 0 as the node index
        }

        // Iterate through the string and extract numbers inside brackets
        let mut current_number = String::new();
        for c in input.chars() {
            if c.is_ascii_digit() {
                current_number.push(c);
            } else if c == ']' {
                if let Ok(num) = current_number.parse::<usize>() {
                    numbers.push(num);
                }
                current_number.clear();
            }
        }

        // Ensure we have exactly 3 numbers (node_idx, slot_idx, channel_idx)
        if numbers.len() == 3 {
            Some((numbers[0], numbers[1], numbers[2]))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ChannelContext, EventAllocator, Role, SweepModel, Synchronization};

    /// A channel with only the values used by `define_synchronization` set.
    fn channel(role: Role, role_index: usize, node: &str, slot_idx: usize) -> ChannelContext {
        ChannelContext {
            role: role.name(),
            kind: role,
            role_index,
            name: format!("{}{role_index}", role.name()),
            node: node.to_string(),
            node_idx: 0,
            is_leader: false,
            role_title: role.title(),
            slot_idx,
            channel_idx: 1,
            channel_type: "smu",
            first_in_slot: false,
            model: String::from("MSMU60-2"),
            is_smu: true,
            available_events: SweepModel::SMU_EVENTS,
            source_event_id: None,
            measure_event_id: None,
            src_start: None,
            meas_start: None,
            notify_bias_done: false,
            bias_start: None,
            sense: None,
            source_func: None,
            source_unit: None,
            source_autorange: false,
            source_range: None,
            limiti: None,
            limitv: None,
            level: None,
            list: None,
            sweep: None,
            measure_func: "v",
            measure_unit: None,
            measure_autorange: false,
            measure_range: None,
        }
    }

    #[test]
    fn blenders_needed_for_chained_events() {
        assert_eq!(SweepModel::blenders_needed(1), 1);
        assert_eq!(SweepModel::blenders_needed(4), 1);
        assert_eq!(SweepModel::blenders_needed(5), 2);
        assert_eq!(SweepModel::blenders_needed(7), 2);
        assert_eq!(SweepModel::blenders_needed(8), 3);
    }

    #[test]
    fn combine_uses_drivers_events_and_blenders() {
        let mut sync = Synchronization::default();
        let mut errors = Vec::new();
        let events = |n: usize| (1..=n).map(|i| format!("e{i}")).collect::<Vec<_>>();

        assert!(!sync.combine("none", "localnode", Vec::new(), None, &mut errors));
        assert!(sync.combine("one", "localnode", events(1), None, &mut errors));
        assert!(sync.combine(
            "line",
            "node[2]",
            events(1),
            Some("ALL_STEP_DONE"),
            &mut errors
        ));
        assert!(sync.combine("many", "localnode", events(5), None, &mut errors));
        assert!(sync.combine("more", "localnode", events(2), None, &mut errors));

        assert_eq!(sync.sync_events.len(), 1);
        assert_eq!(sync.sync_events[0].expr, "e1");
        assert_eq!(sync.drivers.len(), 1);
        assert_eq!(sync.drivers[0].node, "node[2]");
        let pools: Vec<&[usize]> = sync.blenders.iter().map(|b| b.pool.as_slice()).collect();
        assert_eq!(pools, [&[1, 2][..], &[3][..]]);
        assert!(errors.is_empty());

        assert!(sync.combine("too_many", "localnode", events(12), None, &mut errors));
        assert_eq!(errors.len(), 1);
    }

    /// The layout of the multi-node example this template is based on.
    #[test]
    fn synchronization_of_multiple_nodes() {
        let mut channels = vec![
            channel(Role::Bias, 1, "localnode", 1),
            channel(Role::Bias, 2, "node[2]", 1),
            channel(Role::Bias, 3, "node[2]", 1),
            channel(Role::Step, 1, "localnode", 1),
            channel(Role::Sweep, 1, "localnode", 2),
            channel(Role::Sweep, 2, "localnode", 2),
            channel(Role::Sweep, 3, "node[2]", 2),
        ];
        let mut errors = Vec::new();
        let sync = SweepModel::define_synchronization(&mut channels, &mut errors);
        assert!(errors.is_empty(), "{errors:?}");

        let ids: Vec<(Option<usize>, Option<usize>)> = channels
            .iter()
            .map(|c| (c.source_event_id, c.measure_event_id))
            .collect();
        assert_eq!(
            ids,
            [
                (Some(1), Some(2)), // leader; 3 starts the sweep phase
                (Some(1), None),
                (Some(2), None),
                (Some(4), Some(5)),
                (Some(1), Some(2)),
                (Some(3), Some(4)),
                (Some(1), Some(2)),
            ]
        );
        assert!(channels[0].is_leader);
        assert!(channels[1..].iter().all(|c| !c.is_leader));

        let events: Vec<(&str, &str)> = sync
            .sync_events
            .iter()
            .map(|e| (e.name.as_str(), e.expr.as_str()))
            .collect();
        assert_eq!(
            events,
            [
                ("bias_start", "bias1.src_event"),
                ("step_start", "bias1.meas_event"),
                ("sweep_start", "bias1.tm.EVENT_NOTIFY3"),
                ("meas_start", "bias1.src_event"),
                (
                    "bias_done",
                    "localnode.tsplink.trigger[ALL_BIAS_MEAS_DONE].EVENT_ID"
                ),
                ("step_done", "step1.src_event"),
            ]
        );

        assert_eq!(channels[3].src_start.as_deref(), Some("sync.step_start"));
        assert_eq!(channels[4].meas_start.as_deref(), Some("sync.meas_start"));
        let line1 = "node[2].tsplink.trigger[ALL_BIAS_MEAS_DONE].EVENT_ID";
        assert_eq!(channels[1].src_start.as_deref(), Some(line1));
        assert!(!channels[1].notify_bias_done);
        assert_eq!(
            channels[6].src_start.as_deref(),
            Some("node[2].tsplink.trigger[ALL_SWEEP_DONE].EVENT_ID")
        );
        assert!(channels[6].notify_bias_done);
        assert_eq!(channels[6].bias_start.as_deref(), Some(line1));

        let blenders: Vec<(&str, &str, &[usize], Vec<&str>, Option<&str>)> = sync
            .blenders
            .iter()
            .map(|b| {
                (
                    b.name.as_str(),
                    b.node.as_str(),
                    b.pool.as_slice(),
                    b.stimuli.iter().map(String::as_str).collect(),
                    b.line,
                )
            })
            .collect();
        assert_eq!(
            blenders,
            [
                (
                    "sweep_done",
                    "localnode",
                    &[1][..],
                    vec![
                        "localnode.tsplink.trigger[ALL_SWEEP_DONE].EVENT_ID",
                        "sweep1.src_event",
                        "sweep2.src_event",
                    ],
                    None,
                ),
                (
                    "meas_done",
                    "localnode",
                    &[2][..],
                    vec![
                        "localnode.tsplink.trigger[ALL_BIAS_MEAS_DONE].EVENT_ID",
                        "step1.meas_event",
                        "sweep1.meas_event",
                        "sweep2.meas_event",
                    ],
                    None,
                ),
                (
                    "node2_all_bias_meas_done",
                    "node[2]",
                    &[1][..],
                    vec!["bias2.meas_event", "bias3.meas_event", "sweep3.meas_event"],
                    Some("ALL_BIAS_MEAS_DONE"),
                ),
            ]
        );
        assert!(sync.wait_bias_done && sync.wait_step_done);
        assert!(sync.wait_sweep_done && sync.wait_meas_done);

        let drivers: Vec<(&str, &str, &str)> = sync
            .drivers
            .iter()
            .map(|d| (d.node.as_str(), d.line, d.stimulus.as_str()))
            .collect();
        assert_eq!(
            drivers,
            [
                ("localnode", "ALL_BIAS_MEAS_DONE", "sync.meas_start"),
                ("localnode", "ALL_SWEEP_DONE", "sync.sweep_start"),
                ("node[2]", "ALL_SWEEP_DONE", "sweep3.src_event"),
            ]
        );

        let nodes: Vec<(&str, Vec<(&str, &str)>)> = sync
            .nodes
            .iter()
            .map(|n| {
                (
                    n.name.as_str(),
                    n.lines.iter().map(|l| (l.line, l.mode)).collect(),
                )
            })
            .collect();
        assert_eq!(
            nodes,
            [
                (
                    "localnode",
                    vec![
                        ("ALL_BIAS_MEAS_DONE", "MODE_SYNCHRONOUS_MASTER"),
                        ("ALL_SWEEP_DONE", "MODE_SYNCHRONOUS_MASTER"),
                    ]
                ),
                (
                    "node[2]",
                    vec![
                        ("ALL_BIAS_MEAS_DONE", "MODE_SYNCHRONOUS_ACCEPTOR"),
                        ("ALL_SWEEP_DONE", "MODE_SYNCHRONOUS_ACCEPTOR"),
                    ]
                ),
            ]
        );
        assert_eq!(sync.tsplink_node_count, Some(2));
    }

    #[test]
    fn single_node_needs_no_tsplink() {
        let mut channels = vec![
            channel(Role::Step, 1, "localnode", 1),
            channel(Role::Sweep, 1, "localnode", 1),
        ];
        let mut errors = Vec::new();
        let sync = SweepModel::define_synchronization(&mut channels, &mut errors);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(sync.tsplink_node_count, None);
        assert!(sync.drivers.is_empty() && sync.blenders.is_empty());
        assert!(sync.nodes[0].lines.is_empty());
        assert!(!sync.has_bias && !sync.wait_bias_done && !sync.wait_step_done);
        assert!(sync.wait_sweep_done && sync.wait_meas_done);
        assert_eq!(channels[1].src_start.as_deref(), Some("sync.sweep_start"));
    }

    #[test]
    fn events_are_allocated_per_slot() {
        let mut events = EventAllocator::default();
        let slot1 = "localnode.slot[1]";
        let slot2 = "localnode.slot[2]";
        assert_eq!(events.next(slot1, 2), Some(1));
        assert_eq!(events.next(slot2, 2), Some(1));
        assert_eq!(events.next(slot1, 2), Some(2));
        assert_eq!(events.next(slot1, 2), None);
    }

    #[test]
    fn extract_indices_from_remote_node() {
        assert_eq!(
            SweepModel::extract_indices("node[37].slot[1].smu[1]"),
            Some((37, 1, 1))
        );
    }

    #[test]
    fn extract_indices_from_localnode() {
        assert_eq!(
            SweepModel::extract_indices("localnode.slot[2].psu[2]"),
            Some((0, 2, 2))
        );
    }

    #[test]
    fn extract_indices_requires_three_indices() {
        assert_eq!(SweepModel::extract_indices("localnode.slot[1]"), None);
        assert_eq!(
            SweepModel::extract_indices("node[1].slot[2].smu[1].x[4]"),
            None
        );
    }
}
