//! Data model mirroring the JSON shapes produced and consumed by
//! `script-gen-manager`. These types are kept separate from the backend crate
//! because that crate does not compile to `wasm32`.

pub mod channel;
pub mod device;
pub mod ipc;
pub mod parameters;
pub mod status;
pub mod sweep;

pub use channel::{
    BiasChannel, CommonChanAttributes, DeviceIdentity, DeviceIdentityChange, StepChannel,
    SweepChannel,
};
pub use device::Device;
pub use ipc::IpcData;
pub use parameters::ParameterFloat;
pub use status::{StatusMsg, StatusType};
pub use sweep::{
    resolve_channel_device, ServerData, StepGlobalParameters, SweepConfig, SweepModel,
    SweepTimingConfig,
};
