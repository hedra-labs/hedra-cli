use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub mod secrets;
pub use secrets::SecretsClient;
pub mod env;
pub use env::EnvClient;
pub struct SandboxClient {
    pub http_client: HttpClient,
    pub secrets: SecretsClient,
    pub env: EnvClient,
}

impl SandboxClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            secrets: SecretsClient::new(config.clone())?,
            env: EnvClient::new(config.clone())?,
        })
    }

    /// Every GPU model with a list price, each with one offer per pricing
    /// class, `on_demand` and `spot` only, at list price before any workspace
    /// discount, then the preview models, which have no price and cannot be created yet. Needs no
    /// credentials. `GET /sandboxes/gpus` answers your workspace's own prices and
    /// the GPUs free right now. 404 when sandboxes are not available.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client.sandbox.gpu_prices(None).await;
    /// }
    /// ```
    pub async fn gpu_prices(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<SandboxGpuPriceListResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(Method::GET, "sandboxes/gpu-prices", None, None, options)
            .await
    }

    /// Every GPU model your workspace can run, at its price after your
    /// discount. With self-serve enabled, the first list initializes your sandbox
    /// account without starting a sandbox or charging for GPU usage. Setup can
    /// return a retryable 503; a later list retries unfinished setup. 404 when
    /// sandboxes are disabled or your workspace is ineligible.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client.sandbox.gpus(None).await;
    /// }
    /// ```
    pub async fn gpus(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<SandboxGpuListResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(Method::GET, "sandboxes/gpus", None, None, options)
            .await
    }

    /// How many more GPUs your workspace's sandboxes can hold under its GPU
    /// quota. With self-serve enabled, the first read initializes your sandbox
    /// account, as the GPU list does. 404 when sandboxes are disabled or your
    /// workspace is ineligible.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client.sandbox.quota(None).await;
    /// }
    /// ```
    pub async fn quota(&self, options: Option<RequestOptions>) -> Result<SandboxQuota, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(Method::GET, "sandboxes/quota", None, None, options)
            .await
    }

    /// Your workspace's capacity reservation: when it ends, whether it is in
    /// force now, and for each GPU model it covers, the GPUs reserved for your
    /// workspace, how many of them are free, and how many your
    /// capacity-reservation sandboxes hold. Needs `sandboxes:read` and no other
    /// scope. 404 "Your workspace has no capacity reservation." when it has none,
    /// including when sandboxes are not available to it. 503 `UNAVAILABLE` when
    /// your reserved GPUs cannot be read right now; retry.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client.sandbox.capacity_reservation(None).await;
    /// }
    /// ```
    pub async fn capacity_reservation(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<SandboxCapacityReservation, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::GET,
                "sandboxes/capacity-reservation",
                None,
                None,
                options,
            )
            .await
    }

    /// Revoke every session JWT and endpoint token of your workspace's
    /// sandboxes, every member's included; mint new ones after it answers.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client.sandbox.rotate_signing_key(None).await;
    /// }
    /// ```
    pub async fn rotate_signing_key(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<SandboxSigningKeyRotation, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                "sandboxes/signing-key/rotate",
                None,
                None,
                options,
            )
            .await
    }

    /// Every sandbox in your workspace, whoever created it, or with
    /// `members=false` only yours, each with its `created_by`, newest first,
    /// without `instances` and `started_at`: the creating, active and stopping
    /// ones, or every one with `all=true`. A cursor resumes only under the
    /// `name`, `all` and `members` filters it was issued with.
    ///
    /// # Arguments
    ///
    /// * `limit` - Maximum items per page.
    /// * `cursor` - Opaque cursor from the previous page's `next_cursor`; omit for the first page.
    /// * `name` - Only sandboxes with exactly this name. A name is unique among one creator's creating, active and stopping sandboxes, so without `all=true` the page holds at most one per creator.
    /// * `all` - With `true`, sandboxes in every status; with `false`, the default, only creating, active and stopping sandboxes.
    /// * `members` - With `true`, the default, every sandbox in your workspace, whoever created it; with `false`, only the sandboxes you created. Any member of the workspace may pass either.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client
    ///         .sandbox
    ///         .ls(
    ///             &SandboxLsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn ls(
        &self,
        request: &SandboxLsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<SandboxListResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::GET,
                "sandboxes",
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .serialize("cursor", request.cursor.clone())
                    .serialize("name", request.name.clone())
                    .bool("all", request.all.clone())
                    .bool("members", request.members.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Start one instance per replica. A `lease` sandbox pays its first lease
    /// from the API wallet before any instance is created, and runs until you
    /// stop it, its command exits, the wallet cannot pay a lease, or its end
    /// time passes, which `ttl_seconds` sets and `PATCH /v3/sandboxes/{sandbox}`
    /// moves. A `capacity_reservation` sandbox pays no lease and ignores
    /// `ttl_seconds`: it runs until you stop it with
    /// `POST /v3/sandboxes/{sandbox}/stop`, its command exits, or the
    /// workspace's capacity reservation ends. 404 while sandboxes are not
    /// enabled for your workspace.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client
    ///         .sandbox
    ///         .create(
    ///             &CreateSandboxRequest {
    ///                 image: "image".to_string(),
    ///                 name: None,
    ///                 gpu: None,
    ///                 replicas: None,
    ///                 resources: None,
    ///                 command: None,
    ///                 idle: None,
    ///                 restart: None,
    ///                 env: None,
    ///                 ttl_seconds: None,
    ///                 stop_after_inactive_seconds: None,
    ///                 ports: None,
    ///                 secrets: None,
    ///                 egress: None,
    ///                 spot: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateSandboxRequest,
        options: Option<RequestOptions>,
    ) -> Result<Sandbox, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                "sandboxes",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// One sandbox in your workspace, whoever created it, with its instances
    /// and its charge so far.
    ///
    /// # Arguments
    ///
    /// * `sandbox` - The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id.
    /// * `wait_seconds` - Optional long-poll duration in seconds (0 to 30) to wait for a starting sandbox to transition before answering.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client
    ///         .sandbox
    ///         .get(
    ///             &"sandbox".to_string(),
    ///             &GetQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        sandbox: &str,
        request: &GetQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<Sandbox, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::GET,
                &format!("sandboxes/{}", sandbox),
                None,
                QueryBuilder::new()
                    .serialize("wait_seconds", request.wait_seconds.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Move a `creating` or `active` `lease` sandbox's end time earlier or later, or remove it with `null`.
    /// A new end time must be later than now and at most 365 days ahead.
    /// A sandbox that can be paused accepts any time after now (earlier or later).
    /// For a sandbox that cannot be paused, it can equal the current paid lease
    /// end, and an earlier time inside that lease returns HTTP 400
    /// `INVALID_ARGUMENT` with the minimum timestamp.
    /// A `capacity_reservation` sandbox answers HTTP 400 `FAILED_PRECONDITION`
    /// for either operation; stop it with `POST /v3/sandboxes/{sandbox}/stop`.
    /// The sandbox stops within about twenty minutes after `ttl_ends_at`. A
    /// sandbox that can be paused stops about 2 minutes after its end instead,
    /// and the time past the end is never charged. For such a sandbox, this
    /// answers HTTP 400 `FAILED_PRECONDITION` while it is paused or a pause or a
    /// resume is in progress, and once its `ttl_ends_at` has passed. A resume
    /// sets its `ttl_ends_at` to the resume plus the ttl last set (`ttl_seconds`
    /// from the create, or the time from a `PATCH` of `ttl_ends_at` to the end it
    /// set). `null` clears the end time until a later
    /// `PATCH` sets one. Endpoint
    /// tokens keep working: each lasts 30 days whatever the end time. Any
    /// sandbox in your workspace, whoever created it.
    ///
    /// # Arguments
    ///
    /// * `sandbox` - The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client
    ///         .sandbox
    ///         .update(
    ///             &"sandbox".to_string(),
    ///             &UpdateSandboxRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        sandbox: &str,
        request: &UpdateSandboxRequest,
        options: Option<RequestOptions>,
    ) -> Result<Sandbox, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("sandboxes/{}", sandbox),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Stop every instance. Answers the sandbox, also when it is already
    /// stopping, ended or failed; settlement refunds the unused part of its
    /// lease once every instance has stopped. Any sandbox in your workspace,
    /// whoever created it.
    ///
    /// # Arguments
    ///
    /// * `sandbox` - The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client.sandbox.stop(&"sandbox".to_string(), None).await;
    /// }
    /// ```
    pub async fn stop(
        &self,
        sandbox: &str,
        options: Option<RequestOptions>,
    ) -> Result<Sandbox, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!("sandboxes/{}/stop", sandbox),
                None,
                None,
                options,
            )
            .await
    }

    /// Restart one running replica's instance in place: its command starts
    /// again in a new container, which prefers the machine it ran on; when that
    /// machine is full it waits for capacity, and can fail `no_capacity`. For
    /// billing mode `lease`, the time until the new container runs is billed,
    /// and the sandbox keeps its lease and its `ttl_seconds`. For billing mode
    /// `capacity_reservation`, usage charges stay zero and the sandbox keeps
    /// its capacity reservation deadline. The other replicas keep running.
    /// Answers the sandbox; read it again to follow the restart, during which the
    /// replica's `restarting` is true. Restarting a replica that is already
    /// restarting changes nothing. Any sandbox in your workspace, whoever created
    /// it.
    ///
    /// # Arguments
    ///
    /// * `sandbox` - The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id.
    /// * `replica` - The instance's replica number, from 0.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client
    ///         .sandbox
    ///         .restart(
    ///             &"sandbox".to_string(),
    ///             &RestartQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn restart(
        &self,
        sandbox: &str,
        request: &RestartQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<Sandbox, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!("sandboxes/{}/restart", sandbox),
                None,
                QueryBuilder::new()
                    .int("replica", request.replica.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Pause one running replica of a sandbox with no GPU: its memory, its
    /// disk and its processes are kept. Its instance's `pause_requested_at` is
    /// set from this answer until the pause ends, and `paused` reads `true`
    /// once the platform takes the pause, normally within seconds of this
    /// answer. While paused, its compute is not billed and its disk is, at the
    /// paused rate `billing.usd_per_hour` shows, and neither its end time nor
    /// its `stop_after_inactive_seconds` counts, from this pause to its resume;
    /// `ttl_ends_at` reads null while it is paused, and a resume sets it to the
    /// resume plus the ttl last set (`ttl_seconds` from the create, or the time
    /// from a `PATCH` of `ttl_ends_at` to the end it set).
    /// A pause the platform does not take is
    /// abandoned after at most 70 minutes; the sandbox runs meanwhile, billed
    /// as running up to its `ttl_ends_at` and not past it, and its end time
    /// stays where it was. Only a sandbox created while pause was available
    /// can be paused; one created without pause support, and one whose `ttl_ends_at` has passed, answer HTTP 400 `FAILED_PRECONDITION`.
    /// `POST /v3/sandboxes/{sandbox}/resume` resumes it; so does a
    /// request to its `url` and a session with `sandbox:write` or
    /// `sandbox:exec`, which a session request without `scopes` mints for a
    /// key holding `sandboxes:write` or `sandboxes:exec`, so a client built
    /// before `scopes` existed resumes a paused sandbox when it reads its logs.
    /// `GET .../logs` and a session with `sandbox:read` alone do not resume
    /// it. A paused sandbox still stops at its lease's end if the wallet cannot
    /// pay one lease at the compute rate, and stops when you stop it. A
    /// workspace may pause 25 sandboxes at once and then one every 7.2 seconds;
    /// past that the pause answers HTTP 429 with `Retry-After`. A sandbox with
    /// a GPU cannot be paused; stop it instead. Pausing a replica whose pause
    /// is already asked for changes nothing. Any sandbox in your workspace,
    /// whoever created it.
    ///
    /// # Arguments
    ///
    /// * `sandbox` - The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id.
    /// * `replica` - The instance's replica number, from 0.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client
    ///         .sandbox
    ///         .pause(
    ///             &"sandbox".to_string(),
    ///             &PauseQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn pause(
        &self,
        sandbox: &str,
        request: &PauseQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<Sandbox, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!("sandboxes/{}/pause", sandbox),
                None,
                QueryBuilder::new()
                    .int("replica", request.replica.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Resume one paused replica where it was paused, or end a pause not yet
    /// taken. Available whenever the sandbox is, even while pause is not. After
    /// a pause the platform took, `ttl_ends_at` becomes the resume plus the ttl
    /// last set (`ttl_seconds` from the create, or the time from a `PATCH` of
    /// `ttl_ends_at` to the end it set), moving a few
    /// seconds later once the platform records the guest's resume; after a pause
    /// it did not take, the end time is where it was. The clock inside the
    /// sandbox may be behind until it resyncs. When temporarily unavailable,
    /// the resume answers HTTP 503; send it again after `Retry-After`. Resuming
    /// a replica that is not paused changes nothing. Any sandbox in your
    /// workspace, whoever created it.
    ///
    /// # Arguments
    ///
    /// * `sandbox` - The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id.
    /// * `replica` - The instance's replica number, from 0.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client
    ///         .sandbox
    ///         .resume(
    ///             &"sandbox".to_string(),
    ///             &ResumeQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn resume(
        &self,
        sandbox: &str,
        request: &ResumeQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<Sandbox, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!("sandboxes/{}/resume", sandbox),
                None,
                QueryBuilder::new()
                    .int("replica", request.replica.clone())
                    .build(),
                options,
            )
            .await
    }

    /// The newest log output of one instance, and whether older output was
    /// cut. The instance is `replica`'s running one, else the one that ended
    /// last.
    ///
    /// # Arguments
    ///
    /// * `sandbox` - The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id.
    /// * `replica` - The instance's replica number, from 0.
    /// * `since` - Only output written at or after this instant: an RFC 3339 timestamp with an offset and up to nanoseconds, such as `2026-11-02T18:32:30.123456789Z`. It is rounded up to a whole microsecond.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client
    ///         .sandbox
    ///         .saved_logs(
    ///             &"sandbox".to_string(),
    ///             &SavedLogsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn saved_logs(
        &self,
        sandbox: &str,
        request: &SavedLogsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<SandboxLogs, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::GET,
                &format!("sandboxes/{}/logs", sandbox),
                None,
                QueryBuilder::new()
                    .int("replica", request.replica.clone())
                    .serialize("since", request.since.clone())
                    .build(),
                options,
            )
            .await
    }

    /// The lifecycle events of one instance: `replica`'s running one, else
    /// the one that ended last.
    ///
    /// # Arguments
    ///
    /// * `sandbox` - The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id.
    /// * `replica` - The instance's replica number, from 0.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client
    ///         .sandbox
    ///         .events(
    ///             &"sandbox".to_string(),
    ///             &EventsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn events(
        &self,
        sandbox: &str,
        request: &EventsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<SandboxEventListResponse, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::GET,
                &format!("sandboxes/{}/events", sandbox),
                None,
                QueryBuilder::new()
                    .int("replica", request.replica.clone())
                    .build(),
                options,
            )
            .await
    }

    /// A short-lived session JWT for one instance of an `active` sandbox, to open `Logs` streams on the broker at `broker_url`; `PortForward` too when the key holds `sandboxes:write`, and `Exec` and `Invoke` when it holds `sandboxes:exec`. Pass `scopes` to mint fewer. A session that can open `PortForward`, `Exec` or `Invoke` resumes a paused sandbox; one with `sandbox:read` alone does not. A client built before the session request's `scopes` sends none, so it is minted every scope the key holds and resumes a paused sandbox when it reads its logs with a key holding `sandboxes:write` or `sandboxes:exec`. Mint a new one for each stream opened after `expires_at`.
    ///
    /// # Arguments
    ///
    /// * `sandbox` - The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id.
    /// * `replica` - The instance's replica number, from 0.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client
    ///         .sandbox
    ///         .session(
    ///             &"sandbox".to_string(),
    ///             &SessionRequest {
    ///                 body: Some(CreateSandboxSessionRequest {
    ///                     ..Default::default()
    ///                 }),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn session(
        &self,
        sandbox: &str,
        request: &SessionRequest,
        options: Option<RequestOptions>,
    ) -> Result<SandboxSession, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!("sandboxes/{}/session", sandbox),
                Some(serde_json::to_value(&request.body).map_err(ApiError::Serialization)?),
                QueryBuilder::new()
                    .int("replica", request.replica.clone())
                    .build(),
                options,
            )
            .await
    }

    /// A token for the `url` of an `active` sandbox created with `ports`, sent
    /// as `Authorization: Bearer`, and `browser_url`, the link that opens `url`
    /// in a browser, and for a sandbox with an `internet_url`, that address and
    /// its browser link too. All work for every replica and later sandboxes of the same
    /// sandbox name in the same workspace by the same owner until the original
    /// `expires_at`, 30 days after the mint whatever the sandbox's end time.
    /// Rotating the signing key revokes them; stopping, recreating or changing
    /// the image does not. Another sandbox name isolates the replacement without
    /// revoking the earlier endpoint token.
    /// A port created with `auth` `token` requires the token, as does every port
    /// created before `auth` existed; recreate the sandbox to choose `auth`. A
    /// port with `auth` `none` needs neither the token nor `browser_url`: clients
    /// and browsers reach it at `url`.
    ///
    /// # Arguments
    ///
    /// * `sandbox` - The sandbox's id (`sandbox_<uuid>`), which names any sandbox in your workspace, or its name: your creating, active or stopping sandbox of that name, else your newest. A name is unique only among one creator's sandboxes, so a teammate's sandbox is named by its id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use hedra_cli_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = HedraCliClient::new(config).expect("Failed to build client");
    ///     client.sandbox.token(&"sandbox".to_string(), None).await;
    /// }
    /// ```
    pub async fn token(
        &self,
        sandbox: &str,
        options: Option<RequestOptions>,
    ) -> Result<SandboxEndpointToken, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::POST,
                &format!("sandboxes/{}/endpoint-token", sandbox),
                None,
                None,
                options,
            )
            .await
    }
}
