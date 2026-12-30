pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateSandboxRequest {
    /// The sandbox's name: lowercase letters, digits and hyphens, starting and ending with a letter or digit, at most 32 characters, and not `builds`, `capacity-reservation`, `environment-variables`, `gpu-prices`, `gpus`, `metrics`, `quota`, `secrets`, `signing-key`, `snapshots`, `volumes`. Unique among your creating, active and stopping sandboxes, and usable in place of the id in a sandbox's path. Leave it out to auto-generate a unique name (`sbx-<12 hex chars>`); omitting `name` requires an `Idempotency-Key` header so retries stay safe.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The image reference to run.
    #[serde(default)]
    pub image: String,
    /// A GPU model and a GPU count per instance, `<gpu model>:<count>` such as `h100:1`. The count is 1 to 99; `GET /sandboxes/gpus` lists the GPU models. Leave it out for a sandbox with no GPU, which is priced on its `resources.cpu` and `resources.memory_gb`. Without `gpu`, the create answers 400 for `replicas` above 1, `secrets`, an `env` reference to a Secret, a port's `health`, and an `egress` other than `{"mode": "all"}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu: Option<String>,
    /// How many instances, at most your workspace's sandbox quota. Without `gpu`, 1.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replicas: Option<i64>,
    /// CPU, memory, scratch disk and shared memory per instance. Without `gpu`, `cpu` and `memory_gb` are one of the sizes 1 core and 2 GB, 2 cores and 4 GB, 4 cores and 8 GB, 8 cores and 16 GB, 16 cores and 32 GB: one left out takes the size the other names, and both left out the smallest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resources: Option<SandboxResources>,
    /// What runs in place of the image's entrypoint; at most 16384 bytes written as JSON. Absent runs the image's `ENTRYPOINT`/`CMD`. The main process's stdin stays open, as under `docker run -i`, so a shell or an interpreter waits for input. The sandbox ends when the main process exits unless `restart` restarts it; set `idle` for a sandbox with no main process.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<Vec<String>>,
    /// Run no main process: the sandbox starts with nothing running and stays up for sessions until you stop it, its end time passes or it is inactive for `stop_after_inactive_seconds`. Not with `command`; `restart` has no effect. The image's entrypoint is not run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle: Option<bool>,
    /// When the command is restarted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restart: Option<SandboxRestartPolicy>,
    /// Environment variables for every instance, by name. Each value is a string, or `{"ref": NAME}` naming a saved workspace environment variable, Config or Secret, whose value each instance reads when it starts; at most 128 references. At most 32768 bytes written as JSON, no empty key or key containing `=`, and no key starting `SANDBOX_`, which the sandbox reserves. A reference's key also follows the variable name rule and is not one of the names `secrets` lists. Without `gpu`, a reference names a Config, not a Secret. Answers return the keys only, as `env_keys`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env: Option<HashMap<String, CreateSandboxRequestEnvValue>>,
    /// The sandbox's end time, as seconds from create, 120 to 31,536,000 (365 days). Every instance stops at the end time, and the charge ends there. Change it while the sandbox runs with `PATCH /v3/sandboxes/{sandbox}`. Leave it out for no end time: the sandbox runs until you stop it, its command exits or its wallet cannot pay. Ignored for a sandbox your workspace's capacity reservation covers (its `billing_mode` is `capacity_reservation`). For a sandbox that can be paused, `ttl_ends_at` is the end of its current run: null while it is paused, and set by a resume to the resume plus the ttl last set: `ttl_seconds` from the create, or the time from a `PATCH` of `ttl_ends_at` to the end it set, moving a few seconds later once the platform records the resume. After a resume by a request to the sandbox's `url` or a session, the new end shows within about a minute. Lists show `ttl_ends_at` null for such a sandbox; read the sandbox to see its end. It stops after `ttl_ends_at`, normally within about 2 minutes, and the time past the end is never charged. A `PATCH` of `ttl_ends_at` answers HTTP 400 `FAILED_PRECONDITION` while the sandbox is paused, while a pause or a resume is in progress, and once `ttl_ends_at` has passed; after a resume it applies to the new run, and `null` clears the end time until a later `PATCH` sets one. A pause asked before `ttl_ends_at` that the platform has not taken by then lets the sandbox run past its end, uncharged, for at most 70 minutes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl_seconds: Option<i64>,
    /// Stop the sandbox, with `end_reason` `inactive`, once it has had no activity for this many seconds, 120 to 31,536,000. Activity is a request to its `url` or `internet_url`, until its response ends, and an exec or shell session, from its start until its process exits. The sandbox's command, a process left running after its session ends, a port-forward, an attach, a request refused because its endpoint token is missing or invalid, and a request answered 503 before the server first serves are not activity. The count starts when each instance starts, so set a value longer than your server takes to start serving. With `auth` `none`, a request from any caller counts, so any caller can keep the sandbox running until you stop it or its end time passes. With more than one replica, the instances stop together once every one is inactive. The stop can land a minute or so after the limit. Leave it out for no limit. Inactivity does not count while an instance is paused, while its pause is asked for and not yet taken (for at most 70 minutes after the ask), or while its resume has not been carried out, and counts from the resume again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stop_after_inactive_seconds: Option<i64>,
    /// The port to serve at the sandbox's `url`; at most 1. With `ports`, `name` never contains `--`. A recreate under the same `name` on another GPU model or in another pricing class can get a new `url`. Endpoint tokens minted for the sandbox name keep working.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ports: Option<Vec<SandboxPort>>,
    /// The names of workspace secrets every instance receives, each as an environment variable of its own name; at most 15, counting the Secrets `env` references. `GET /sandboxes/environment-variables` lists the names your workspace holds. Deprecated: name each one in `env` as `{"NAME": {"ref": "NAME"}}`. Not available to a sandbox with no `gpu`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secrets: Option<Vec<String>>,
    /// Where every instance may connect: `{"mode": "all"}`, the default, or another `mode`, or the hosts and IP ranges listed. Beyond what the sandbox needs to run, no form reaches a private, loopback or link-local address. Without `gpu`, only `{"mode": "all"}`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub egress: Option<SandboxEgress>,
    /// Run on spot capacity, at the GPU model's spot price: send `{}` (or `{"region": "global"}`) for automatic placement, which can choose any listed region, including outside the United States, or set `spot.region` to require a specific listed region. Hedra can reclaim a spot GPU at any moment, which ends the instance on it, and its disk with it; the charge ends at that moment. A spot sandbox is placed only on spot capacity and is charged only the spot price. A spot GPU can include fewer CPU cores; see `resources.cpu`. While no spot GPU is free it waits, `starting`, while a spot machine is launched for it, for up to the pool's scheduling limit (15 minutes unless the pool sets another), and fails `no_capacity` when that limit passes or as soon as no machine that could hold it can be launched. `GET /sandboxes/gpus` lists the GPU models offered as spot, as each one's `spot`. Omit `spot` to use your workspace's non-spot capacity. A spot sandbox is always `lease`, paid from the API wallet, even where your workspace's capacity reservation covers its GPU model. Spot is not yet available to every workspace; where it is not, a create with `spot` is refused on `spot`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spot: Option<SandboxSpot>,
}

impl CreateSandboxRequest {
    pub fn builder() -> CreateSandboxRequestBuilder {
        <CreateSandboxRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSandboxRequestBuilder {
    name: Option<String>,
    image: Option<String>,
    gpu: Option<String>,
    replicas: Option<i64>,
    resources: Option<SandboxResources>,
    command: Option<Vec<String>>,
    idle: Option<bool>,
    restart: Option<SandboxRestartPolicy>,
    env: Option<HashMap<String, CreateSandboxRequestEnvValue>>,
    ttl_seconds: Option<i64>,
    stop_after_inactive_seconds: Option<i64>,
    ports: Option<Vec<SandboxPort>>,
    secrets: Option<Vec<String>>,
    egress: Option<SandboxEgress>,
    spot: Option<SandboxSpot>,
}

impl CreateSandboxRequestBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn image(mut self, value: impl Into<String>) -> Self {
        self.image = Some(value.into());
        self
    }

    pub fn gpu(mut self, value: impl Into<String>) -> Self {
        self.gpu = Some(value.into());
        self
    }

    pub fn replicas(mut self, value: i64) -> Self {
        self.replicas = Some(value);
        self
    }

    pub fn resources(mut self, value: SandboxResources) -> Self {
        self.resources = Some(value);
        self
    }

    pub fn command(mut self, value: Vec<String>) -> Self {
        self.command = Some(value);
        self
    }

    pub fn idle(mut self, value: bool) -> Self {
        self.idle = Some(value);
        self
    }

    pub fn restart(mut self, value: SandboxRestartPolicy) -> Self {
        self.restart = Some(value);
        self
    }

    pub fn env(mut self, value: HashMap<String, CreateSandboxRequestEnvValue>) -> Self {
        self.env = Some(value);
        self
    }

    pub fn ttl_seconds(mut self, value: i64) -> Self {
        self.ttl_seconds = Some(value);
        self
    }

    pub fn stop_after_inactive_seconds(mut self, value: i64) -> Self {
        self.stop_after_inactive_seconds = Some(value);
        self
    }

    pub fn ports(mut self, value: Vec<SandboxPort>) -> Self {
        self.ports = Some(value);
        self
    }

    pub fn secrets(mut self, value: Vec<String>) -> Self {
        self.secrets = Some(value);
        self
    }

    pub fn egress(mut self, value: SandboxEgress) -> Self {
        self.egress = Some(value);
        self
    }

    pub fn spot(mut self, value: SandboxSpot) -> Self {
        self.spot = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateSandboxRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`image`](CreateSandboxRequestBuilder::image)
    pub fn build(self) -> Result<CreateSandboxRequest, BuildError> {
        Ok(CreateSandboxRequest {
            name: self.name,
            image: self.image.ok_or_else(|| BuildError::missing_field("image"))?,
            gpu: self.gpu,
            replicas: self.replicas,
            resources: self.resources,
            command: self.command,
            idle: self.idle,
            restart: self.restart,
            env: self.env,
            ttl_seconds: self.ttl_seconds,
            stop_after_inactive_seconds: self.stop_after_inactive_seconds,
            ports: self.ports,
            secrets: self.secrets,
            egress: self.egress,
            spot: self.spot,
        })
    }
}

