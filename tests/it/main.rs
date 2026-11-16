//! The contract's two promises: every data type survives a serde round trip,
//! and every trait can be implemented and used behind `dyn`.

use std::ops::ControlFlow;
use std::path::PathBuf;
use std::time::Duration;

use cdrv::{
    BalloonStats, BlockDevice, CpuClaim, DeviceAddress, DeviceClass, DeviceFacts, DeviceFilter,
    Event, EventId, EventLog, ExecChunk, ExecOutcome, ExecResult, ExecStream, GpuLadder,
    GuestAgent, GuestBlock, GuestExec, GuestHealth, GuestOs, HolderId, HostDevices, HostGpu,
    HostInstances, HostMemory, HostStorage, InstanceClass, InstanceId, InstanceKind, InstanceSpec,
    InstanceState, KernelOwner, LeaseId, MemoryClaim, MemoryFacts, Nic, Result, SectorSize,
    Severity, ShutdownMode, Smbios, Source, StopMode, Subject, Timestamp, TraceId,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;

fn round_trip<T>(value: &T) -> T
where
    T: Serialize + DeserializeOwned,
{
    let text = serde_json::to_string(value).expect("serialise");
    serde_json::from_str(&text).expect("deserialise")
}

fn address() -> DeviceAddress {
    DeviceAddress {
        domain: 0,
        bus: 3,
        slot: 0,
        function: 0,
    }
}

fn disk() -> BlockDevice {
    BlockDevice {
        path: PathBuf::from("/dev/zvol/example/instance-1"),
        serial: Some("synthetic-0001".to_owned()),
        sector: SectorSize::FOUR_KN,
        read_only: false,
    }
}

fn spec() -> InstanceSpec {
    InstanceSpec {
        id: InstanceId::from("example-gpu-vm"),
        kind: InstanceKind::Vm,
        guest_os: GuestOs::Windows,
        memory: MemoryClaim::fixed(24 * 1024),
        cpu: CpuClaim { quota_cores: 6.0 },
        vcpus: Some(8),
        nic: Some(Nic {
            mac: "02:00:00:00:00:01".to_owned(),
            model: None,
            bridge: None,
        }),
        on_reboot: None,
        console: true,
        identity: Some(Smbios {
            manufacturer: "Example".to_owned(),
            product: "Example Product".to_owned(),
            version: "1".to_owned(),
            system_uuid: None,
            board_manufacturer: None,
            board_product: None,
            board_version: None,
        }),
        class: InstanceClass::Desktop,
        devices: vec![address()],
        disks: vec![disk()],
    }
}

#[test]
fn identifiers_and_timestamps_round_trip() {
    assert_eq!(
        round_trip(&InstanceId::from("example")),
        InstanceId::from("example")
    );
    assert_eq!(round_trip(&HolderId::from("gpu")), HolderId::from("gpu"));
    assert_eq!(
        round_trip(&LeaseId::from("lease-1")),
        LeaseId::from("lease-1")
    );
    assert_eq!(
        round_trip(&Timestamp::from_secs(1_700_000_000)),
        Timestamp::from_millis(1_700_000_000_000)
    );
}

#[test]
fn instance_spec_round_trips_with_its_disk_and_device() {
    let spec = round_trip(&spec());
    assert_eq!(spec, self::spec());
    assert!(spec.disks[0].sector.is_four_kn());
}

#[test]
fn every_enum_variant_round_trips() {
    for state in [
        InstanceState::Defined,
        InstanceState::Starting,
        InstanceState::Running,
        InstanceState::Stopping,
        InstanceState::Paused,
        InstanceState::Stopped,
        InstanceState::Failed("synthetic failure".to_owned()),
    ] {
        assert_eq!(round_trip(&state), state);
    }
    for class in [
        InstanceClass::Dev,
        InstanceClass::Desktop,
        InstanceClass::Ci,
        InstanceClass::Office,
    ] {
        assert_eq!(round_trip(&class), class);
    }
    for os in [
        GuestOs::Linux,
        GuestOs::FreeBsd,
        GuestOs::MacOs,
        GuestOs::Windows,
    ] {
        assert_eq!(round_trip(&os), os);
    }
    for kind in [
        InstanceKind::Vm,
        InstanceKind::Container,
        InstanceKind::Jail,
    ] {
        assert_eq!(round_trip(&kind), kind);
    }
    for class in [
        DeviceClass::Gpu,
        DeviceClass::Audio,
        DeviceClass::Usb,
        DeviceClass::Network,
        DeviceClass::Other,
    ] {
        assert_eq!(round_trip(&class), class);
    }
    for mode in [StopMode::Clean, StopMode::Hibernate] {
        assert_eq!(round_trip(&mode), mode);
    }
    for mode in [ShutdownMode::PowerOff, ShutdownMode::Reboot] {
        assert_eq!(round_trip(&mode), mode);
    }
    for source in [
        Source::Cdct,
        Source::Cwld,
        Source::Cdsk,
        Source::Clnx,
        Source::Cbsd,
        Source::Cdwn,
        Source::Cwnt,
    ] {
        assert_eq!(round_trip(&source), source);
    }
    for severity in [Severity::Info, Severity::Warn, Severity::Error] {
        assert_eq!(round_trip(&severity), severity);
    }
    for ladder in [
        GpuLadder::Desktop,
        GpuLadder::Interactive,
        GpuLadder::BestEffort,
    ] {
        assert_eq!(round_trip(&ladder), ladder);
    }
    for owner in [
        KernelOwner::Host,
        KernelOwner::Guest(InstanceId::from("example-gpu-vm")),
    ] {
        assert_eq!(round_trip(&owner), owner);
    }
}

#[test]
fn the_kernel_owner_and_the_ladder_read_as_the_platform_names_them() {
    let guest = KernelOwner::Guest(InstanceId::from("example-gpu-vm"));
    assert!(KernelOwner::Host.is_host());
    assert_eq!(KernelOwner::Host.guest(), None);
    assert!(!guest.is_host());
    assert_eq!(
        guest.guest().map(InstanceId::as_str),
        Some("example-gpu-vm")
    );
    assert_eq!(guest.to_string(), "guest:example-gpu-vm");
    assert_eq!(KernelOwner::Host.to_string(), "host");

    assert!(GpuLadder::Desktop.priority() > GpuLadder::Interactive.priority());
    assert!(GpuLadder::Interactive.priority() > GpuLadder::BestEffort.priority());
    assert_eq!(GpuLadder::Desktop.name(), "gpu-desktop");
    assert_eq!(GpuLadder::Interactive.to_string(), "gpu-interactive");
    assert_eq!(
        serde_json::to_string(&GpuLadder::BestEffort).expect("serialise"),
        "\"gpu-besteffort\""
    );
}

#[test]
fn facts_and_guest_payloads_round_trip() {
    let facts = DeviceFacts {
        bar0_bytes: Some(1 << 34),
        name: "example-gpu".to_owned(),
        address: Some(address()),
        vendor: Some("synthetic-vendor".to_owned()),
        class: DeviceClass::Gpu,
        iommu_group: Some(14),
        driver: Some("vfio-pci".to_owned()),
    };
    assert_eq!(round_trip(&facts), facts);

    let memory = MemoryFacts {
        available_mib: 40_960,
        evictable_arc_mib: 8_192,
        pressure_full_avg10: 1.5,
    };
    assert_eq!(round_trip(&memory), memory);
    assert_eq!(memory.headroom_mib(), 49_152);

    let stats = BalloonStats {
        target_mib: 8_192,
        actual_mib: Some(7_936),
        free_pages: Some(12_345),
    };
    assert_eq!(round_trip(&stats), stats);

    let health = GuestHealth {
        ready: true,
        clock_synchronised: true,
        booted_at: Some(Timestamp::from_secs(1_700_000_000)),
        agent_version: Some("0.0.0-test".to_owned()),
    };
    assert_eq!(round_trip(&health), health);

    let exec = GuestExec {
        program: "true".to_owned(),
        args: vec!["--synthetic".to_owned()],
        timeout: Duration::from_secs(5),
        stdin: Some(b"synthetic-secret".to_vec()),
    };
    assert_eq!(round_trip(&exec), exec);
    assert!(!format!("{exec:?}").contains("synthetic-secret"));

    let result = ExecResult {
        status: 0,
        stdout: b"synthetic".to_vec(),
        stderr: Vec::new(),
    };
    assert_eq!(round_trip(&result), result);

    let filter = DeviceFilter {
        class: Some(DeviceClass::Gpu),
        name: None,
    };
    assert_eq!(round_trip(&filter), filter);
}

#[test]
fn the_event_envelope_round_trips_and_assigns_monotonic_sequences() {
    let mut log = EventLog::new("synthetic-host", Source::Cdct, 7);
    let event = log.emit(
        Timestamp::from_secs(1_700_000_000),
        "admission.granted",
        Subject::Holder(HolderId::from("gpu")),
        Severity::Info,
        json!({"instance": "example-gpu-vm"}),
    );
    assert_eq!(event.seq, 7);
    assert_eq!(event.id, EventId("synthetic-host/7".to_owned()));
    assert_eq!(log.next_seq(), 8);
    assert_eq!(round_trip(&event), event);

    let second = EventLog::with_trace(
        log.emit(
            Timestamp::from_secs(1_700_000_001),
            "holder.released",
            Subject::Instance(InstanceId::from("example-gpu-vm")),
            Severity::Warn,
            json!({"reason": "reconciled"}),
        ),
        "switch-1",
    );
    assert_eq!(second.seq, 8);
    assert_eq!(second.trace, Some(TraceId("switch-1".to_owned())));
    let decoded: Event = round_trip(&second);
    assert_eq!(decoded, second);
}

/// A minimal driver used only to prove the interfaces are usable behind `dyn`.
struct FakeDriver {
    state: InstanceState,
}

impl HostInstances for FakeDriver {
    fn list(&self) -> Result<Vec<(InstanceId, InstanceState)>> {
        Ok(vec![(InstanceId::from("example"), self.state.clone())])
    }

    fn define(&self, _spec: &InstanceSpec) -> Result<()> {
        Ok(())
    }

    fn start(&self, _id: &InstanceId) -> Result<()> {
        Ok(())
    }

    fn stop(&self, _id: &InstanceId, mode: StopMode) -> Result<()> {
        if mode == StopMode::Hibernate {
            return Err("synthetic driver never hibernates".into());
        }
        Ok(())
    }

    fn destroy(&self, _id: &InstanceId) -> Result<()> {
        Ok(())
    }

    fn state(&self, _id: &InstanceId) -> Result<InstanceState> {
        Ok(self.state.clone())
    }

    fn events(&self) -> Result<cdrv::EventStream> {
        Ok(Box::new(std::iter::empty()))
    }
}

impl HostDevices for FakeDriver {
    fn enumerate(&self, _filter: DeviceFilter) -> Result<Vec<DeviceFacts>> {
        Ok(vec![DeviceFacts {
            bar0_bytes: None,
            name: "example-gpu".to_owned(),
            address: Some(address()),
            vendor: None,
            class: DeviceClass::Gpu,
            iommu_group: Some(14),
            driver: Some("vfio-pci".to_owned()),
        }])
    }

    fn bind_passthrough(&self, _dev: &DeviceAddress) -> Result<()> {
        Ok(())
    }

    fn unbind_passthrough(&self, _dev: &DeviceAddress) -> Result<()> {
        Ok(())
    }

    fn reset(&self, _dev: &DeviceAddress) -> Result<()> {
        Ok(())
    }
}

impl HostGpu for FakeDriver {
    fn stop_tenant(&self, _tenant: &str, _ladder: GpuLadder) -> Result<()> {
        Ok(())
    }

    fn tenant_replicas(&self, _tenant: &str, _ladder: GpuLadder) -> Result<u32> {
        Ok(3)
    }

    fn start_tenant(&self, _tenant: &str, _ladder: GpuLadder, _replicas: u32) -> Result<()> {
        Ok(())
    }

    fn sunshine_follows(&self, kernel: &KernelOwner) -> Result<()> {
        if kernel.is_host() {
            return Ok(());
        }
        Ok(())
    }
}

impl HostMemory for FakeDriver {
    fn facts(&self) -> Result<MemoryFacts> {
        Ok(MemoryFacts {
            available_mib: 40_960,
            evictable_arc_mib: 0,
            pressure_full_avg10: 0.0,
        })
    }

    fn set_balloon(&self, _id: &InstanceId, _target_mib: u64) -> Result<()> {
        Ok(())
    }

    fn balloon_stats(&self, _id: &InstanceId) -> Result<BalloonStats> {
        Ok(BalloonStats {
            target_mib: 0,
            actual_mib: None,
            free_pages: None,
        })
    }
}

impl HostStorage for FakeDriver {
    fn attach(&self, _id: &InstanceId, disk: &BlockDevice) -> Result<()> {
        if !disk.sector.is_four_kn() {
            return Err("synthetic driver refuses non-4Kn".into());
        }
        Ok(())
    }

    fn detach(&self, _id: &InstanceId, _disk: &BlockDevice) -> Result<()> {
        Ok(())
    }
}

impl GuestAgent for FakeDriver {
    fn health(&self) -> Result<GuestHealth> {
        Ok(GuestHealth {
            ready: true,
            clock_synchronised: true,
            booted_at: None,
            agent_version: None,
        })
    }

    fn shutdown(&self, _mode: ShutdownMode) -> Result<()> {
        Ok(())
    }

    fn exec(&self, _req: &GuestExec) -> Result<ExecResult> {
        Ok(ExecResult {
            status: 0,
            stdout: Vec::new(),
            stderr: Vec::new(),
        })
    }

    fn exec_stream(
        &self,
        _req: &GuestExec,
        sink: &mut dyn FnMut(ExecChunk) -> ControlFlow<()>,
    ) -> Result<ExecOutcome> {
        for line in ["one", "two", "three"] {
            let chunk = ExecChunk {
                stream: ExecStream::Stdout,
                bytes: line.as_bytes().to_vec(),
            };
            if sink(chunk).is_break() {
                return Ok(ExecOutcome::Cancelled);
            }
        }
        Ok(ExecOutcome::Exited(0))
    }

    fn free_page_reporting(&self, _enable: bool) -> Result<()> {
        Ok(())
    }
}

impl GuestBlock for FakeDriver {
    fn sector_sizes(&self, _disk: &BlockDevice) -> Result<SectorSize> {
        Ok(SectorSize::FOUR_KN)
    }
}

fn use_every_trait(
    host: &dyn HostInstances,
    devices: &dyn HostDevices,
    gpu: &dyn HostGpu,
    memory: &dyn HostMemory,
    storage: &dyn HostStorage,
    agent: &dyn GuestAgent,
    block: &dyn GuestBlock,
) -> usize {
    let instances = host.list().expect("list");
    let found = devices.enumerate(DeviceFilter::all()).expect("enumerate");
    gpu.stop_tenant("example-tenant", GpuLadder::BestEffort)
        .expect("a tenant leaves the card");
    let replicas = gpu
        .tenant_replicas("example-tenant", GpuLadder::BestEffort)
        .unwrap();
    assert_eq!(replicas, 3);
    gpu.start_tenant("example-tenant", GpuLadder::BestEffort, replicas)
        .expect("a tenant returns to the card");
    gpu.sunshine_follows(&KernelOwner::Host)
        .expect("Sunshine follows the card");
    let _ = memory.facts().expect("facts");
    storage.attach(&instances[0].0, &disk()).expect("attach");
    let _ = agent.health().expect("health");
    let _ = block.sector_sizes(&disk()).expect("sectors");
    let _ = host.events().expect("events").count();
    instances.len() + found.len()
}

#[test]
fn every_trait_is_object_safe_and_usable_behind_dyn() {
    let fake = FakeDriver {
        state: InstanceState::Running,
    };
    assert_eq!(
        use_every_trait(&fake, &fake, &fake, &fake, &fake, &fake, &fake),
        2
    );

    let host: Box<dyn HostInstances> = Box::new(FakeDriver {
        state: InstanceState::Stopped,
    });
    assert_eq!(
        host.state(&InstanceId::from("example")).expect("state"),
        InstanceState::Stopped
    );
    assert!(
        host.stop(&InstanceId::from("example"), StopMode::Hibernate)
            .is_err()
    );
    assert!(
        host.stop(&InstanceId::from("example"), StopMode::Clean)
            .is_ok()
    );
}

#[test]
fn a_paused_instance_still_holds_its_resources() {
    assert!(InstanceState::Paused.is_live());
    assert!(!InstanceState::Stopped.is_live());
}

#[test]
fn an_old_spec_without_the_new_fields_still_reads() {
    let mut value = serde_json::to_value(spec()).unwrap();
    let object = value.as_object_mut().unwrap();
    for key in ["vcpus", "nic", "console", "identity"] {
        object.remove(key);
    }
    let old: InstanceSpec = serde_json::from_value(value).unwrap();
    assert_eq!(old.vcpus, None);
    assert_eq!(old.nic, None);
    assert!(!old.console);
    assert_eq!(old.identity, None);
}

#[test]
fn a_streamed_exec_delivers_chunks_and_a_break_cancels_it() {
    let agent: Box<dyn GuestAgent> = Box::new(FakeDriver {
        state: InstanceState::Running,
    });
    let request = GuestExec {
        program: "job".to_owned(),
        args: Vec::new(),
        timeout: Duration::from_secs(5),
        stdin: None,
    };
    let mut seen = Vec::new();
    let all = agent
        .exec_stream(&request, &mut |chunk| {
            seen.push(chunk.bytes);
            ControlFlow::Continue(())
        })
        .unwrap();
    assert_eq!(all, ExecOutcome::Exited(0));
    assert_eq!(seen.len(), 3);

    let mut count = 0;
    let cancelled = agent
        .exec_stream(&request, &mut |_| {
            count += 1;
            ControlFlow::Break(())
        })
        .unwrap();
    assert_eq!(cancelled, ExecOutcome::Cancelled);
    assert_eq!(count, 1, "the driver stops pushing after a break");
}

#[test]
fn a_host_driver_without_a_device_plugin_refuses_the_restart() {
    let driver = FakeDriver {
        state: InstanceState::Stopped,
    };
    let error = driver
        .restart_device_plugin()
        .expect_err("the default has no plugin to restart");
    assert!(error.to_string().contains("device plugin"), "{error}");
}

#[test]
fn the_reboot_action_and_the_bridge_are_optional_in_old_data_and_round_trip() {
    let old = json!({"mac": "02:00:00:00:00:01"});
    let nic: Nic = serde_json::from_value(old).expect("a nic without a bridge");
    assert_eq!(nic.bridge, None);
    let bridged = Nic {
        mac: "02:00:00:00:00:02".to_owned(),
        model: None,
        bridge: Some("vms0".to_owned()),
    };
    assert_eq!(round_trip(&bridged), bridged);
    let mut s = spec();
    s.on_reboot = Some(cdrv::RebootAction::Destroy);
    assert_eq!(round_trip(&s).on_reboot, Some(cdrv::RebootAction::Destroy));
    let mut value = serde_json::to_value(spec()).expect("a value");
    value
        .as_object_mut()
        .expect("an object")
        .remove("on_reboot");
    let old_spec: InstanceSpec = serde_json::from_value(value).expect("a spec without on_reboot");
    assert_eq!(old_spec.on_reboot, None);
}
