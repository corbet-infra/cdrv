# cdrv — the contract for the VM/GPU system

`cdrv` is the shared Rust library that defines the values and interfaces
exchanged between the conductor (`cdct`), the workload runtime (`cwld`), the
storage component (`czfs`) and the OS drivers (`clnx`, `cbsd`, `cdwn`, `cwnt`).
It contains data types, the host-side and guest-side traits those drivers
implement, and the one event envelope. It is a library only: it has no
binaries, no command-line interface, no configuration file and no environment
variables.

## Purpose

- One definition of every value that crosses a component boundary: instance
  identifiers and specs, memory and CPU claims, device and disk facts, observed
  instance states, guest health, and the event envelope.
- One object-safe host interface (`HostInstances`, `HostDevices`, `HostGpu`,
  `HostMemory`, `HostStorage`, `DiskReset`) and guest interface (`GuestAgent`,
  `GuestBlock`) per OS driver.
- The GPU platform's shared vocabulary: `KernelOwner` (the one kernel that owns
  the card) and the `GpuLadder` rungs, which a plan and a driver must name the
  same way.
- `serde` derives on every data type, so the same values travel as JSON in the
  event stream and in persisted state.

## Boundaries

The crate holds no implementation (no libvirt, ZFS, systemd, VFIO or sysfs
call, and no fake outside tests), no host policy and no host data. The ladder
rungs are contract vocabulary rather than policy: a plan and a driver must name
them identically. Decisions belong to `cdct`; execution belongs to `cwld` and
the driver crates.

## Package

| Item | Value |
|---|---|
| Crate type | Library (`src/lib.rs`), no binaries |
| Name | `cdrv` |
| Version | `0.1.0` |
| Rust edition | 2024 |
| Dependencies | `serde` 1 (feature `derive`), `serde_json` 1 |
| Cargo features | None defined |
| Lint | `unsafe_code = "forbid"` in `Cargo.toml` and `#![forbid(unsafe_code)]` in `src/lib.rs` |

Modules: `cdrv::event`, `cdrv::traits`, `cdrv::types`. The most-used items are
re-exported at the crate root.

## Public interface

### Type aliases

| Alias | Definition | Purpose |
|---|---|---|
| `Error` | `Box<dyn std::error::Error + Send + Sync>` | Error every driver method returns |
| `Result<T>` | `std::result::Result<T, Error>` | Result every driver method returns |
| `EventStream` | `Box<dyn Iterator<Item = Event> + Send>` | Events pushed by a driver |

### Host-side traits

All methods take `&self` and have no generic parameters, so each trait is
object safe.

`HostInstances` — lifecycle of VMs, containers and jails on a host.

| Method | Returns | Meaning |
|---|---|---|
| `list()` | `Result<Vec<(InstanceId, InstanceState)>>` | Every instance the driver owns, with its state |
| `define(&InstanceSpec)` | `Result<()>` | Define an instance; idempotent, never starts it |
| `start(&InstanceId)` | `Result<()>` | Start a defined instance; returns once starting, not ready |
| `stop(&InstanceId, StopMode)` | `Result<()>` | Ask the guest to stop cleanly; never a destroy |
| `destroy(&InstanceId)` | `Result<()>` | Force an instance off after a failed clean stop |
| `state(&InstanceId)` | `Result<InstanceState>` | Observe the current state |
| `events()` | `Result<EventStream>` | Lifecycle events as they happen |

`HostDevices` — devices a host can hand out exclusively.

| Method | Returns | Meaning |
|---|---|---|
| `enumerate(DeviceFilter)` | `Result<Vec<DeviceFacts>>` | Matching devices, with IOMMU group and current driver |
| `bind_passthrough(&DeviceAddress)` | `Result<()>` | Bind a device (or its whole IOMMU group) to the passthrough driver |
| `unbind_passthrough(&DeviceAddress)` | `Result<()>` | Return a device to its normal host driver |
| `reset(&DeviceAddress)` | `Result<()>` | Reset a device after a guest released it |

`HostGpu` — the host GPU platform's tenants and the Sunshine service.
This is not device passthrough.

| Method | Returns | Meaning |
|---|---|---|
| `tenant_replicas(&str, GpuLadder)` | `Result<u32>` | Replicas a tenant runs now (1 for the desktop session) |
| `stop_tenant(&str, GpuLadder)` | `Result<()>` | Take one host tenant off the card |
| `start_tenant(&str, GpuLadder, u32)` | `Result<()>` | Return a tenant to the card at its rung and replica count |
| `sunshine_follows(&KernelOwner)` | `Result<()>` | Move Sunshine to the kernel that owns the card |
| `restart_device_plugin()` | `Result<()>` | Restart the GPU device plugin; the default implementation returns an error |

`HostMemory` — memory control and reporting.

| Method | Returns | Meaning |
|---|---|---|
| `facts()` | `Result<MemoryFacts>` | Facts an admission decision may use |
| `set_balloon(&InstanceId, u64)` | `Result<()>` | Move an instance's balloon target, in MiB |
| `balloon_stats(&InstanceId)` | `Result<BalloonStats>` | Current balloon and free-page figures |

`DiskReset` — return an instance's disk to its clean state.

| Method | Returns | Meaning |
|---|---|---|
| `reset_to_clean(&InstanceId)` | `Result<()>` | Reset the instance's disk to its clean snapshot |

`HostStorage` — disks attached to instances.

| Method | Returns | Meaning |
|---|---|---|
| `attach(&InstanceId, &BlockDevice)` | `Result<()>` | Attach an existing 4Kn block device; refuse anything else |
| `detach(&InstanceId, &BlockDevice)` | `Result<()>` | Detach a disk the guest no longer holds |

`GuestAgent` — the guest agent every OS driver must provide.

| Method | Returns | Meaning |
|---|---|---|
| `health()` | `Result<GuestHealth>` | The guest's health, clock and boot facts |
| `shutdown(ShutdownMode)` | `Result<()>` | Shut the guest down cleanly |
| `exec(&GuestExec)` | `Result<ExecResult>` | Run a command (CI class only) |
| `exec_stream(&GuestExec, &mut dyn FnMut(ExecChunk) -> ControlFlow<()>)` | `Result<ExecOutcome>` | Stream output to a sink; a `Break` cancels the command (CI class only) |
| `free_page_reporting(bool)` | `Result<()>` | Enable or disable free-page reporting |

`GuestBlock` — facts only the guest can report.

| Method | Returns | Meaning |
|---|---|---|
| `sector_sizes(&BlockDevice)` | `Result<SectorSize>` | Sector sizes the guest actually sees |

### Identifiers and time

| Type | Representation | Notes |
|---|---|---|
| `InstanceId` | newtype over `String` | `as_str`, `Display`, `From<&str>`, `From<String>`; serde transparent |
| `HolderId` | newtype over `String` | Admission holder identifier; same conversions |
| `LeaseId` | newtype over `String` | Lease identifier; same conversions |
| `Timestamp` | newtype over `u64` milliseconds since the Unix epoch | `from_millis`, `from_secs`, `as_millis` |
| `EventId` | newtype over `String` | Opaque event identifier; `Display` |
| `TraceId` | newtype over `String` | Opaque identifier tying one operation's events together |

### Enumerations

Enumerations derive `Serialize`/`Deserialize`; names below are the JSON forms.

| Enum | Variants |
|---|---|
| `InstanceKind` | `Vm`, `Container`, `Jail` (`vm`, `container`, `jail`) |
| `GuestOs` | `Linux`, `FreeBsd` (`freebsd`), `MacOs` (`macos`), `Windows` |
| `InstanceClass` | `Dev`, `Desktop`, `Ci`, `Office` (`dev`, `desktop`, `ci`, `office`) |
| `DeviceClass` | `Gpu`, `Audio`, `Usb`, `Network`, `Other` |
| `KernelOwner` | `Host`, `Guest(InstanceId)`; `is_host()`, `guest()`, `Display` (`host`, `guest:<id>`) |
| `GpuLadder` | `Desktop` (`gpu-desktop`, priority 1000000), `Interactive` (`gpu-interactive`, priority 1000), `BestEffort` (`gpu-besteffort`, priority 100); `name()`, `priority()` |
| `InstanceState` | `Defined`, `Starting`, `Running`, `Stopping`, `Paused`, `Stopped`, `Failed(String)`; `is_live()` is true for `Starting`, `Running`, `Stopping`, `Paused` |
| `RebootAction` | `Restart`, `Destroy` (`restart`, `destroy`) |
| `StopMode` | `Clean`, `Hibernate` |
| `ShutdownMode` | `PowerOff`, `Reboot` |
| `ExecStream` | `Stdout`, `Stderr` |
| `ExecOutcome` | `Exited(i32)`, `Cancelled`, `TimedOut` |

### Data structures

| Type | Fields |
|---|---|
| `DeviceAddress` | `domain: u16`, `bus: u8`, `slot: u8`, `function: u8` |
| `DeviceFacts` | `name: String`, `address: Option<DeviceAddress>`, `vendor: Option<String>`, `class: DeviceClass`, `iommu_group: Option<u32>`, `driver: Option<String>`, `bar0_bytes: Option<u64>` (default) |
| `DeviceFilter` | `class: Option<DeviceClass>`, `name: Option<String>`; `all()` matches everything |
| `MemoryClaim` | `min_mib: u64`, `max_mib: u64`, `balloon: bool`; `fixed(mib)` sets min = max and `balloon = false` |
| `CpuClaim` | `quota_cores: f32` |
| `SectorSize` | `logical: u32`, `physical: u32`; `FOUR_KN` = 4096/4096, `is_four_kn()` |
| `BlockDevice` | `path: PathBuf`, `serial: Option<String>`, `sector: SectorSize`, `read_only: bool` |
| `InstanceSpec` | `id: InstanceId`, `kind: InstanceKind`, `guest_os: GuestOs`, `memory: MemoryClaim`, `cpu: CpuClaim`, `class: InstanceClass`, `devices: Vec<DeviceAddress>`, `disks: Vec<BlockDevice>`, `vcpus: Option<u32>` (default), `nic: Option<Nic>` (default), `console: bool` (default), `identity: Option<Smbios>` (default), `on_reboot: Option<RebootAction>` (default) |
| `Nic` | `mac: String`, `model: Option<String>` (default), `bridge: Option<String>` (default) |
| `Smbios` | `manufacturer: String`, `product: String`, `version: String`, `system_uuid`, `board_manufacturer`, `board_product`, `board_version` (all `Option<String>`, default) |
| `GuestExec` | `program: String`, `args: Vec<String>`, `timeout: Duration`, `stdin: Option<Vec<u8>>` (default); `Debug` hides `stdin` |
| `ExecResult` | `status: i32`, `stdout: Vec<u8>`, `stderr: Vec<u8>` |
| `ExecChunk` | `stream: ExecStream`, `bytes: Vec<u8>` |
| `BalloonStats` | `target_mib: u64`, `actual_mib: Option<u64>`, `free_pages: Option<u64>` |
| `MemoryFacts` | `available_mib: u64`, `evictable_arc_mib: u64`, `pressure_full_avg10: f32`; `headroom_mib()` = available + evictable ARC |
| `GuestHealth` | `ready: bool`, `clock_synchronised: bool`, `booted_at: Option<Timestamp>`, `agent_version: Option<String>` |

### Event envelope

`Event` has fields `id: EventId`, `at: Timestamp`, `host: String`,
`source: Source`, `kind: String` (dotted, e.g. `admission.granted`),
`subject: Subject`, `severity: Severity`, `seq: u64` (per-host, monotonic),
`data: serde_json::Value`, `trace: Option<TraceId>`.

| Enum | Variants |
|---|---|
| `Source` | `Cdct`, `Cwld`, `Czfs` (serialized as `czfs`; `cdsk` is accepted as an alias), `Clnx`, `Cbsd`, `Cdwn`, `Cwnt` |
| `Severity` | `Info`, `Warn`, `Error` |
| `Subject` | `Instance(InstanceId)`, `Holder(HolderId)`, `Device(String)`, `Dataset(String)`, `Tenant(String)`, `Host` |

`EventLog` assigns the host, source and per-host sequence number:

| Item | Signature | Meaning |
|---|---|---|
| `EventLog::new` | `(host: impl Into<String>, source: Source, first_seq: u64) -> Self` | One log per component per host |
| `host()` | `-> &str` | Host the log emits for |
| `source()` | `-> Source` | Source the log emits as |
| `next_seq()` | `-> u64` | Sequence number the next event will carry |
| `emit()` | `(&mut self, at: Timestamp, kind: impl Into<String>, subject: Subject, severity: Severity, data: serde_json::Value) -> Event` | Build the next event and advance the sequence |
| `with_trace()` | `(Event, impl Into<String>) -> Event` | Attach a trace identifier |

The emitted event identifier is `"<host>/<seq>"`.

## Usage

Add the crate as a path dependency:

```toml
[dependencies]
cdrv = { path = "../cdrv" }
```

Use the shared types and build an event:

```rust
use cdrv::{
    EventLog, InstanceId, MemoryClaim, SectorSize, Severity, Source, Subject, Timestamp,
};

fn main() {
    let claim = MemoryClaim::fixed(24 * 1024);
    assert_eq!(claim.min_mib, claim.max_mib);
    assert!(SectorSize::FOUR_KN.is_four_kn());

    let mut log = EventLog::new("host-a", Source::Cdct, 1);
    let event = log.emit(
        Timestamp::from_secs(1_700_000_000),
        "instance.running",
        Subject::Instance(InstanceId::from("example-vm")),
        Severity::Info,
        serde_json::json!({"vcpus": 8}),
    );
    println!("{} {} {}", event.id, event.kind, event.seq);
}
```

Implement the traits for a driver, then use them behind `dyn`:

```rust
use cdrv::{
    EventStream, HostInstances, InstanceId, InstanceSpec, InstanceState, Result, StopMode,
};

struct ExampleDriver;

impl HostInstances for ExampleDriver {
    fn list(&self) -> Result<Vec<(InstanceId, InstanceState)>> {
        Ok(Vec::new())
    }
    fn define(&self, _spec: &InstanceSpec) -> Result<()> {
        Ok(())
    }
    fn start(&self, _id: &InstanceId) -> Result<()> {
        Ok(())
    }
    fn stop(&self, _id: &InstanceId, _mode: StopMode) -> Result<()> {
        Ok(())
    }
    fn destroy(&self, _id: &InstanceId) -> Result<()> {
        Ok(())
    }
    fn state(&self, _id: &InstanceId) -> Result<InstanceState> {
        Ok(InstanceState::Stopped)
    }
    fn events(&self) -> Result<EventStream> {
        Ok(Box::new(std::iter::empty()))
    }
}

fn use_driver(host: &dyn HostInstances) {
    let _ = host.list();
}
```

## Integration with the family

The crate is the only shared definition of the values between the components;
the code names the members and their roles:

| Component | Role | Relation to `cdrv` |
|---|---|---|
| `cdct` | Conductor | Makes decisions using these types; emits events with `Source::Cdct` |
| `cwld` | Workload runtime | Executes `InstanceSpec`s; emits events with `Source::Cwld` |
| `czfs` | Storage component | Emits events with `Source::Czfs` (the pre-2026-12-04 name `cdsk` is still read) |
| `clnx`, `cbsd`, `cdwn`, `cwnt` | OS drivers (Linux, BSD, Darwin, Windows NT) | Implement the host-side and guest-side traits; emit events with the matching `Source` variant |

No sibling repository that consumes this crate is named in the code.

## Build and test

The toolchain is Rust `stable` (`.prototools`); the crate uses edition 2024.
Dependency-licence policy is in `deny.toml` (permissive licences only, with an
exception for this crate; yanked advisories denied).

CI is declared in `.ci/ccid.toml` and rendered into the Forgejo workflows in
`.forgejo/workflows/`:

- the `verify` job runs `bash .ci/run-cached.sh`, which installs `moon` and
  `proto` from nixpkgs, installs Rust `stable`, runs `ccid render --check`
  and then `ccid cached --check rust` with content-keyed result reuse;
- the `rust` check declares the `cargo` actions `fmt`, `test` and `clippy`;
- the `portable-paths` job runs the `portable-paths` check.

Locally, the same three cargo actions are:

```sh
cargo fmt --check
cargo test
cargo clippy
```

Tests are the integration test target `tests/it/main.rs`:

- every data type and the event envelope survive a JSON round trip;
- a test-local fake implements every trait and is used behind `dyn`,
  proving each trait is object safe;
- further tests cover a paused instance holding its resources, reading an old
  `InstanceSpec`/`Nic` without the newer optional fields, streamed exec
  delivering chunks and cancelling on `Break`, and the default
  `restart_device_plugin` returning an error.

## License

`LGPL-3.0-only WITH LGPL-3.0-linking-exception`; see `LICENSE`.
