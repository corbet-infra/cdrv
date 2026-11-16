//! Shared data types.
//!
//! These are the values that cross every component boundary: `cdct` decides with
//! them, `cwld` executes with them, the OS drivers report them and the event
//! envelope carries them. They are data only; no behaviour beyond conversions
//! and small accessors lives here.

use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Stable identifier of one instance; the same value in `cdct`, `cwld` and
/// every event.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct InstanceId(
    /// The opaque identifier text.
    pub String,
);

impl InstanceId {
    /// Borrow the identifier as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for InstanceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for InstanceId {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<String> for InstanceId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

/// Stable identifier of one admission holder (`cdct`'s holder table row).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct HolderId(
    /// The opaque identifier text.
    pub String,
);

impl HolderId {
    /// Borrow the identifier as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for HolderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for HolderId {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<String> for HolderId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

/// Stable identifier of one lease (a grant that a holder owns).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LeaseId(
    /// The opaque identifier text.
    pub String,
);

impl LeaseId {
    /// Borrow the identifier as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for LeaseId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for LeaseId {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<String> for LeaseId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

/// Milliseconds since the Unix epoch, UTC.
///
/// The contract uses one clock for every component so event order and lease
/// expiry need no timezone or monotonic-clock negotiation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Timestamp(
    /// Milliseconds since the Unix epoch.
    pub u64,
);

impl Timestamp {
    /// A timestamp at `millis` milliseconds after the Unix epoch.
    #[must_use]
    pub const fn from_millis(millis: u64) -> Self {
        Self(millis)
    }

    /// The instant at `secs` whole seconds after the Unix epoch.
    #[must_use]
    pub const fn from_secs(secs: u64) -> Self {
        Self(secs.saturating_mul(1000))
    }

    /// The value in whole milliseconds.
    #[must_use]
    pub const fn as_millis(self) -> u64 {
        self.0
    }
}

/// What kind of isolation an instance uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InstanceKind {
    /// A hardware-virtualised machine (libvirt/QEMU, bhyve, Virtualization.framework).
    Vm,
    /// An OCI container.
    Container,
    /// A BSD jail.
    Jail,
}

/// The guest operating system, which selects the guest-side driver.
///
/// This is not the host OS; one host driver can serve several guest OSes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuestOs {
    /// A Linux guest.
    Linux,
    /// A FreeBSD or other BSD guest.
    #[serde(rename = "freebsd")]
    FreeBsd,
    /// A macOS guest.
    #[serde(rename = "macos")]
    MacOs,
    /// A Windows NT guest.
    Windows,
}

/// The class an instance belongs to; `cwld` owns what each class means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InstanceClass {
    /// A development VM, always ballooning.
    Dev,
    /// A desktop VM that can hold the GPU with fixed memory.
    Desktop,
    /// An ephemeral CI job.
    Ci,
    /// The Windows office profile: no GPU, balloon, RDP.
    Office,
}

/// One PCI function, as the hardware layer numbers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DeviceAddress {
    /// PCI domain (segment) number.
    pub domain: u16,
    /// PCI bus number.
    pub bus: u8,
    /// PCI slot (device) number.
    pub slot: u8,
    /// PCI function number.
    pub function: u8,
}

/// A device's broad class, used to pick the passthrough rules that apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceClass {
    /// A graphics processor, possibly with audio and USB functions beside it.
    Gpu,
    /// A graphics card's audio function.
    Audio,
    /// A USB controller.
    Usb,
    /// A network interface.
    Network,
    /// Anything else.
    Other,
}

/// Which kernel currently owns the exclusive card.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KernelOwner {
    /// The host kernel; its tenants share the card by the ladder.
    Host,
    /// One guest kernel; no host tenant may hold the card.
    Guest(InstanceId),
}

impl KernelOwner {
    /// Whether this is the host kernel.
    #[must_use]
    pub fn is_host(&self) -> bool {
        matches!(self, Self::Host)
    }

    /// The guest instance, when a guest owns the card.
    #[must_use]
    pub fn guest(&self) -> Option<&InstanceId> {
        match self {
            Self::Host => None,
            Self::Guest(id) => Some(id),
        }
    }
}

impl fmt::Display for KernelOwner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Host => f.write_str("host"),
            Self::Guest(id) => write!(f, "guest:{id}"),
        }
    }
}

/// The GPU platform's host-side priority ladder, highest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GpuLadder {
    /// `gpu-desktop`: the interactive desktop session.
    #[serde(rename = "gpu-desktop")]
    Desktop,
    /// `gpu-interactive`: latency-sensitive serving tenants.
    #[serde(rename = "gpu-interactive")]
    Interactive,
    /// `gpu-besteffort`: batch and hobby tenants.
    #[serde(rename = "gpu-besteffort")]
    BestEffort,
}

impl GpuLadder {
    /// The platform `PriorityClass` value of this rung.
    #[must_use]
    pub const fn priority(self) -> u32 {
        match self {
            Self::Desktop => 1_000_000,
            Self::Interactive => 1_000,
            Self::BestEffort => 100,
        }
    }

    /// The platform's name for this rung.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Desktop => "gpu-desktop",
            Self::Interactive => "gpu-interactive",
            Self::BestEffort => "gpu-besteffort",
        }
    }
}

impl fmt::Display for GpuLadder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A device's stable name plus the facts a decision needs; no host-specific
/// extras.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceFacts {
    /// The hardware-layer inventory key, never a raw serial.
    pub name: String,
    /// The PCI address, when the device is a PCI function.
    pub address: Option<DeviceAddress>,
    /// The vendor, as the hardware layer names it.
    pub vendor: Option<String>,
    /// The device class.
    pub class: DeviceClass,
    /// The IOMMU group the live kernel reports (a hardware-layer fact).
    pub iommu_group: Option<u32>,
    /// The driver bound on the host right now, if any.
    pub driver: Option<String>,
    /// The size in bytes of the device's first BAR, when the driver can read
    /// it. A fact, not a policy: whether it is a resizable-BAR window is the
    /// caller's decision.
    #[serde(default)]
    pub bar0_bytes: Option<u64>,
}

/// A memory request or grant, in MiB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryClaim {
    /// The minimum the instance needs to run.
    pub min_mib: u64,
    /// The maximum it may grow to.
    pub max_mib: u64,
    /// Whether the runtime may move the target while the instance runs.
    pub balloon: bool,
}

impl MemoryClaim {
    /// A fixed, non-ballooning claim of `mib` MiB.
    #[must_use]
    pub const fn fixed(mib: u64) -> Self {
        Self {
            min_mib: mib,
            max_mib: mib,
            balloon: false,
        }
    }
}

/// A CPU quota in cores (the `nixhost` `cpu.quotaCores` claim).
///
/// `cwld` applies it as a limit. It is never an admission criterion: the
/// memory guard gates RAM and pressure only.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CpuClaim {
    /// The quota in whole cores; fractional values are allowed.
    pub quota_cores: f32,
}

/// Sector sizes as the guest sees them; 4Kn means both fields are 4096.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectorSize {
    /// The logical sector size in bytes.
    pub logical: u32,
    /// The physical sector size in bytes.
    pub physical: u32,
}

impl SectorSize {
    /// The 4Kn geometry every block device must present.
    pub const FOUR_KN: Self = Self {
        logical: 4096,
        physical: 4096,
    };

    /// Whether this is a 4Kn geometry.
    #[must_use]
    pub const fn is_four_kn(self) -> bool {
        self.logical == 4096 && self.physical == 4096
    }
}

/// A block device handed to a guest: an existing zvol or a whole disk.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockDevice {
    /// The stable by-id path on the host.
    pub path: PathBuf,
    /// An optional serial the driver may expose to the guest.
    pub serial: Option<String>,
    /// The sector sizes the device presents.
    pub sector: SectorSize,
    /// Whether the guest may only read it.
    pub read_only: bool,
}

/// Everything `cwld` needs to define an instance; class rules are already
/// resolved into it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InstanceSpec {
    /// The instance this spec defines.
    pub id: InstanceId,
    /// The isolation kind.
    pub kind: InstanceKind,
    /// The guest OS.
    pub guest_os: GuestOs,
    /// The memory claim.
    pub memory: MemoryClaim,
    /// The CPU quota.
    pub cpu: CpuClaim,
    /// The class whose rules were applied.
    pub class: InstanceClass,
    /// Devices passed through exclusively to this instance.
    pub devices: Vec<DeviceAddress>,
    /// Disks attached to this instance.
    pub disks: Vec<BlockDevice>,
    /// The virtual CPU count; `None` lets the driver choose. Topology, never
    /// an admission criterion.
    #[serde(default)]
    pub vcpus: Option<u32>,
    /// The guest's network interface, when it has one.
    #[serde(default)]
    pub nic: Option<Nic>,
    /// Whether the instance exposes a local graphical console. The driver
    /// decides where it lives on the host.
    #[serde(default)]
    pub console: bool,
    /// The firmware identity the guest is frozen to, when it must be.
    #[serde(default)]
    pub identity: Option<Smbios>,
    /// What happens when the guest reboots itself; `None` lets the driver choose (macOS: the
    /// domain is destroyed, because a macOS restart hangs at the AppleSMC halt, and the caller
    /// treats the guest's reboot as a shutdown followed by a start).
    #[serde(default)]
    pub on_reboot: Option<RebootAction>,
}

/// What the hypervisor does when the guest reboots itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RebootAction {
    /// The hypervisor restarts the guest in place.
    Restart,
    /// The hypervisor ends the domain; whoever follows it starts it again if it must run.
    Destroy,
}

/// A guest network interface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nic {
    /// The MAC address the guest sees.
    pub mac: String,
    /// The device model by the driver's own name; `None` selects the driver's
    /// default for the guest OS.
    #[serde(default)]
    pub model: Option<String>,
    /// The host bridge the interface is a tap on (a declared link such as `vms0`); `None`: the
    /// driver's own network (a user-mode network for libvirt).
    #[serde(default)]
    pub bridge: Option<String>,
}

/// The firmware (SMBIOS) identity an instance presents. A deployment fact
/// supplied by the private instance definition, never defaulted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Smbios {
    /// The system manufacturer string.
    pub manufacturer: String,
    /// The system product string.
    pub product: String,
    /// The system version string.
    pub version: String,
    /// The optional system UUID.
    #[serde(default)]
    pub system_uuid: Option<String>,
    /// The optional board manufacturer.
    #[serde(default)]
    pub board_manufacturer: Option<String>,
    /// The optional board product.
    #[serde(default)]
    pub board_product: Option<String>,
    /// The optional board version.
    #[serde(default)]
    pub board_version: Option<String>,
}

/// The state `cwld` and `cdct` see; drivers never invent states outside this
/// set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InstanceState {
    /// Defined but not started.
    Defined,
    /// Started, not yet ready.
    Starting,
    /// Running and ready.
    Running,
    /// Stopping cleanly.
    Stopping,
    /// Suspended with its resources still held (guest paused, not stopped).
    Paused,
    /// Stopped.
    Stopped,
    /// Failed, with the driver's reason.
    Failed(String),
}

impl InstanceState {
    /// Whether the instance currently holds the resources it was granted.
    #[must_use]
    pub fn is_live(&self) -> bool {
        matches!(
            self,
            Self::Starting | Self::Running | Self::Stopping | Self::Paused
        )
    }
}

/// A guest command, used by the CI class only; desktops never expose exec.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuestExec {
    /// The program to run inside the guest.
    pub program: String,
    /// Its arguments.
    pub args: Vec<String>,
    /// How long it may run before the driver reports a timeout.
    pub timeout: Duration,
    /// Bytes for the command's standard input, written once and then closed.
    /// This is how a credential reaches a guest job: never in `args`, which
    /// any process list shows. `Debug` hides it.
    #[serde(default)]
    pub stdin: Option<Vec<u8>>,
}

impl fmt::Debug for GuestExec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GuestExec")
            .field("program", &self.program)
            .field("args", &self.args)
            .field("timeout", &self.timeout)
            .field("stdin", &self.stdin.as_ref().map(|_| "<hidden>"))
            .finish()
    }
}

/// The result of a guest command, including the exit status the job sees.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecResult {
    /// The exit status.
    pub status: i32,
    /// Standard output bytes.
    pub stdout: Vec<u8>,
    /// Standard error bytes.
    pub stderr: Vec<u8>,
}

/// Which output stream a streamed chunk belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecStream {
    /// Standard output.
    Stdout,
    /// Standard error.
    Stderr,
}

/// A piece of guest command output, delivered as the guest produces it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecChunk {
    /// The stream the bytes came from.
    pub stream: ExecStream,
    /// The bytes.
    pub bytes: Vec<u8>,
}

/// How a streamed guest command ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecOutcome {
    /// The command exited with this status.
    Exited(i32),
    /// The caller's sink asked to stop and the driver ended the command.
    Cancelled,
    /// The command outlived its timeout and the driver ended it.
    TimedOut,
}

/// One balloon or free-page reading; `actual_mib` is what the host holds, not
/// what it wants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BalloonStats {
    /// The balloon target the host last set.
    pub target_mib: u64,
    /// The memory the guest actually holds, when the driver can report it.
    pub actual_mib: Option<u64>,
    /// The guest's free-page count, when it reports one.
    pub free_pages: Option<u64>,
}

/// What the memory guard is allowed to use for a decision.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MemoryFacts {
    /// The kernel's `MemAvailable`, in MiB.
    pub available_mib: u64,
    /// Reclaimable ZFS ARC (capped at `size - c_min`), in MiB.
    pub evictable_arc_mib: u64,
    /// Memory pressure `full avg10`, in percent.
    pub pressure_full_avg10: f32,
}

impl MemoryFacts {
    /// Headroom the guard may spend: `MemAvailable` plus evictable ARC.
    #[must_use]
    pub const fn headroom_mib(&self) -> u64 {
        self.available_mib.saturating_add(self.evictable_arc_mib)
    }
}

/// Facts only the guest can report, used for 4Kn and class conformance checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuestHealth {
    /// Whether the guest agent answered and considers the guest ready.
    pub ready: bool,
    /// Whether the guest clock is synchronised.
    pub clock_synchronised: bool,
    /// When the guest booted, when it reports it.
    pub booted_at: Option<Timestamp>,
    /// The agent's version string.
    pub agent_version: Option<String>,
}

/// How a clean instance stop proceeds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopMode {
    /// Ask the guest to shut down cleanly.
    Clean,
    /// Put the guest into hibernation; never used for a GPU handover.
    Hibernate,
}

/// How a guest agent shuts the guest down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShutdownMode {
    /// Power the guest off.
    PowerOff,
    /// Reboot the guest.
    Reboot,
}

/// The filter a caller gives [`crate::HostDevices::enumerate`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceFilter {
    /// Only devices of this class, when set.
    pub class: Option<DeviceClass>,
    /// Only devices whose name matches, when set.
    pub name: Option<String>,
}

impl DeviceFilter {
    /// A filter that matches every device.
    #[must_use]
    pub const fn all() -> Self {
        Self {
            class: None,
            name: None,
        }
    }
}
