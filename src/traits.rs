//! The host-side and guest-side interfaces every OS driver implements.
//!
//! All methods take `&self` and have no generic parameters, so each trait is
//! object safe: a caller can hold `Box<dyn HostDevices>` for whichever driver
//! the host needs.

use crate::event::Event;
use std::ops::ControlFlow;

use crate::types::{
    BalloonStats, BlockDevice, DeviceAddress, DeviceFacts, DeviceFilter, ExecChunk, ExecOutcome,
    ExecResult, GpuLadder, GuestExec, GuestHealth, InstanceId, InstanceSpec, InstanceState,
    KernelOwner, MemoryFacts, SectorSize, ShutdownMode, StopMode,
};

/// The error type every driver method returns.
pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// The result type every driver method returns.
pub type Result<T> = std::result::Result<T, Error>;

/// Events pushed by a driver as they happen.
pub type EventStream = Box<dyn Iterator<Item = Event> + Send>;

/// Lifecycle of VMs, containers and jails on this host.
pub trait HostInstances {
    /// Every instance this driver owns, with its observed state.
    fn list(&self) -> Result<Vec<(InstanceId, InstanceState)>>;

    /// Define an instance from a spec; idempotent, never starts it.
    fn define(&self, spec: &InstanceSpec) -> Result<()>;

    /// Start a defined instance and return once it is starting, not ready.
    fn start(&self, id: &InstanceId) -> Result<()>;

    /// Ask the guest to stop cleanly; never a destroy.
    fn stop(&self, id: &InstanceId, mode: StopMode) -> Result<()>;

    /// Force an instance off only when a clean stop failed and a human or
    /// policy said so.
    fn destroy(&self, id: &InstanceId) -> Result<()>;

    /// Observe the current state.
    fn state(&self, id: &InstanceId) -> Result<InstanceState>;

    /// Lifecycle events as they happen; drivers push, callers never poll.
    fn events(&self) -> Result<EventStream>;
}

/// Devices this host can hand out exclusively.
pub trait HostDevices {
    /// The devices matching a filter, with IOMMU group and current driver.
    fn enumerate(&self, filter: DeviceFilter) -> Result<Vec<DeviceFacts>>;

    /// Bind a device (or its whole IOMMU group) to the passthrough driver.
    fn bind_passthrough(&self, dev: &DeviceAddress) -> Result<()>;

    /// Return a device to its normal host driver, in the platform's safe order.
    fn unbind_passthrough(&self, dev: &DeviceAddress) -> Result<()>;

    /// Reset a device after a guest released it; a failure is reported, never
    /// retried blindly.
    fn reset(&self, dev: &DeviceAddress) -> Result<()>;
}

/// The host-side GPU platform: the tenants that share the card while the host
/// owns it, and the Sunshine service that follows the card.
///
/// This is not device passthrough (that is [`HostDevices`]): a tenant is a pod
/// or the desktop session, named as the platform names it.
pub trait HostGpu {
    /// How many replicas the tenant runs right now (1 for the desktop session).
    ///
    /// A restore needs this number, and only the platform knows it: read it
    /// BEFORE [`Self::stop_tenant`] and record it durably, or a crash after the
    /// stop restores one replica instead of the original count.
    fn tenant_replicas(&self, tenant: &str, ladder: GpuLadder) -> Result<u32>;

    /// Take one host tenant off the card.
    ///
    /// A pod is scaled to zero; the desktop session keeps running and only
    /// releases the card, as the GPU platform requires.
    fn stop_tenant(&self, tenant: &str, ladder: GpuLadder) -> Result<()>;

    /// Return one host tenant to the card, at its ladder rung and with the
    /// replica count [`Self::tenant_replicas`] reported before the stop.
    fn start_tenant(&self, tenant: &str, ladder: GpuLadder, replicas: u32) -> Result<()>;

    /// Move Sunshine to the kernel that now holds the card.
    fn sunshine_follows(&self, kernel: &KernelOwner) -> Result<()>;

    /// Restart the platform's GPU device plugin on this host.
    ///
    /// A plugin whose registration with the node agent is lost (the card's
    /// resources read zero while it runs, for example after the card came back
    /// from a guest) never registers again by itself; a fresh process does.
    /// A driver without a device plugin answers an error.
    fn restart_device_plugin(&self) -> Result<()> {
        Err("this host has no GPU device plugin to restart".into())
    }
}

/// Memory control and reporting for one host.
pub trait HostMemory {
    /// The facts an admission decision may use.
    fn facts(&self) -> Result<MemoryFacts>;

    /// Move an instance's balloon target; only for a class whose spec allows
    /// ballooning.
    fn set_balloon(&self, id: &InstanceId, target_mib: u64) -> Result<()>;

    /// Current balloon and free-page figures for an instance.
    fn balloon_stats(&self, id: &InstanceId) -> Result<BalloonStats>;
}

/// Return an instance's disk to its clean state.
///
/// Which dataset, base image or save image belongs to an instance is the
/// storage driver's own deployment data; the contract carries only the
/// instance. The reset removes nothing but the instance's own disk state and
/// never touches a base image.
pub trait DiskReset {
    /// Reset the instance's disk to its clean snapshot.
    fn reset_to_clean(&self, instance: &InstanceId) -> Result<()>;
}

/// Disks attached to instances.
pub trait HostStorage {
    /// Attach an existing 4Kn block device; refuse anything else.
    fn attach(&self, id: &InstanceId, disk: &BlockDevice) -> Result<()>;

    /// Detach a disk the guest no longer holds.
    fn detach(&self, id: &InstanceId, disk: &BlockDevice) -> Result<()>;
}

/// The guest agent every OS driver must provide; the transport is the driver's
/// choice.
pub trait GuestAgent {
    /// Answer with the guest's health, clock and boot facts.
    fn health(&self) -> Result<GuestHealth>;

    /// Shut the guest down cleanly; the only stop path for a desktop.
    fn shutdown(&self, mode: ShutdownMode) -> Result<()>;

    /// Run a command as the job account; implemented for the CI class only.
    fn exec(&self, req: &GuestExec) -> Result<ExecResult>;

    /// Run a command and hand its output to `sink` as the guest produces it.
    ///
    /// The driver pushes each chunk; it never polls the caller. When `sink`
    /// returns [`ControlFlow::Break`] the driver ends the command and answers
    /// [`ExecOutcome::Cancelled`]; this is how a cancel line reaches a job
    /// inside a VM while it is still running. Implemented for the CI class
    /// only, like [`Self::exec`].
    fn exec_stream(
        &self,
        req: &GuestExec,
        sink: &mut dyn FnMut(ExecChunk) -> ControlFlow<()>,
    ) -> Result<ExecOutcome>;

    /// Enable or disable free-page reporting where the OS supports it.
    fn free_page_reporting(&self, enable: bool) -> Result<()>;
}

/// Facts only the guest can report, used for 4Kn and class conformance checks.
pub trait GuestBlock {
    /// The sector sizes the guest actually sees for a disk.
    fn sector_sizes(&self, disk: &BlockDevice) -> Result<SectorSize>;
}
