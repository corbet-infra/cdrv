//! The contract for the VM/GPU system: shared data types, the host-side and
//! guest-side interfaces, and the one event envelope.
//!
//! `cdrv` is deliberately small and stable. It holds no implementation, no
//! host policy and no host data. Every OS driver (`clnx`, `cbsd`, `cdwn`,
//! `cwnt`) implements [`HostInstances`], [`HostDevices`], [`HostGpu`],
//! [`HostMemory`], [`HostStorage`], [`GuestAgent`] and [`GuestBlock`]; the
//! conductor (`cdct`) and the workload runtime (`cwld`) speak only these
//! types.
//!
//! ```
//! use cdrv::{InstanceId, MemoryClaim, SectorSize};
//!
//! let claim = MemoryClaim::fixed(24 * 1024);
//! assert_eq!(claim.min_mib, claim.max_mib);
//! assert!(SectorSize::FOUR_KN.is_four_kn());
//! assert_eq!(InstanceId::from("example-vm").as_str(), "example-vm");
//! ```
#![forbid(unsafe_code)]

pub mod event;
pub mod traits;
pub mod types;

pub use event::{Event, EventId, EventLog, Severity, Source, Subject, TraceId};
pub use traits::{
    DiskReset, Error, EventStream, GuestAgent, GuestBlock, HostDevices, HostGpu, HostInstances,
    HostMemory, HostStorage, Result,
};
pub use types::{
    BalloonStats, BlockDevice, CpuClaim, DeviceAddress, DeviceClass, DeviceFacts, DeviceFilter,
    ExecChunk, ExecOutcome, ExecResult, ExecStream, GpuLadder, GuestExec, GuestHealth, GuestOs,
    HolderId, InstanceClass, InstanceId, InstanceKind, InstanceSpec, InstanceState, KernelOwner,
    LeaseId, MemoryClaim, MemoryFacts, Nic, RebootAction, SectorSize, ShutdownMode, Smbios,
    StopMode, Timestamp,
};
