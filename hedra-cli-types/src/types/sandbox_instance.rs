pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One instance of a sandbox: one replica.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SandboxInstance {
    /// The replica's number, from 0.
    #[serde(default)]
    pub replica: i64,
    pub status: SandboxInstanceStatus,
    /// True from a restart's answer until the instance's new container runs, and while the platform replaces a running instance's container in place. `status` stays `running` and `started_at` is kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restarting: Option<bool>,
    /// True once the platform has taken a pause of the instance, until it is resumed; the pause's own answer may still read false. While paused its memory, disk and processes are kept, its compute is not billed and its disk is, at the sandbox's paused rate, which `billing.usd_per_hour` shows. `status` stays `running`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paused: Option<bool>,
    /// When a caller asked to pause the instance; set from the pause's 200 answer until the pause ends (by resume, wake, restart, or abandonment), whether or not the platform has taken it yet (`paused` turns true once it has). Null otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pause_requested_at: Option<DateTime<FixedOffset>>,
    /// When the instance started running; null while it starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub started_at: Option<DateTime<FixedOffset>>,
    /// When Hedra recorded the instance first passing its health check; its port answers 503 until the check first passes. The check is a request to the port's `health` path or, when the port sets no `health`, a connection to the port; a sandbox with no `ports` passes it when its command starts. Null until Hedra records the first pass. An instance first ready before Hedra began recording this time keeps it null, so on a `running` instance whose `ready_at` stays null, request the port to learn whether it answers. A restart, or Hedra replacing the instance's container, leaves it as it is: each new container answers 503 until it passes the check, and a `ready` event records each pass. Until a `ready` event dated after the restart or the replacement appears, a 503 means the new container has not passed yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ready_at: Option<DateTime<FixedOffset>>,
    /// When the instance stopped; null while it runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub stopped_at: Option<DateTime<FixedOffset>>,
    /// Why the instance failed; null unless `status` is `failed`. `platform_error`: the platform lost the instance or could not stage it; creating the sandbox again may succeed. `preempted`: Hedra reclaimed a spot sandbox's GPU, which deletes its disk; `stopped_at` is that moment and the charge ends there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_reason: Option<SandboxFailureReason>,
    /// Display explanation of `failure_reason`, when available; null otherwise. Wording may change. Use the reason code for programmatic decisions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_message: Option<String>,
    /// On a spot instance that failed `no_capacity`: whether on-demand capacity had room for it when this was read, so a create without `spot` may start, at the on-demand price. `false` may also mean that on-demand capacity could not be read. Null otherwise, or when a capacity reservation covers the retry, its coverage could not be read, or your workspace's pricing class is not `on_demand`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_demand_available: Option<bool>,
    /// On a spot sandbox that restarts automatically: when Hedra last reclaimed this instance's spot GPU, after which it was started again with an empty disk. Null if that has not happened.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_preempted_at: Option<DateTime<FixedOffset>>,
}

impl SandboxInstance {
    pub fn builder() -> SandboxInstanceBuilder {
        <SandboxInstanceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SandboxInstanceBuilder {
    replica: Option<i64>,
    status: Option<SandboxInstanceStatus>,
    restarting: Option<bool>,
    paused: Option<bool>,
    pause_requested_at: Option<DateTime<FixedOffset>>,
    started_at: Option<DateTime<FixedOffset>>,
    ready_at: Option<DateTime<FixedOffset>>,
    stopped_at: Option<DateTime<FixedOffset>>,
    failure_reason: Option<SandboxFailureReason>,
    failure_message: Option<String>,
    on_demand_available: Option<bool>,
    last_preempted_at: Option<DateTime<FixedOffset>>,
}

impl SandboxInstanceBuilder {
    pub fn replica(mut self, value: i64) -> Self {
        self.replica = Some(value);
        self
    }

    pub fn status(mut self, value: SandboxInstanceStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn restarting(mut self, value: bool) -> Self {
        self.restarting = Some(value);
        self
    }

    pub fn paused(mut self, value: bool) -> Self {
        self.paused = Some(value);
        self
    }

    pub fn pause_requested_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.pause_requested_at = Some(value);
        self
    }

    pub fn started_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.started_at = Some(value);
        self
    }

    pub fn ready_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.ready_at = Some(value);
        self
    }

    pub fn stopped_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.stopped_at = Some(value);
        self
    }

    pub fn failure_reason(mut self, value: SandboxFailureReason) -> Self {
        self.failure_reason = Some(value);
        self
    }

    pub fn failure_message(mut self, value: impl Into<String>) -> Self {
        self.failure_message = Some(value.into());
        self
    }

    pub fn on_demand_available(mut self, value: bool) -> Self {
        self.on_demand_available = Some(value);
        self
    }

    pub fn last_preempted_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.last_preempted_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SandboxInstance`].
    /// This method will fail if any of the following fields are not set:
    /// - [`replica`](SandboxInstanceBuilder::replica)
    /// - [`status`](SandboxInstanceBuilder::status)
    pub fn build(self) -> Result<SandboxInstance, BuildError> {
        Ok(SandboxInstance {
            replica: self.replica.ok_or_else(|| BuildError::missing_field("replica"))?,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            restarting: self.restarting,
            paused: self.paused,
            pause_requested_at: self.pause_requested_at,
            started_at: self.started_at,
            ready_at: self.ready_at,
            stopped_at: self.stopped_at,
            failure_reason: self.failure_reason,
            failure_message: self.failure_message,
            on_demand_available: self.on_demand_available,
            last_preempted_at: self.last_preempted_at,
        })
    }
}
