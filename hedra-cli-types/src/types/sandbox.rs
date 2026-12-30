pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One sandbox, with a GPU or without.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Sandbox {
    /// The sandbox's id (`sandbox_<uuid>`).
    #[serde(default)]
    pub id: String,
    /// The sandbox's name, as created.
    #[serde(default)]
    pub name: String,
    /// The request's `gpu`; null for a sandbox with no GPU.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu: Option<String>,
    /// The `gpu`'s GPU model; null for a sandbox with no GPU.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu_model: Option<String>,
    /// How many instances.
    #[serde(default)]
    pub replicas: i64,
    pub status: SandboxStatus,
    /// True when every instance of the sandbox reads `paused`, false when at least one does not, and null where the answer has no instances (lists and the create answer).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paused: Option<bool>,
    /// How the sandbox is paid for: `lease` from the API wallet, or `capacity_reservation` by the workspace's capacity reservation. Fixed when the sandbox is created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_mode: Option<SandboxBillingMode>,
    /// Why the sandbox ended. On an `active` sandbox, set only while its last lease is refused for funds (`unpaid`). `preempted`: Hedra reclaimed a spot sandbox's GPU.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_reason: Option<SandboxEndReason>,
    /// Display explanation of `end_reason`, when available; null otherwise. For `instance_failed` it is built from the instances' explanations, so it is null on the list and the create answer, which answer without `instances`. Wording may change. Use the reason code for programmatic decisions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_message: Option<String>,
    /// On a spot sandbox with an instance that failed `no_capacity`: whether on-demand capacity had room for it when this was read, so a create without `spot` may start, at the on-demand price. `false` may also mean that on-demand capacity could not be read. Null otherwise, on the list and the create answer, or when a capacity reservation covers the retry, its coverage could not be read, or your workspace's pricing class is not `on_demand`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_demand_available: Option<bool>,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    /// Who created the sandbox: you, another member of your workspace, or its service key. Set on every answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<SandboxCreator>,
    /// Who stopped the sandbox when `end_reason` is `caller_stopped`: you, another member of your workspace, or its service key. Null for every other `end_reason`, and for a sandbox stopped before Hedra recorded who stopped it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stopped_by: Option<SandboxCreator>,
    /// The earliest `started_at` of its instances; null on the list and before any instance starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub started_at: Option<DateTime<FixedOffset>>,
    /// When the last instance stopped; null until then.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub ended_at: Option<DateTime<FixedOffset>>,
    /// When the sandbox stops: `created_at` plus `ttl_seconds`, or the time last set with `PATCH /v3/sandboxes/{sandbox}`; null for no end time or when `billing_mode` is `capacity_reservation`. For a sandbox that can be paused, `ttl_ends_at` is the end of its current run: null while it is paused, and set by a resume to the resume plus the ttl last set: `ttl_seconds` from the create, or the time from a `PATCH` of `ttl_ends_at` to the end it set, moving a few seconds later once the platform records the resume. After a resume by a request to the sandbox's `url` or a session, the new end shows within about a minute. Lists show `ttl_ends_at` null for such a sandbox; read the sandbox to see its end. It stops after `ttl_ends_at`, normally within about 2 minutes, and the time past the end is never charged. A `PATCH` of `ttl_ends_at` answers HTTP 400 `FAILED_PRECONDITION` while the sandbox is paused, while a pause or a resume is in progress, and once `ttl_ends_at` has passed; after a resume it applies to the new run, and `null` clears the end time until a later `PATCH` sets one. A pause asked before `ttl_ends_at` that the platform has not taken by then lets the sandbox run past its end, uncharged, for at most 70 minutes.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub ttl_ends_at: Option<DateTime<FixedOffset>>,
    /// The keys of `env`, never its values.
    #[serde(default)]
    pub env_keys: Vec<String>,
    /// The image the sandbox runs, as created. Set wherever `instances` is and the sandbox has an instance; null on the list, on the create answer, while it has none, and once the owner has created a later sandbox of its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// The `command` the sandbox runs, as created and returned as given, so a secret belongs in `env` rather than here; null when `image` is, when the image's own `ENTRYPOINT`/`CMD` runs, and for an `idle` sandbox. Every member of the workspace reads it, so a secret in it is a secret shared with the workspace.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<Vec<String>>,
    /// One entry per replica; null on the list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instances: Option<Vec<SandboxInstance>>,
    /// The address of the port in `ports`, the same for every replica. `url` can be an address on its compute pool's private Gateway that no client on the public internet reaches: always when `internet_url` is set, and on some compute pools when `internet_url` is null, such as the pool that runs sandboxes with no `gpu`. Send requests to `internet_url` when it is set; when it is null, `url` is the port's only address. With `auth` `token`, each request also carries a token from `POST /sandboxes/{sandbox}/endpoint-token`. Set wherever `instances` is; null on the list, for a sandbox created without `ports`, while its compute pool serves no address, and after any later create of the same sandbox name in the same workspace by the same owner, including a failed create. Recreates with `ports` in that scope keep the routed URL while the compute pool's gateway host stays the same. An earlier endpoint token or `browser_url` still reaches the replacement until its original `expires_at` or signing-key rotation. Stopping, recreating or changing the image does not revoke the endpoint token; another sandbox name isolates the replacement without revoking the earlier endpoint token.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The address of the port in `ports` from the public internet, beside `url`; the port's `auth` applies to both, and the same token works on both. Send requests here when it is set. Null wherever `url` is null, for a sandbox created while its environment served no public addresses, and while its compute pool serves none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub internet_url: Option<String>,
    /// The region selected at booking for regional B300 Spot, including automatic placement. A selection does not guarantee the sandbox has started.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placement_region: Option<String>,
    /// The request's `spot`, set for a sandbox on spot capacity, which is charged the spot price. Null for a sandbox created without `spot`. Spot is not yet available to every workspace.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spot: Option<SandboxSpot>,
    #[serde(default)]
    pub billing: SandboxBillingSummary,
}

impl Sandbox {
    pub fn builder() -> SandboxBuilder {
        <SandboxBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SandboxBuilder {
    id: Option<String>,
    name: Option<String>,
    gpu: Option<String>,
    gpu_model: Option<String>,
    replicas: Option<i64>,
    status: Option<SandboxStatus>,
    paused: Option<bool>,
    billing_mode: Option<SandboxBillingMode>,
    end_reason: Option<SandboxEndReason>,
    end_message: Option<String>,
    on_demand_available: Option<bool>,
    created_at: Option<DateTime<FixedOffset>>,
    created_by: Option<SandboxCreator>,
    stopped_by: Option<SandboxCreator>,
    started_at: Option<DateTime<FixedOffset>>,
    ended_at: Option<DateTime<FixedOffset>>,
    ttl_ends_at: Option<DateTime<FixedOffset>>,
    env_keys: Option<Vec<String>>,
    image: Option<String>,
    command: Option<Vec<String>>,
    instances: Option<Vec<SandboxInstance>>,
    url: Option<String>,
    internet_url: Option<String>,
    placement_region: Option<String>,
    spot: Option<SandboxSpot>,
    billing: Option<SandboxBillingSummary>,
}

impl SandboxBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn gpu(mut self, value: impl Into<String>) -> Self {
        self.gpu = Some(value.into());
        self
    }

    pub fn gpu_model(mut self, value: impl Into<String>) -> Self {
        self.gpu_model = Some(value.into());
        self
    }

    pub fn replicas(mut self, value: i64) -> Self {
        self.replicas = Some(value);
        self
    }

    pub fn status(mut self, value: SandboxStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn paused(mut self, value: bool) -> Self {
        self.paused = Some(value);
        self
    }

    pub fn billing_mode(mut self, value: SandboxBillingMode) -> Self {
        self.billing_mode = Some(value);
        self
    }

    pub fn end_reason(mut self, value: SandboxEndReason) -> Self {
        self.end_reason = Some(value);
        self
    }

    pub fn end_message(mut self, value: impl Into<String>) -> Self {
        self.end_message = Some(value.into());
        self
    }

    pub fn on_demand_available(mut self, value: bool) -> Self {
        self.on_demand_available = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn created_by(mut self, value: SandboxCreator) -> Self {
        self.created_by = Some(value);
        self
    }

    pub fn stopped_by(mut self, value: SandboxCreator) -> Self {
        self.stopped_by = Some(value);
        self
    }

    pub fn started_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.started_at = Some(value);
        self
    }

    pub fn ended_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.ended_at = Some(value);
        self
    }

    pub fn ttl_ends_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.ttl_ends_at = Some(value);
        self
    }

    pub fn env_keys(mut self, value: Vec<String>) -> Self {
        self.env_keys = Some(value);
        self
    }

    pub fn image(mut self, value: impl Into<String>) -> Self {
        self.image = Some(value.into());
        self
    }

    pub fn command(mut self, value: Vec<String>) -> Self {
        self.command = Some(value);
        self
    }

    pub fn instances(mut self, value: Vec<SandboxInstance>) -> Self {
        self.instances = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn internet_url(mut self, value: impl Into<String>) -> Self {
        self.internet_url = Some(value.into());
        self
    }

    pub fn placement_region(mut self, value: impl Into<String>) -> Self {
        self.placement_region = Some(value.into());
        self
    }

    pub fn spot(mut self, value: SandboxSpot) -> Self {
        self.spot = Some(value);
        self
    }

    pub fn billing(mut self, value: SandboxBillingSummary) -> Self {
        self.billing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Sandbox`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](SandboxBuilder::id)
    /// - [`name`](SandboxBuilder::name)
    /// - [`replicas`](SandboxBuilder::replicas)
    /// - [`status`](SandboxBuilder::status)
    /// - [`created_at`](SandboxBuilder::created_at)
    /// - [`env_keys`](SandboxBuilder::env_keys)
    /// - [`billing`](SandboxBuilder::billing)
    pub fn build(self) -> Result<Sandbox, BuildError> {
        Ok(Sandbox {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            gpu: self.gpu,
            gpu_model: self.gpu_model,
            replicas: self.replicas.ok_or_else(|| BuildError::missing_field("replicas"))?,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            paused: self.paused,
            billing_mode: self.billing_mode,
            end_reason: self.end_reason,
            end_message: self.end_message,
            on_demand_available: self.on_demand_available,
            created_at: self.created_at.ok_or_else(|| BuildError::missing_field("created_at"))?,
            created_by: self.created_by,
            stopped_by: self.stopped_by,
            started_at: self.started_at,
            ended_at: self.ended_at,
            ttl_ends_at: self.ttl_ends_at,
            env_keys: self.env_keys.ok_or_else(|| BuildError::missing_field("env_keys"))?,
            image: self.image,
            command: self.command,
            instances: self.instances,
            url: self.url,
            internet_url: self.internet_url,
            placement_region: self.placement_region,
            spot: self.spot,
            billing: self.billing.ok_or_else(|| BuildError::missing_field("billing"))?,
        })
    }
}
