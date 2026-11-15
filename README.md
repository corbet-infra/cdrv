# cdrv — the contract for the VM/GPU system

`cdrv` is the shared contract between the conductor (`cdct`), the workload
runtime (`cwld`), the storage component (`cdsk`) and the OS drivers (`clnx`,
`cbsd`, `cdwn`, `cwnt`). It contains shared data types, the host-side and
guest-side traits those drivers implement, and the one event envelope.

## Purpose

- One definition of every value that crosses a component boundary: instance
  identifiers and specs, memory and CPU claims, device and disk facts, observed
  instance states, guest health, and the event envelope.
- One object-safe host interface (`HostInstances`, `HostDevices`,
  `HostMemory`, `HostStorage`) and guest interface (`GuestAgent`,
  `GuestBlock`) per OS driver.
- `serde` derives on every data type, so the same values travel as JSON in the
  event stream and the persisted state.

## Boundaries — this crate must never

- contain an implementation: no libvirt, ZFS, systemd, VFIO or sysfs call, and
  no fake except in tests,
- hold host policy (priority ladders, admission thresholds) or host data (real
  PCI addresses, serials, hostnames, IPs); tests use synthetic values only,
- decide anything. Decisions belong to `cdct`; execution belongs to `cwld` and
  the driver crates.

## How to run the tests

```sh
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The test binary (`tests/it/main.rs`) has two jobs: every data type and the event
envelope survive a JSON round trip, and a small in-crate fake proves every trait
is object safe and usable behind `dyn`.

## License

`LGPL-3.0-only WITH LGPL-3.0-linking-exception`; see `LICENSE`.
