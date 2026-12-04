//! The one event envelope every component emits.

use serde::{Deserialize, Serialize};

use crate::types::{HolderId, InstanceId, Timestamp};

/// The component that emitted an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// The conductor.
    Cdct,
    /// The workload runtime.
    Cwld,
    /// The storage component.
    /// Serialized as "czfs"; "cdsk" (its name until 2026-12-04) is still read.
    #[serde(alias = "cdsk")]
    Czfs,
    /// The Linux driver.
    Clnx,
    /// The BSD driver.
    Cbsd,
    /// The Darwin driver.
    Cdwn,
    /// The Windows NT driver.
    Cwnt,
}

/// How urgent an event is for a human or a tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// Normal state change.
    Info,
    /// Something needs attention but the system continues.
    Warn,
    /// Something failed.
    Error,
}

/// What an event is about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Subject {
    /// One instance.
    Instance(InstanceId),
    /// One admission holder.
    Holder(HolderId),
    /// One device, by its hardware-layer name.
    Device(String),
    /// One dataset or disk.
    Dataset(String),
    /// One GPU tenant (a pod or the desktop session), by its name.
    Tenant(String),
    /// The whole host.
    Host,
}

/// An opaque, unique identifier for one event.
///
/// The producer assigns it; [`EventLog`] uses the host name and the host-scoped
/// sequence number, which is unique without a UUID dependency.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EventId(
    /// The opaque identifier text.
    pub String,
);

impl std::fmt::Display for EventId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// An opaque identifier that ties events of one operation together.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TraceId(
    /// The opaque trace identifier text.
    pub String,
);

/// The envelope each component wraps every state change in.
///
/// `kind` is dotted (`admission.granted`, `instance.running`, ...), and `data`
/// carries the kind-specific payload, versioned by the envelope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// Unique event identifier.
    pub id: EventId,
    /// When the event happened.
    pub at: Timestamp,
    /// The host that emitted it (a host fact, private in a deployment).
    pub host: String,
    /// The emitting component.
    pub source: Source,
    /// The dotted kind.
    pub kind: String,
    /// What the event is about.
    pub subject: Subject,
    /// Its urgency.
    pub severity: Severity,
    /// Per-host, monotonic; a gap is a bug.
    pub seq: u64,
    /// The kind-specific payload.
    pub data: serde_json::Value,
    /// An optional trace this event belongs to.
    pub trace: Option<TraceId>,
}

/// Assigns host, source and monotonic sequence numbers, and builds [`Event`]s.
///
/// One log per component per host. The next sequence number can be seeded from
/// persisted state so the per-host sequence survives a restart.
#[derive(Debug, Clone)]
pub struct EventLog {
    host: String,
    source: Source,
    next_seq: u64,
}

impl EventLog {
    /// A log for `host` and `source` whose first event carries `first_seq`.
    #[must_use]
    pub fn new(host: impl Into<String>, source: Source, first_seq: u64) -> Self {
        Self {
            host: host.into(),
            source,
            next_seq: first_seq,
        }
    }

    /// The host this log emits for.
    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }

    /// The source this log emits as.
    #[must_use]
    pub const fn source(&self) -> Source {
        self.source
    }

    /// The sequence number the next event will carry.
    #[must_use]
    pub const fn next_seq(&self) -> u64 {
        self.next_seq
    }

    /// Build the next event, advancing the sequence number.
    pub fn emit(
        &mut self,
        at: Timestamp,
        kind: impl Into<String>,
        subject: Subject,
        severity: Severity,
        data: serde_json::Value,
    ) -> Event {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        Event {
            id: EventId(format!("{}/{seq}", self.host)),
            at,
            host: self.host.clone(),
            source: self.source,
            kind: kind.into(),
            subject,
            severity,
            seq,
            data,
            trace: None,
        }
    }

    /// Attach a trace identifier to an event.
    #[must_use]
    pub fn with_trace(mut event: Event, trace: impl Into<String>) -> Event {
        event.trace = Some(TraceId(trace.into()));
        event
    }
}
