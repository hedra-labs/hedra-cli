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
    /// When the instance started running; null while it starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub started_at: Option<DateTime<FixedOffset>>,
    /// When the instance stopped; null while it runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub stopped_at: Option<DateTime<FixedOffset>>,
    /// Why the instance failed; null unless `status` is `failed`. `platform_error`: the platform lost the instance or could not stage it; creating the sandbox again may succeed. `preempted`: Hedra reclaimed a spot sandbox's GPU, which deletes its disk; `stopped_at` is that moment and the charge ends there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_reason: Option<SandboxFailureReason>,
    /// On a spot instance that failed `no_capacity`: whether on-demand capacity had room for it when this was read, so a create without `spot` may start, at the on-demand price. `false` may also mean that on-demand capacity could not be read. Null otherwise, or when a capacity reservation covers the retry or its coverage could not be read.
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
    started_at: Option<DateTime<FixedOffset>>,
    stopped_at: Option<DateTime<FixedOffset>>,
    failure_reason: Option<SandboxFailureReason>,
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

    pub fn started_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.started_at = Some(value);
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
            started_at: self.started_at,
            stopped_at: self.stopped_at,
            failure_reason: self.failure_reason,
            on_demand_available: self.on_demand_available,
            last_preempted_at: self.last_preempted_at,
        })
    }
}
