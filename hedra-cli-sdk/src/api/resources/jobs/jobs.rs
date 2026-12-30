use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions, SseStream};
use crate::{AsyncPaginator, PaginationResult};
use reqwest::Method;

pub struct JobsClient {
    pub http_client: HttpClient,
}

impl JobsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Every job in your workspace, whoever submitted it, or with
    /// `members=false` only yours, each with its `created_by`, newest first.
    /// Each `POST /v3/chat/completions` request is a job too, whose id is the
    /// completion's `id`. A chat job has no outputs, and it sends no
    /// `job.completed` or `job.failed` webhook. Any member can read a
    /// teammate's job by id, and delete it.
    ///
    /// # Arguments
    ///
    /// * `limit` - Maximum items per page.
    /// * `cursor` - Opaque cursor from the previous page's `next_cursor`; omit for the first page.
    /// * `members` - With `true`, the default, every job in your workspace, whoever submitted it; with `false`, only the jobs you submitted. Any member of the workspace may pass either.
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
    ///         .jobs
    ///         .list(
    ///             &JobsListQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &JobsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<JobListResponse, ApiError> {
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
                "jobs",
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .serialize("cursor", request.cursor.clone())
                    .bool("members", request.members.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn list_paginated(
        &self,
        request: &JobsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AsyncPaginator<serde_json::Value>, ApiError> {
        let http_client = std::sync::Arc::new(self.http_client.clone());
        let base_query_params = QueryBuilder::new()
            .int("limit", request.limit.clone())
            .bool("members", request.members.clone())
            .build();
        let options_clone = options.clone();

        AsyncPaginator::new(
            http_client,
            move |client, cursor_value| {
                let mut query_params: Vec<(String, String)> =
                    base_query_params.clone().unwrap_or_default();
                if let Some(cursor) = cursor_value {
                    // Add cursor parameter based on pagination configuration
                    query_params.push(("cursor".to_string(), cursor));
                }
                let options_for_request = options_clone.clone();

                // Clone captured variables to move into the async block

                Box::pin(async move {
                    let raw_response = client
                        .execute_request_raw::<serde_json::Value>(
                            Method::GET,
                            "jobs",
                            None,
                            Some(query_params),
                            options_for_request,
                        )
                        .await?;
                    let response = raw_response.body;

                    // Extract pagination info from response
                    // Generic field extraction using pagination configuration
                    let items: Vec<serde_json::Value> = response
                        .get("data")
                        .and_then(|v| v.as_array())
                        .map(|arr| arr.clone())
                        .unwrap_or_default();

                    let next_cursor: Option<String> = response
                        .get("next_cursor")
                        .and_then(|v| v.as_str().map(|s| s.to_string()));
                    let has_next_page = next_cursor.is_some();

                    Ok(PaginationResult {
                        items,
                        next_cursor,
                        has_next_page,
                        response: Some(response),
                        status_code: raw_response.status_code,
                        headers: raw_response.headers,
                    })
                })
            },
            None, // Start with no cursor
        )
    }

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
    ///     client.jobs.get(&"job_id".to_string(), None).await;
    /// }
    /// ```
    pub async fn get(
        &self,
        job_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ResultResponse, ApiError> {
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
                &format!("jobs/{}", job_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Delete a finished job's outputs, prompt and logs.
    ///
    /// Afterwards `GET /v3/jobs/{job_id}` reports each output `EXPIRED`, with no
    /// prompt and no logs, and `GET /v3/jobs` still lists the job with its model,
    /// status, `created_at` and cost. An accepted delete also cancels any
    /// undelivered webhook for the job (and its redeliver option), even if a later
    /// purge step returns 503. Another job whose output this job read by
    /// `asset_id` is unchanged. Deleting a job again returns 204. Any member of
    /// the job's workspace can delete it, whoever submitted it; another
    /// member's job outside your credential's workspace returns 404.
    ///
    /// Returns 409 `ALREADY_IN_PROGRESS` while the job, or another job that reads
    /// this job's output or one of its uploaded inputs by `asset_id`, is
    /// `IN_QUEUE` or `IN_PROGRESS`; 400 `INVALID_ARGUMENT` for a voice clone job;
    /// and 503 `UNAVAILABLE` when Hedra could not finish deleting the job. Retry
    /// the request to finish it.
    ///
    /// # Arguments
    ///
    /// * `job_id` - The job's id (`job_<uuid>`).
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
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
    ///     client.jobs.delete(&"job_id".to_string(), None).await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        job_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("jobs/{}", job_id),
                None,
                None,
                options,
            )
            .await
    }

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
    ///         .jobs
    ///         .get_status(
    ///             &"job_id".to_string(),
    ///             &GetStatusQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_status(
        &self,
        job_id: &str,
        request: &GetStatusQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<StatusResponse, ApiError> {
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
                &format!("jobs/{}/status", job_id),
                None,
                QueryBuilder::new()
                    .serialize("logs_after", request.logs_after.clone())
                    .build(),
                options,
            )
            .await
    }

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
    ///         .jobs
    ///         .list_job_logs(
    ///             &"job_id".to_string(),
    ///             &ListJobLogsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_job_logs(
        &self,
        job_id: &str,
        request: &ListJobLogsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<JobLogListResponse, ApiError> {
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
                &format!("jobs/{}/logs", job_id),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .serialize("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    pub async fn list_job_logs_paginated(
        &self,
        job_id: &str,
        request: &ListJobLogsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AsyncPaginator<serde_json::Value>, ApiError> {
        let http_client = std::sync::Arc::new(self.http_client.clone());
        let base_query_params = QueryBuilder::new()
            .int("limit", request.limit.clone())
            .build();
        let options_clone = options.clone();
        let job_id_clone = job_id.to_string();

        AsyncPaginator::new(
            http_client,
            move |client, cursor_value| {
                let mut query_params: Vec<(String, String)> =
                    base_query_params.clone().unwrap_or_default();
                if let Some(cursor) = cursor_value {
                    // Add cursor parameter based on pagination configuration
                    query_params.push(("cursor".to_string(), cursor));
                }
                let options_for_request = options_clone.clone();

                // Clone captured variables to move into the async block
                let job_id_for_async = job_id_clone.clone();

                Box::pin(async move {
                    let raw_response = client
                        .execute_request_raw::<serde_json::Value>(
                            Method::GET,
                            &format!("jobs/{}/logs", job_id_for_async),
                            None,
                            Some(query_params),
                            options_for_request,
                        )
                        .await?;
                    let response = raw_response.body;

                    // Extract pagination info from response
                    // Generic field extraction using pagination configuration
                    let items: Vec<serde_json::Value> = response
                        .get("data")
                        .and_then(|v| v.as_array())
                        .map(|arr| arr.clone())
                        .unwrap_or_default();

                    let next_cursor: Option<String> = response
                        .get("next_cursor")
                        .and_then(|v| v.as_str().map(|s| s.to_string()));
                    let has_next_page = next_cursor.is_some();

                    Ok(PaginationResult {
                        items,
                        next_cursor,
                        has_next_page,
                        response: Some(response),
                        status_code: raw_response.status_code,
                        headers: raw_response.headers,
                    })
                })
            },
            None, // Start with no cursor
        )
    }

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
    ///     client.jobs.stream(&"job_id".to_string(), None).await;
    /// }
    /// ```
    pub async fn stream(
        &self,
        job_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<SseStream<JobsStreamResponse>, ApiError> {
        let options = {
            let mut o = options.unwrap_or_default();
            o.additional_headers
                .entry("X-Hedra-Spec-Version".to_string())
                .or_insert_with(|| "3.29.3".to_string());
            Some(o)
        };
        self.http_client
            .execute_sse_request(
                Method::GET,
                &format!("jobs/{}/stream", job_id),
                None,
                None,
                options,
                Some("[STREAM_DONE]".to_string()),
            )
            .await
    }

    /// Strip background noise from a recording, keeping the speech.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_elevenlabs_audio_isolation(
    ///             &SubmitBodyElevenlabsAudioIsolation {
    ///                 input: InputElevenlabsAudioIsolation {
    ///                     audio: InputElevenlabsAudioIsolationAudio::URL {
    ///                         data: InputElevenlabsAudioIsolationAudioURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_elevenlabs_audio_isolation(
        &self,
        request: &SubmitBodyElevenlabsAudioIsolation,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/elevenlabs-audio-isolation",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_elevenlabs_english_sts_v2(
    ///             &SubmitBodyElevenlabsEnglishStsV2 {
    ///                 input: InputElevenlabsEnglishStsV2 {
    ///                     audio: InputElevenlabsEnglishStsV2Audio::URL {
    ///                         data: InputElevenlabsEnglishStsV2AudioURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     voice_id: "voice_id".to_string(),
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_elevenlabs_english_sts_v2(
        &self,
        request: &SubmitBodyElevenlabsEnglishStsV2,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/elevenlabs-english-sts-v2",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The low-latency voice across 30+ languages, for interactive and high-volume speech.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_elevenlabs_flash_multilingual_v2(
    ///             &SubmitBodyElevenlabsFlashMultilingualV2 {
    ///                 input: InputElevenlabsFlashMultilingualV2 {
    ///                     text: "text".to_string(),
    ///                     voice_id: "voice_id".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_elevenlabs_flash_multilingual_v2(
        &self,
        request: &SubmitBodyElevenlabsFlashMultilingualV2,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/elevenlabs-flash-multilingual-v2",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The low-latency English voice, for interactive speech.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_elevenlabs_flash_v2(
    ///             &SubmitBodyElevenlabsFlashV2 {
    ///                 input: InputElevenlabsFlashV2 {
    ///                     text: "text".to_string(),
    ///                     voice_id: "voice_id".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_elevenlabs_flash_v2(
        &self,
        request: &SubmitBodyElevenlabsFlashV2,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/elevenlabs-flash-v2",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_elevenlabs_multilingual_sts_v2(
    ///             &SubmitBodyElevenlabsMultilingualStsV2 {
    ///                 input: InputElevenlabsMultilingualStsV2 {
    ///                     audio: InputElevenlabsMultilingualStsV2Audio::URL {
    ///                         data: InputElevenlabsMultilingualStsV2AudioURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     voice_id: "voice_id".to_string(),
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_elevenlabs_multilingual_sts_v2(
        &self,
        request: &SubmitBodyElevenlabsMultilingualStsV2,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/elevenlabs-multilingual-sts-v2",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Steady, natural narration across 30+ languages, for finished voiceover.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_elevenlabs_multilingual_v2(
    ///             &SubmitBodyElevenlabsMultilingualV2 {
    ///                 input: InputElevenlabsMultilingualV2 {
    ///                     text: "text".to_string(),
    ///                     voice_id: "voice_id".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_elevenlabs_multilingual_v2(
        &self,
        request: &SubmitBodyElevenlabsMultilingualV2,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/elevenlabs-multilingual-v2",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Full tracks from a written brief, with optional lyrics placed across the length you ask for.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_elevenlabs_music(
    ///             &SubmitBodyElevenlabsMusic {
    ///                 input: InputElevenlabsMusic {
    ///                     prompt: "prompt".to_string(),
    ///                     duration_ms: 1,
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_elevenlabs_music(
        &self,
        request: &SubmitBodyElevenlabsMusic,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/elevenlabs-music",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// One-off sound effects from a written description, loopable on request.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_elevenlabs_sound_effects(
    ///             &SubmitBodyElevenlabsSoundEffects {
    ///                 input: InputElevenlabsSoundEffects {
    ///                     text: "text".to_string(),
    ///                     duration_ms: 1,
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_elevenlabs_sound_effects(
        &self,
        request: &SubmitBodyElevenlabsSoundEffects,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/elevenlabs-sound-effects",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Expressive speech with emotional range and delivery cues.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_elevenlabs_v3(
    ///             &SubmitBodyElevenlabsV3 {
    ///                 input: InputElevenlabsV3 {
    ///                     text: "text".to_string(),
    ///                     voice_id: "voice_id".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_elevenlabs_v3(
        &self,
        request: &SubmitBodyElevenlabsV3,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/elevenlabs-v3",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Speech in 90+ languages with expressive delivery and audio tags.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_elevenlabs_v4(
    ///             &SubmitBodyElevenlabsV4 {
    ///                 input: InputElevenlabsV4 {
    ///                     text: "text".to_string(),
    ///                     voice_id: "voice_id".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_elevenlabs_v4(
        &self,
        request: &SubmitBodyElevenlabsV4,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/elevenlabs-v4",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Use an audio clip to create a new Voice.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_elevenlabs_voice_clone(
    ///             &SubmitBodyElevenlabsVoiceClone {
    ///                 input: InputElevenlabsVoiceClone {
    ///                     audio: InputElevenlabsVoiceCloneAudio::URL {
    ///                         data: InputElevenlabsVoiceCloneAudioURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     name: "name".to_string(),
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_elevenlabs_voice_clone(
        &self,
        request: &SubmitBodyElevenlabsVoiceClone,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/elevenlabs-voice-clone",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Premium color depth and clarity when you want campaign-ready art that feels handcrafted.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux11pro(
    ///             &SubmitBodyFlux11Pro {
    ///                 input: InputFlux11Pro {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputFlux11ProAspectRatio::One1,
    ///                     resolution: InputFlux11ProResolution::FiveHundredFortyP,
    ///                     output_format: None,
    ///                     seed: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux11pro(
        &self,
        request: &SubmitBodyFlux11Pro,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux-11-pro",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The big-canvas choice for ultra-high-res images and flagship visuals.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux11ultra(
    ///             &SubmitBodyFlux11Ultra {
    ///                 input: InputFlux11Ultra {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputFlux11UltraAspectRatio::Sixteen9,
    ///                     resolution: None,
    ///                     output_format: None,
    ///                     seed: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux11ultra(
        &self,
        request: &SubmitBodyFlux11Ultra,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux-11-ultra",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Set a still in motion, with native audio.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux3(
    ///             &SubmitBodyFlux3 {
    ///                 input: InputFlux3 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputFlux3AspectRatio::Auto,
    ///                     resolution: InputFlux3Resolution::SevenHundredTwentyP,
    ///                     duration_ms: 1,
    ///                     generate_audio: None,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux3(
        &self,
        request: &SubmitBodyFlux3,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux-3",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Black Forest Labs' flagship image model: renders from a prompt or edits and combines up to ten images, with accurate text. Each resolution is an area at any aspect ratio: 768px that of a 768x768 image, 1K about 1 megapixel, 1.5K about 2, 2K about 4 and 4K about 16.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux3image(
    ///             &SubmitBodyFlux3Image {
    ///                 input: InputFlux3Image {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     images: None,
    ///                     aspect_ratio: InputFlux3ImageAspectRatio::Auto,
    ///                     resolution: InputFlux3ImageResolution::SevenHundredSixtyEightPx,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux3image(
        &self,
        request: &SubmitBodyFlux3Image,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux-3-image",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The fast, low-cost FLUX.3 image model, built for editing: renders from a prompt or edits and combines up to ten images. Each resolution is an area at any aspect ratio: 768px that of a 768x768 image, 1K about 1 megapixel, 1.5K about 2, 2K about 4 and 4K about 16.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux3image_klein(
    ///             &SubmitBodyFlux3ImageKlein {
    ///                 input: InputFlux3ImageKlein {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     images: None,
    ///                     aspect_ratio: InputFlux3ImageKleinAspectRatio::Auto,
    ///                     resolution: InputFlux3ImageKleinResolution::SevenHundredSixtyEightPx,
    ///                     seed: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux3image_klein(
        &self,
        request: &SubmitBodyFlux3ImageKlein,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux-3-image-klein",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Super-resolution that adds detail as it enlarges, for soft or low-resolution footage.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux3video_upscaler_creative(
    ///             &SubmitBodyFlux3VideoUpscalerCreative {
    ///                 input: InputFlux3VideoUpscalerCreative {
    ///                     num_outputs: None,
    ///                     source_video: InputFlux3VideoUpscalerCreativeSourceVideo::URL {
    ///                         data: InputFlux3VideoUpscalerCreativeSourceVideoURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     resolution: InputFlux3VideoUpscalerCreativeResolution::OneThousandEightyP,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux3video_upscaler_creative(
        &self,
        request: &SubmitBodyFlux3VideoUpscalerCreative,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux-3-video-upscaler-creative",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Super-resolution that reproduces the source faithfully, for footage whose detail should not change.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux3video_upscaler_precise(
    ///             &SubmitBodyFlux3VideoUpscalerPrecise {
    ///                 input: InputFlux3VideoUpscalerPrecise {
    ///                     num_outputs: None,
    ///                     source_video: InputFlux3VideoUpscalerPreciseSourceVideo::URL {
    ///                         data: InputFlux3VideoUpscalerPreciseSourceVideoURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     resolution: InputFlux3VideoUpscalerPreciseResolution::OneThousandEightyP,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux3video_upscaler_precise(
        &self,
        request: &SubmitBodyFlux3VideoUpscalerPrecise,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux-3-video-upscaler-precise",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Fast and light for quick concepts or high-volume social posts on a budget.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux_dev(
    ///             &SubmitBodyFluxDev {
    ///                 input: InputFluxDev {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputFluxDevAspectRatio::One1,
    ///                     resolution: InputFluxDevResolution::FiveHundredFortyP,
    ///                     output_format: None,
    ///                     seed: None,
    ///                     guidance_scale: None,
    ///                     num_inference_steps: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux_dev(
        &self,
        request: &SubmitBodyFluxDev,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux-dev",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Reference-image support for character, brand, or style consistency.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux_kontext(
    ///             &SubmitBodyFluxKontext {
    ///                 input: InputFluxKontext {
    ///                     prompt: "prompt".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux_kontext(
        &self,
        request: &SubmitBodyFluxKontext,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux-kontext",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The everyday Flux.2 tier — style transfer and sequential edits that hold together across passes.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux2(
    ///             &SubmitBodyFlux2 {
    ///                 input: InputFlux2 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputFlux2AspectRatio::Sixteen9,
    ///                     images: None,
    ///                     output_format: None,
    ///                     seed: None,
    ///                     guidance: None,
    ///                     steps: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux2(
        &self,
        request: &SubmitBodyFlux2,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux2",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The lean Flux.2 tier — quick, inexpensive stills for concepting and high-volume work.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux2klein9b(
    ///             &SubmitBodyFlux2Klein9B {
    ///                 input: InputFlux2Klein9B {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputFlux2Klein9BAspectRatio::Sixteen9,
    ///                     images: None,
    ///                     output_format: None,
    ///                     negative_prompt: None,
    ///                     seed: None,
    ///                     guidance_scale: None,
    ///                     num_inference_steps: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux2klein9b(
        &self,
        request: &SubmitBodyFlux2Klein9B,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux2-klein-9b",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Gemini's fast multimodal video model — cinematic clips with native audio from a prompt, a keyframe, or reference images.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_gemini_omni_flash(
    ///             &SubmitBodyGeminiOmniFlash {
    ///                 input: InputGeminiOmniFlash {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputGeminiOmniFlashAspectRatio::Sixteen9,
    ///                     resolution: None,
    ///                     duration_ms: None,
    ///                     start_image: None,
    ///                     source_video: None,
    ///                     images: None,
    ///                     videos: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_gemini_omni_flash(
        &self,
        request: &SubmitBodyGeminiOmniFlash,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/gemini-omni-flash",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Gemini's fast multimodal video model — cinematic clips with native audio, from a prompt, a keyframe pair, or reference images, up to 4K.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_gemini_omni_flash11(
    ///             &SubmitBodyGeminiOmniFlash11 {
    ///                 input: InputGeminiOmniFlash11 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputGeminiOmniFlash11AspectRatio::Sixteen9,
    ///                     resolution: InputGeminiOmniFlash11Resolution::ThreeHundredSixtyP,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     source_video: None,
    ///                     images: None,
    ///                     videos: None,
    ///                     duration_ms: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_gemini_omni_flash11(
        &self,
        request: &SubmitBodyGeminiOmniFlash11,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/gemini-omni-flash-11",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Gemini's fast multimodal video model — cinematic clips of up to 15 seconds with native audio, from a prompt, a keyframe pair, or reference images, up to 4K.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_gemini_omni_flash12(
    ///             &SubmitBodyGeminiOmniFlash12 {
    ///                 input: InputGeminiOmniFlash12 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputGeminiOmniFlash12AspectRatio::Sixteen9,
    ///                     resolution: InputGeminiOmniFlash12Resolution::ThreeHundredSixtyP,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     source_video: None,
    ///                     images: None,
    ///                     videos: None,
    ///                     duration_ms: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_gemini_omni_flash12(
        &self,
        request: &SubmitBodyGeminiOmniFlash12,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/gemini-omni-flash-12",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Reads a long, specific brief closely — the choice when the prompt carries the detail.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_gpt_image15(
    ///             &SubmitBodyGptImage15 {
    ///                 input: InputGptImage15 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputGptImage15AspectRatio::One1,
    ///                     resolution: None,
    ///                     images: None,
    ///                     output_format: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_gpt_image15(
        &self,
        request: &SubmitBodyGptImage15,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/gpt-image-15",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// OpenAI's balanced tier; moderate cost and fidelity, ideal for iterative refinement and everyday generation.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_gpt_image2(
    ///             &SubmitBodyGptImage2 {
    ///                 input: InputGptImage2 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputGptImage2AspectRatio::Sixteen9,
    ///                     resolution: InputGptImage2Resolution::OneK,
    ///                     images: None,
    ///                     output_format: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_gpt_image2(
        &self,
        request: &SubmitBodyGptImage2,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/gpt-image-2",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// OpenAI's GPT Image 2.5 Flare; automatically selects rendering quality for the prompt.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_gpt_image25flare(
    ///             &SubmitBodyGptImage25Flare {
    ///                 input: InputGptImage25Flare {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputGptImage25FlareAspectRatio::Sixteen9,
    ///                     resolution: InputGptImage25FlareResolution::OneK,
    ///                     output_format: None,
    ///                     images: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_gpt_image25flare(
        &self,
        request: &SubmitBodyGptImage25Flare,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/gpt-image-2.5-flare",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// OpenAI's GPT Image 2.5 Sunburst; automatically selects rendering quality for the prompt.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_gpt_image25sunburst(
    ///             &SubmitBodyGptImage25Sunburst {
    ///                 input: InputGptImage25Sunburst {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputGptImage25SunburstAspectRatio::Sixteen9,
    ///                     resolution: InputGptImage25SunburstResolution::OneK,
    ///                     output_format: None,
    ///                     images: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_gpt_image25sunburst(
        &self,
        request: &SubmitBodyGptImage25Sunburst,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/gpt-image-2.5-sunburst",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// OpenAI's GPT Image 2.6 Flare with high rendering quality.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_gpt_image26flare(
    ///             &SubmitBodyGptImage26Flare {
    ///                 input: InputGptImage26Flare {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputGptImage26FlareAspectRatio::Sixteen9,
    ///                     resolution: InputGptImage26FlareResolution::OneK,
    ///                     output_format: None,
    ///                     images: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_gpt_image26flare(
        &self,
        request: &SubmitBodyGptImage26Flare,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/gpt-image-2.6-flare",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// OpenAI's GPT Image 2.6 Sunburst with high rendering quality.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_gpt_image26sunburst(
    ///             &SubmitBodyGptImage26Sunburst {
    ///                 input: InputGptImage26Sunburst {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputGptImage26SunburstAspectRatio::Sixteen9,
    ///                     resolution: InputGptImage26SunburstResolution::OneK,
    ///                     output_format: None,
    ///                     images: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_gpt_image26sunburst(
        &self,
        request: &SubmitBodyGptImage26Sunburst,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/gpt-image-2.6-sunburst",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Grok's take on a prompt — punchy, irreverent stills, in everything from ultrawide to tall.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_grok_imagine(
    ///             &SubmitBodyGrokImagine {
    ///                 input: InputGrokImagine {
    ///                     prompt: "prompt".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_grok_imagine(
        &self,
        request: &SubmitBodyGrokImagine,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/grok-imagine",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// xAI's current Grok Imagine — the same irreverence at higher fidelity, from a prompt or from up to three source images.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_grok_imagine20(
    ///             &SubmitBodyGrokImagine20 {
    ///                 input: InputGrokImagine20 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     images: None,
    ///                     aspect_ratio: InputGrokImagine20AspectRatio::Two1,
    ///                     resolution: InputGrokImagine20Resolution::OneK,
    ///                     output_format: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_grok_imagine20(
        &self,
        request: &SubmitBodyGrokImagine20,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/grok-imagine-20",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Open-weight video from a prompt, from a first frame, or from up to nine reference images you direct by name as character1..character9.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_happy_horse(
    ///             &SubmitBodyHappyHorse {
    ///                 input: InputHappyHorse {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputHappyHorseAspectRatio::Sixteen9,
    ///                     resolution: InputHappyHorseResolution::SevenHundredTwentyP,
    ///                     duration_ms: 1,
    ///                     start_image: None,
    ///                     images: None,
    ///                     seed: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_happy_horse(
        &self,
        request: &SubmitBodyHappyHorse,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/happy-horse",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Generate up to 45 seconds of video with optional sound. Guide the shot with a first or last frame, both frames, or a mix of image, video and audio references.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_happy_wan(
    ///             &SubmitBodyHappyWan {
    ///                 input: InputHappyWan {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputHappyWanAspectRatio::One1,
    ///                     resolution: InputHappyWanResolution::FourHundredEightyP,
    ///                     duration_ms: 1,
    ///                     generate_audio: None,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     images: None,
    ///                     videos: None,
    ///                     audios: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_happy_wan(
        &self,
        request: &SubmitBodyHappyWan,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/happy-wan",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Generate up to 45 seconds of video with optional sound. Guide the shot with a first or last frame, both frames, or a mix of image, video and audio references.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_happy_wan_prime(
    ///             &SubmitBodyHappyWanPrime {
    ///                 input: InputHappyWanPrime {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputHappyWanPrimeAspectRatio::One1,
    ///                     resolution: InputHappyWanPrimeResolution::FourHundredEightyP,
    ///                     duration_ms: 1,
    ///                     generate_audio: None,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     images: None,
    ///                     videos: None,
    ///                     audios: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_happy_wan_prime(
        &self,
        request: &SubmitBodyHappyWanPrime,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/happy-wan-prime",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Hosted video inference from a starting image and audio, with outputs up to 10 minutes.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_hedra_avatar(
    ///             &SubmitBodyHedraAvatar {
    ///                 input: InputHedraAvatar {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputHedraAvatarAspectRatio::One1,
    ///                     resolution: InputHedraAvatarResolution::FiveHundredFortyP,
    ///                     duration_ms: None,
    ///                     start_image: InputHedraAvatarStartImage::URL {
    ///                         data: InputHedraAvatarStartImageURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     audio: InputHedraAvatarAudio::InputHedraAvatarAudioZero(
    ///                         InputHedraAvatarAudioZero::URL {
    ///                             data: InputHedraAvatarAudioZeroURL {
    ///                                 url: "url".to_string(),
    ///                                 ..Default::default()
    ///                             },
    ///                         },
    ///                     ),
    ///                     bounding_box_target: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_hedra_avatar(
        &self,
        request: &SubmitBodyHedraAvatar,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/hedra-avatar",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Deprecated. Use Hedra Avatar (hedra-avatar) for new integrations.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_hedra_character3(
    ///             &SubmitBodyHedraCharacter3 {
    ///                 input: InputHedraCharacter3 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputHedraCharacter3AspectRatio::One1,
    ///                     resolution: InputHedraCharacter3Resolution::FiveHundredFortyP,
    ///                     duration_ms: None,
    ///                     start_image: InputHedraCharacter3StartImage::URL {
    ///                         data: InputHedraCharacter3StartImageURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     audio: InputHedraCharacter3Audio::InputHedraCharacter3AudioZero(
    ///                         InputHedraCharacter3AudioZero::URL {
    ///                             data: InputHedraCharacter3AudioZeroURL {
    ///                                 url: "url".to_string(),
    ///                                 ..Default::default()
    ///                             },
    ///                         },
    ///                     ),
    ///                     bounding_box_target: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_hedra_character3(
        &self,
        request: &SubmitBodyHedraCharacter3,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/hedra-character-3",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Turn a clear portrait and driving audio into a talking avatar.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_heygen_photo_avatar4(
    ///             &SubmitBodyHeygenPhotoAvatar4 {
    ///                 input: InputHeygenPhotoAvatar4 {
    ///                     num_outputs: None,
    ///                     prompt: None,
    ///                     aspect_ratio: InputHeygenPhotoAvatar4AspectRatio::Sixteen9,
    ///                     resolution: InputHeygenPhotoAvatar4Resolution::ThreeHundredSixtyP,
    ///                     start_image: InputHeygenPhotoAvatar4StartImage::URL {
    ///                         data: InputHeygenPhotoAvatar4StartImageURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     audio: InputHeygenPhotoAvatar4Audio::URL {
    ///                         data: InputHeygenPhotoAvatar4AudioURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_heygen_photo_avatar4(
        &self,
        request: &SubmitBodyHeygenPhotoAvatar4,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/heygen-photo-avatar-4",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// HiDream.ai's open-weights HiDream-O1-Image (8B): one pixel-native model that generates, edits, and personalizes without a VAE or a separate text encoder.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_hidream_o1image(
    ///             &SubmitBodyHidreamO1Image {
    ///                 input: InputHidreamO1Image {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputHidreamO1ImageAspectRatio::Sixteen9,
    ///                     images: None,
    ///                     output_format: None,
    ///                     seed: None,
    ///                     guidance_scale: None,
    ///                     num_inference_steps: None,
    ///                     resolution: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_hidream_o1image(
        &self,
        request: &SubmitBodyHidreamO1Image,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/hidream-o1-image",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Ideogram V4 renders poster-ready text and layout; the quality parameter picks turbo, balanced (the default) or quality, which sets both the render effort and the price.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_ideogram_v4(
    ///             &SubmitBodyIdeogramV4 {
    ///                 input: InputIdeogramV4 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputIdeogramV4AspectRatio::Sixteen9,
    ///                     resolution: InputIdeogramV4Resolution::SevenHundredTwentyP,
    ///                     output_format: None,
    ///                     seed: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_ideogram_v4(
        &self,
        request: &SubmitBodyIdeogramV4,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/ideogram-v4",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Ideogram 4.5 renders accurate typography for posters, logos and designs, and edits an image from a prompt, keeping its size and the pixels the edit leaves alone; the quality parameter picks low, medium (the default) or high, which sets both the render effort and the price.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_ideogram_v45(
    ///             &SubmitBodyIdeogramV45 {
    ///                 input: InputIdeogramV45 {
    ///                     prompt: "prompt".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_ideogram_v45(
        &self,
        request: &SubmitBodyIdeogramV45,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/ideogram-v4-5",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Fast, high-quality video generation.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_kling25turbo(
    ///             &SubmitBodyKling25Turbo {
    ///                 input: InputKling25Turbo {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputKling25TurboAspectRatio::Sixteen9,
    ///                     resolution: None,
    ///                     duration_ms: 1,
    ///                     start_image: None,
    ///                     negative_prompt: None,
    ///                     cfg_scale: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_kling25turbo(
        &self,
        request: &SubmitBodyKling25Turbo,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/kling-25-turbo",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Transfer movements from a reference video to any character image. Cost-effective mode for motion transfer, perfect for portraits and simple animations.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_kling26motion_control(
    ///             &SubmitBodyKling26MotionControl {
    ///                 input: InputKling26MotionControl {
    ///                     num_outputs: None,
    ///                     prompt: None,
    ///                     character_orientation: None,
    ///                     start_image: InputKling26MotionControlStartImage::URL {
    ///                         data: InputKling26MotionControlStartImageURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     source_video: InputKling26MotionControlSourceVideo::URL {
    ///                         data: InputKling26MotionControlSourceVideoURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     resolution: InputKling26MotionControlResolution::SevenHundredTwentyP,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_kling26motion_control(
        &self,
        request: &SubmitBodyKling26MotionControl,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/kling-26-motion-control",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Cinematic visuals, fluid motion, and native audio generation.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_kling26pro(
    ///             &SubmitBodyKling26Pro {
    ///                 input: InputKling26Pro {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputKling26ProAspectRatio::Sixteen9,
    ///                     resolution: None,
    ///                     duration_ms: 1,
    ///                     generate_audio: None,
    ///                     start_image: None,
    ///                     negative_prompt: None,
    ///                     cfg_scale: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_kling26pro(
        &self,
        request: &SubmitBodyKling26Pro,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/kling-26-pro",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Create avatar videos with realistic humans, animals, cartoons, or stylized characters from an image and audio input.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_kling_ai_avatar_v2(
    ///             &SubmitBodyKlingAiAvatarV2 {
    ///                 input: InputKlingAiAvatarV2 {
    ///                     num_outputs: None,
    ///                     prompt: None,
    ///                     aspect_ratio: InputKlingAiAvatarV2AspectRatio::Sixteen9,
    ///                     resolution: None,
    ///                     start_image: InputKlingAiAvatarV2StartImage::URL {
    ///                         data: InputKlingAiAvatarV2StartImageURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     audio: InputKlingAiAvatarV2Audio::URL {
    ///                         data: InputKlingAiAvatarV2AudioURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_kling_ai_avatar_v2(
        &self,
        request: &SubmitBodyKlingAiAvatarV2,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/kling-ai-avatar-v2",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Generate from a single image with text-driven style and scene guidance.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_kling_o1(
    ///             &SubmitBodyKlingO1 {
    ///                 input: InputKlingO1 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputKlingO1AspectRatio::Sixteen9,
    ///                     resolution: None,
    ///                     duration_ms: 1,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     images: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_kling_o1(
        &self,
        request: &SubmitBodyKlingO1,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/kling-o1",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Clips up to 15 seconds with native audio.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_kling_o3(
    ///             &SubmitBodyKlingO3 {
    ///                 input: InputKlingO3 {
    ///                     num_outputs: None,
    ///                     prompt: None,
    ///                     multi_prompt: None,
    ///                     shot_type: None,
    ///                     generate_audio: None,
    ///                     aspect_ratio: InputKlingO3AspectRatio::Sixteen9,
    ///                     resolution: None,
    ///                     duration_ms: 1,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     images: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_kling_o3(
        &self,
        request: &SubmitBodyKlingO3,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/kling-o3",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Edit videos using natural language.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_kling_o3edit(
    ///             &SubmitBodyKlingO3Edit {
    ///                 input: InputKlingO3Edit {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     source_video: InputKlingO3EditSourceVideo::URL {
    ///                         data: InputKlingO3EditSourceVideoURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     images: None,
    ///                     resolution: InputKlingO3EditResolution::SevenHundredTwentyP,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_kling_o3edit(
        &self,
        request: &SubmitBodyKlingO3Edit,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/kling-o3-edit",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Input a reference video and preserve motion and camera style.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_kling_o3reference(
    ///             &SubmitBodyKlingO3Reference {
    ///                 input: InputKlingO3Reference {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     source_video: InputKlingO3ReferenceSourceVideo::URL {
    ///                         data: InputKlingO3ReferenceSourceVideoURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     images: None,
    ///                     resolution: InputKlingO3ReferenceResolution::SevenHundredTwentyP,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_kling_o3reference(
        &self,
        request: &SubmitBodyKlingO3Reference,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/kling-o3-reference",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Ultra-high-definition storyboards with native audio.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_kling_v3(
    ///             &SubmitBodyKlingV3 {
    ///                 input: InputKlingV3 {
    ///                     num_outputs: None,
    ///                     prompt: None,
    ///                     multi_prompt: None,
    ///                     shot_type: None,
    ///                     generate_audio: None,
    ///                     negative_prompt: None,
    ///                     aspect_ratio: InputKlingV3AspectRatio::Sixteen9,
    ///                     resolution: None,
    ///                     duration_ms: 1,
    ///                     start_image: None,
    ///                     cfg_scale: None,
    ///                     end_image: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_kling_v3(
        &self,
        request: &SubmitBodyKlingV3,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/kling-v3",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Animate a character image to match the motion of a reference video. Standard tier for cost-effective generation.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_kling_v3motion_control(
    ///             &SubmitBodyKlingV3MotionControl {
    ///                 input: InputKlingV3MotionControl {
    ///                     num_outputs: None,
    ///                     prompt: None,
    ///                     character_orientation: None,
    ///                     start_image: InputKlingV3MotionControlStartImage::URL {
    ///                         data: InputKlingV3MotionControlStartImageURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     source_video: InputKlingV3MotionControlSourceVideo::URL {
    ///                         data: InputKlingV3MotionControlSourceVideoURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     resolution: InputKlingV3MotionControlResolution::SevenHundredTwentyP,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_kling_v3motion_control(
        &self,
        request: &SubmitBodyKlingV3MotionControl,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/kling-v3-motion-control",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Clips up to 30 seconds with native audio, at up to 4K.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_kling_v4(
    ///             &SubmitBodyKlingV4 {
    ///                 input: InputKlingV4 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: None,
    ///                     resolution: InputKlingV4Resolution::SevenHundredTwentyP,
    ///                     duration_ms: 1,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     images: None,
    ///                     videos: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_kling_v4(
        &self,
        request: &SubmitBodyKlingV4,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/kling-v4",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Edit videos up to 30 seconds using natural language.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_kling_v4edit(
    ///             &SubmitBodyKlingV4Edit {
    ///                 input: InputKlingV4Edit {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     source_video: InputKlingV4EditSourceVideo::URL {
    ///                         data: InputKlingV4EditSourceVideoURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     images: None,
    ///                     resolution: InputKlingV4EditResolution::SevenHundredTwentyP,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_kling_v4edit(
        &self,
        request: &SubmitBodyKlingV4Edit,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/kling-v4-edit",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Fast 720p clips up to 20 seconds with native audio.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_kling_v4flash(
    ///             &SubmitBodyKlingV4Flash {
    ///                 input: InputKlingV4Flash {
    ///                     prompt: "prompt".to_string(),
    ///                     duration_ms: 1,
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_kling_v4flash(
        &self,
        request: &SubmitBodyKlingV4Flash,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/kling-v4-flash",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Fast 720p edits of videos up to 20 seconds.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_kling_v4flash_edit(
    ///             &SubmitBodyKlingV4FlashEdit {
    ///                 input: InputKlingV4FlashEdit {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     source_video: InputKlingV4FlashEditSourceVideo::URL {
    ///                         data: InputKlingV4FlashEditSourceVideoURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     images: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_kling_v4flash_edit(
        &self,
        request: &SubmitBodyKlingV4FlashEdit,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/kling-v4-flash-edit",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Generate up to 45 seconds from text or keyframes. Choose 480p for drafts or 1080p for full resolution.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_kling_v45preview(
    ///             &SubmitBodyKlingV45Preview {
    ///                 input: InputKlingV45Preview {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: None,
    ///                     resolution: InputKlingV45PreviewResolution::FourHundredEightyP,
    ///                     duration_ms: 1,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_kling_v45preview(
        &self,
        request: &SubmitBodyKlingV45Preview,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/kling-v45-preview",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Krea 2 renders in whatever style you hand it — pass reference images and it takes on their palette, lighting and texture in a new scene. The smaller of the two, strongest on illustration, anime and painting.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_krea2(
    ///             &SubmitBodyKrea2 {
    ///                 input: InputKrea2 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputKrea2AspectRatio::One1,
    ///                     creativity: None,
    ///                     images: None,
    ///                     style_strength: None,
    ///                     seed: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_krea2(
        &self,
        request: &SubmitBodyKrea2,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/krea-2",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Krea 3 generates an image of about 4 megapixels from a prompt alone or by editing one to four images.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_krea3(
    ///             &SubmitBodyKrea3 {
    ///                 input: InputKrea3 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     images: None,
    ///                     aspect_ratio: InputKrea3AspectRatio::Auto,
    ///                     resolution: None,
    ///                     seed: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_krea3(
        &self,
        request: &SubmitBodyKrea3,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/krea-3",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Animate a start frame up to 4K, optionally toward an end frame, with native audio.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_ltx23(
    ///             &SubmitBodyLtx23 {
    ///                 input: InputLtx23 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputLtx23AspectRatio::Auto,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     resolution: InputLtx23Resolution::OneThousandEightyP,
    ///                     generate_audio: None,
    ///                     duration_ms: 1,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_ltx23(
        &self,
        request: &SubmitBodyLtx23,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/ltx-2-3",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Clips up to 20 seconds with synchronized native audio, from a prompt, a start frame, or a start and end frame, or cut to a supplied audio track — on the quick path.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_ltx25(
    ///             &SubmitBodyLtx25 {
    ///                 input: InputLtx25 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputLtx25AspectRatio::Auto,
    ///                     audio: None,
    ///                     start_image: None,
    ///                     resolution: InputLtx25Resolution::OneThousandEightyP,
    ///                     end_image: None,
    ///                     generate_audio: None,
    ///                     duration_ms: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_ltx25(
        &self,
        request: &SubmitBodyLtx25,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/ltx-2-5",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Cinematic motion with deliberate camera control, from a prompt.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_luma_ray32(
    ///             &SubmitBodyLumaRay32 {
    ///                 input: InputLumaRay32 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputLumaRay32AspectRatio::Sixteen9,
    ///                     resolution: InputLumaRay32Resolution::FiveHundredFortyP,
    ///                     duration_ms: 1,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_luma_ray32(
        &self,
        request: &SubmitBodyLumaRay32,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/luma-ray-32",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Magi 2 video with native audio at 1080p, up to 30 seconds in one shot — from a text prompt, from a first frame with an optional last frame, or from reference images that keep subjects consistent
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_magi2(
    ///             &SubmitBodyMagi2 {
    ///                 input: InputMagi2 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputMagi2AspectRatio::Sixteen9,
    ///                     resolution: None,
    ///                     duration_ms: 1,
    ///                     generate_audio: None,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     images: None,
    ///                     videos: None,
    ///                     audios: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_magi2(
        &self,
        request: &SubmitBodyMagi2,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/magi-2",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Microsoft AI's MAI-Image-2.5: photorealistic generation and editing with strong in-image typography and design-ready output.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_mai_image25(
    ///             &SubmitBodyMaiImage25 {
    ///                 input: InputMaiImage25 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputMaiImage25AspectRatio::One1,
    ///                     images: None,
    ///                     output_format: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_mai_image25(
        &self,
        request: &SubmitBodyMaiImage25,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/mai-image-2-5",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// One model for every starting point — a prompt, a keyframe pair, or reference images that keep a subject consistent.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_minimax_h3(
    ///             &SubmitBodyMinimaxH3 {
    ///                 input: InputMinimaxH3 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     resolution: InputMinimaxH3Resolution::FourHundredEightyP,
    ///                     duration_ms: 1,
    ///                     aspect_ratio: None,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     images: None,
    ///                     videos: None,
    ///                     audios: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_minimax_h3(
        &self,
        request: &SubmitBodyMinimaxH3,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/minimax-h3",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// MiniMax H3 Max video generation from text, keyframes, or reference assets.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_minimax_h3max(
    ///             &SubmitBodyMinimaxH3Max {
    ///                 input: InputMinimaxH3Max {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     resolution: InputMinimaxH3MaxResolution::FourHundredEightyP,
    ///                     duration_ms: 1,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: None,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     images: None,
    ///                     videos: None,
    ///                     audios: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_minimax_h3max(
        &self,
        request: &SubmitBodyMinimaxH3Max,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/minimax-h3-max",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Orbit, tilt, and dolly a camera through a single image along a path you key-frame in 3D.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_minimax_h3max_camera_controls(
    ///             &SubmitBodyMinimaxH3MaxCameraControls {
    ///                 input: InputMinimaxH3MaxCameraControls {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     resolution: InputMinimaxH3MaxCameraControlsResolution::FourHundredEightyP,
    ///                     duration_ms: 1,
    ///                     start_image: InputMinimaxH3MaxCameraControlsStartImage::URL {
    ///                         data: InputMinimaxH3MaxCameraControlsStartImageURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     camera_trajectory: vec![InputMinimaxH3MaxCameraControlsCameraTrajectoryItem {
    ///                         time: 1.1,
    ///                         azimuth: 1.1,
    ///                         elevation: 1.1,
    ///                         distance: 1.1,
    ///                         ..Default::default()
    ///                     }],
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_minimax_h3max_camera_controls(
        &self,
        request: &SubmitBodyMinimaxH3MaxCameraControls,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/minimax-h3-max-camera-controls",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// MiniMax H3 Max Turbo — the same text and keyframe inputs, served faster and at half the price.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_minimax_h3max_turbo(
    ///             &SubmitBodyMinimaxH3MaxTurbo {
    ///                 input: InputMinimaxH3MaxTurbo {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     resolution: InputMinimaxH3MaxTurboResolution::FourHundredEightyP,
    ///                     duration_ms: 1,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: None,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_minimax_h3max_turbo(
        &self,
        request: &SubmitBodyMinimaxH3MaxTurbo,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/minimax-h3-max-turbo",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// MiniMax H3 Ultra video generation from text, keyframes, or reference images.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_minimax_h3ultra(
    ///             &SubmitBodyMinimaxH3Ultra {
    ///                 input: InputMinimaxH3Ultra {
    ///                     prompt: "prompt".to_string(),
    ///                     duration_ms: 1,
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_minimax_h3ultra(
        &self,
        request: &SubmitBodyMinimaxH3Ultra,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/minimax-h3-ultra",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Everyday 1080p video with natural movement.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_minimax_hailuo02(
    ///             &SubmitBodyMinimaxHailuo02 {
    ///                 input: InputMinimaxHailuo02 {
    ///                     prompt: "prompt".to_string(),
    ///                     duration_ms: 1,
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_minimax_hailuo02(
        &self,
        request: &SubmitBodyMinimaxHailuo02,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/minimax-hailuo-02",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Everyday 1080p video with natural movement.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_minimax_hailuo23(
    ///             &SubmitBodyMinimaxHailuo23 {
    ///                 input: InputMinimaxHailuo23 {
    ///                     prompt: "prompt".to_string(),
    ///                     duration_ms: 1,
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_minimax_hailuo23(
        &self,
        request: &SubmitBodyMinimaxHailuo23,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/minimax-hailuo-23",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The high-fidelity tier — closest voice likeness, across 40+ languages.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_minimax_speech25hd_preview(
    ///             &SubmitBodyMinimaxSpeech25HdPreview {
    ///                 input: InputMinimaxSpeech25HdPreview {
    ///                     text: "text".to_string(),
    ///                     voice_id: "voice_id".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_minimax_speech25hd_preview(
        &self,
        request: &SubmitBodyMinimaxSpeech25HdPreview,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/minimax-speech-25-hd-preview",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The value tier — natural English delivery across 40+ languages, at a lower rate.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_minimax_speech25turbo_preview(
    ///             &SubmitBodyMinimaxSpeech25TurboPreview {
    ///                 input: InputMinimaxSpeech25TurboPreview {
    ///                     text: "text".to_string(),
    ///                     voice_id: "voice_id".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_minimax_speech25turbo_preview(
        &self,
        request: &SubmitBodyMinimaxSpeech25TurboPreview,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/minimax-speech-25-turbo-preview",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Meta's Muse Image: an agentic image model that plans before it renders, with faithful instruction-following, accurate in-image text, and edits that change only what you ask.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_muse_image(
    ///             &SubmitBodyMuseImage {
    ///                 input: InputMuseImage {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputMuseImageAspectRatio::Adaptive,
    ///                     images: None,
    ///                     output_format: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_muse_image(
        &self,
        request: &SubmitBodyMuseImage,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/muse-image",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Meta video with native sound at 720p for 4 to 30 seconds. Use a start frame or references named @Image1, @Audio1 and @Video1. For synchronized speech, end the prompt on a separate line with: Copy the audio from @Audio1 as is.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_muse_video2(
    ///             &SubmitBodyMuseVideo2 {
    ///                 input: InputMuseVideo2 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputMuseVideo2AspectRatio::Sixteen9,
    ///                     resolution: None,
    ///                     duration_ms: 1,
    ///                     start_image: None,
    ///                     images: None,
    ///                     videos: None,
    ///                     audios: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_muse_video2(
        &self,
        request: &SubmitBodyMuseVideo2,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/muse-video-2",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Reference-guided stills that hold a character or product across a set.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_nano_banana(
    ///             &SubmitBodyNanoBanana {
    ///                 input: InputNanoBanana {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputNanoBananaAspectRatio::Sixteen9,
    ///                     resolution: InputNanoBananaResolution::OneK,
    ///                     images: None,
    ///                     seed: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_nano_banana(
        &self,
        request: &SubmitBodyNanoBanana,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/nano-banana",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Multi-subject stills up to 4K — hand it several references and it keeps each one recognizable.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_nano_banana2(
    ///             &SubmitBodyNanoBanana2 {
    ///                 input: InputNanoBanana2 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputNanoBanana2AspectRatio::Adaptive,
    ///                     images: None,
    ///                     google_search: None,
    ///                     image_search: None,
    ///                     thinking_level: None,
    ///                     resolution: InputNanoBanana2Resolution::FiveHundredTwelvePx,
    ///                     seed: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_nano_banana2(
        &self,
        request: &SubmitBodyNanoBanana2,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/nano-banana-2",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Nano Banana 2 with cleaner text and layouts, and characters that stay consistent across references, up to 4K.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_nano_banana21(
    ///             &SubmitBodyNanoBanana21 {
    ///                 input: InputNanoBanana21 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputNanoBanana21AspectRatio::Adaptive,
    ///                     images: None,
    ///                     google_search: None,
    ///                     image_search: None,
    ///                     thinking_level: None,
    ///                     resolution: InputNanoBanana21Resolution::OneK,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_nano_banana21(
        &self,
        request: &SubmitBodyNanoBanana21,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/nano-banana-2.1",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Google's latest Gemini image model for precise creative control, multi-reference edits, typography, and output up to 8K.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_nano_banana3(
    ///             &SubmitBodyNanoBanana3 {
    ///                 input: InputNanoBanana3 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputNanoBanana3AspectRatio::Adaptive,
    ///                     images: None,
    ///                     google_search: None,
    ///                     image_search: None,
    ///                     resolution: InputNanoBanana3Resolution::OneK,
    ///                     thinking_level: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_nano_banana3(
        &self,
        request: &SubmitBodyNanoBanana3,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/nano-banana-3",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The reasoning-heavy tier — dense prompts, mixed references, and style transfer up to 4K.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_nano_banana_pro(
    ///             &SubmitBodyNanoBananaPro {
    ///                 input: InputNanoBananaPro {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputNanoBananaProAspectRatio::Adaptive,
    ///                     resolution: InputNanoBananaProResolution::OneK,
    ///                     images: None,
    ///                     seed: None,
    ///                     google_search: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_nano_banana_pro(
        &self,
        request: &SubmitBodyNanoBananaPro,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/nano-banana-pro",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Creates vivid, emotional character videos driven entirely by your audio.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_omnihuman15(
    ///             &SubmitBodyOmnihuman15 {
    ///                 input: InputOmnihuman15 {
    ///                     num_outputs: None,
    ///                     prompt: None,
    ///                     aspect_ratio: None,
    ///                     resolution: InputOmnihuman15Resolution::SevenHundredTwentyP,
    ///                     start_image: InputOmnihuman15StartImage::URL {
    ///                         data: InputOmnihuman15StartImageURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     audio: InputOmnihuman15Audio::URL {
    ///                         data: InputOmnihuman15AudioURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_omnihuman15(
        &self,
        request: &SubmitBodyOmnihuman15,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/omnihuman-15",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Performs your audio's tone and emotion in one take of up to five minutes.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_omnihuman20(
    ///             &SubmitBodyOmnihuman20 {
    ///                 input: InputOmnihuman20 {
    ///                     num_outputs: None,
    ///                     prompt: None,
    ///                     resolution: None,
    ///                     start_image: InputOmnihuman20StartImage::URL {
    ///                         data: InputOmnihuman20StartImageURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     audio: InputOmnihuman20Audio::URL {
    ///                         data: InputOmnihuman20AudioURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_omnihuman20(
        &self,
        request: &SubmitBodyOmnihuman20,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/omnihuman-20",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Animate a still into a stylized 1080p clip up to 15 seconds, with native audio.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_pixverse_v6(
    ///             &SubmitBodyPixverseV6 {
    ///                 input: InputPixverseV6 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     resolution: InputPixverseV6Resolution::ThreeHundredSixtyP,
    ///                     duration_ms: 1,
    ///                     generate_audio: None,
    ///                     negative_prompt: None,
    ///                     seed: None,
    ///                     aspect_ratio: None,
    ///                     start_image: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_pixverse_v6(
        &self,
        request: &SubmitBodyPixverseV6,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/pixverse-v6",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Alibaba's Qwen-Image-2.0, tuned for speed. Native 2K output with professional in-image text rendering, for rapid iteration.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_qwen_image2(
    ///             &SubmitBodyQwenImage2 {
    ///                 input: InputQwenImage2 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputQwenImage2AspectRatio::Sixteen9,
    ///                     resolution: InputQwenImage2Resolution::FiveHundredFortyP,
    ///                     output_format: None,
    ///                     negative_prompt: None,
    ///                     images: None,
    ///                     seed: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_qwen_image2(
        &self,
        request: &SubmitBodyQwenImage2,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/qwen-image-2",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Alibaba's Qwen-Image-2.1: text-rich posters and layouts, identity-preserving edits, and composition from up to ten reference images.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_qwen_image21(
    ///             &SubmitBodyQwenImage21 {
    ///                 input: InputQwenImage21 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputQwenImage21AspectRatio::Sixteen9,
    ///                     resolution: InputQwenImage21Resolution::FiveHundredFortyP,
    ///                     output_format: None,
    ///                     negative_prompt: None,
    ///                     images: None,
    ///                     seed: None,
    ///                     guidance_scale: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_qwen_image21(
        &self,
        request: &SubmitBodyQwenImage21,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/qwen-image-2-1",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Vector-clean graphics and crisp logos on demand.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_recraft_v3(
    ///             &SubmitBodyRecraftV3 {
    ///                 input: InputRecraftV3 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputRecraftV3AspectRatio::One1,
    ///                     resolution: InputRecraftV3Resolution::FiveHundredFortyP,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_recraft_v3(
        &self,
        request: &SubmitBodyRecraftV3,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/recraft-v3",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Lightning-fast and cheap for simple product shots or everyday content.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_sana(
    ///             &SubmitBodySana {
    ///                 input: InputSana {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputSanaAspectRatio::One1,
    ///                     resolution: InputSanaResolution::FiveHundredFortyP,
    ///                     output_format: None,
    ///                     negative_prompt: None,
    ///                     seed: None,
    ///                     guidance_scale: None,
    ///                     num_inference_steps: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_sana(
        &self,
        request: &SubmitBodySana,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/sana",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Reference-driven video up to 4K with native audio — hold a look across shots with reference images, clips, or audio.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_seedance20(
    ///             &SubmitBodySeedance20 {
    ///                 input: InputSeedance20 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputSeedance20AspectRatio::One1,
    ///                     resolution: InputSeedance20Resolution::FourK,
    ///                     duration_ms: 1,
    ///                     generate_audio: None,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     images: None,
    ///                     videos: None,
    ///                     audios: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_seedance20(
        &self,
        request: &SubmitBodySeedance20,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/seedance-20",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Reference-driven video up to 30 seconds at 1080p, with native audio.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_seedance25(
    ///             &SubmitBodySeedance25 {
    ///                 input: InputSeedance25 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputSeedance25AspectRatio::One1,
    ///                     duration_ms: 1,
    ///                     generate_audio: None,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     images: None,
    ///                     videos: None,
    ///                     audios: None,
    ///                     resolution: InputSeedance25Resolution::FourHundredEightyP,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_seedance25(
        &self,
        request: &SubmitBodySeedance25,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/seedance-25",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Quick, reference-aware stills for professional work on a tight turnaround.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_seedream40(
    ///             &SubmitBodySeedream40 {
    ///                 input: InputSeedream40 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputSeedream40AspectRatio::One1,
    ///                     resolution: InputSeedream40Resolution::OneThousandEightyP,
    ///                     images: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_seedream40(
        &self,
        request: &SubmitBodySeedream40,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/seedream-40",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Finer detail and steadier composition than 4.0, with support for several references at once.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_seedream45(
    ///             &SubmitBodySeedream45 {
    ///                 input: InputSeedream45 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputSeedream45AspectRatio::One1,
    ///                     resolution: InputSeedream45Resolution::OneThousandFourHundredFortyP2KQhd,
    ///                     images: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_seedream45(
        &self,
        request: &SubmitBodySeedream45,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/seedream-45",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Sharp 2K and 4K stills from a prompt, or edits and blends of source images, at the light tier's price.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_seedream50lite(
    ///             &SubmitBodySeedream50Lite {
    ///                 input: InputSeedream50Lite {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputSeedream50LiteAspectRatio::One1,
    ///                     resolution: InputSeedream50LiteResolution::OneThousandFourHundredFortyP2KQhd,
    ///                     output_format: None,
    ///                     images: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_seedream50lite(
        &self,
        request: &SubmitBodySeedream50Lite,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/seedream-50-lite",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The top Seedream tier — layer-separable output, precise edits to a source image, and strong multilingual in-image text, up to 2K.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_seedream50pro(
    ///             &SubmitBodySeedream50Pro {
    ///                 input: InputSeedream50Pro {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputSeedream50ProAspectRatio::One1,
    ///                     resolution: InputSeedream50ProResolution::OneThousandEightyP,
    ///                     output_format: None,
    ///                     images: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_seedream50pro(
        &self,
        request: &SubmitBodySeedream50Pro,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/seedream-50-pro",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Stills at 1.5K or 2K from a prompt, or edits and blends of source images.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_seedream55(
    ///             &SubmitBodySeedream55 {
    ///                 input: InputSeedream55 {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputSeedream55AspectRatio::One1,
    ///                     resolution: InputSeedream55Resolution::One5K,
    ///                     output_format: None,
    ///                     images: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_seedream55(
        &self,
        request: &SubmitBodySeedream55,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/seedream-55",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Use the powerful and accurate Topaz image enhancer to upscale and enhance your images.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_topaz_image_upscaler(
    ///             &SubmitBodyTopazImageUpscaler {
    ///                 input: InputTopazImageUpscaler {
    ///                     source_image: InputTopazImageUpscalerSourceImage::URL {
    ///                         data: InputTopazImageUpscalerSourceImageURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     num_outputs: None,
    ///                     target_resolution: InputTopazImageUpscalerTargetResolution::OneThousandEightyP,
    ///                     face_recovery: None,
    ///                     face_recovery_creativity: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_topaz_image_upscaler(
        &self,
        request: &SubmitBodyTopazImageUpscaler,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/topaz-image-upscaler",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Upscale a logo, sticker, or cutout 4x with its transparency intact. Returns PNG.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_topaz_image_upscaler_transparency(
    ///             &SubmitBodyTopazImageUpscalerTransparency {
    ///                 input: InputTopazImageUpscalerTransparency {
    ///                     source_image: InputTopazImageUpscalerTransparencySourceImage::URL {
    ///                         data: InputTopazImageUpscalerTransparencySourceImageURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     num_outputs: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_topaz_image_upscaler_transparency(
        &self,
        request: &SubmitBodyTopazImageUpscalerTransparency,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/topaz-image-upscaler-transparency",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Generative upscaling with realistic detail, precise text, and clean graphics — Topaz's highest-quality image upscaler.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_topaz_image_upscaler_wonder(
    ///             &SubmitBodyTopazImageUpscalerWonder {
    ///                 input: InputTopazImageUpscalerWonder {
    ///                     source_image: InputTopazImageUpscalerWonderSourceImage::URL {
    ///                         data: InputTopazImageUpscalerWonderSourceImageURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     num_outputs: None,
    ///                     target_resolution:
    ///                         InputTopazImageUpscalerWonderTargetResolution::OneThousandEightyP,
    ///                     enhancement_strength: None,
    ///                     film_grain: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_topaz_image_upscaler_wonder(
        &self,
        request: &SubmitBodyTopazImageUpscalerWonder,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/topaz-image-upscaler-wonder",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Precision upscaling that cleans compression and noise while staying faithful to the source.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_topaz_video_upscaler(
    ///             &SubmitBodyTopazVideoUpscaler {
    ///                 input: InputTopazVideoUpscaler {
    ///                     num_outputs: None,
    ///                     source_video: InputTopazVideoUpscalerSourceVideo::URL {
    ///                         data: InputTopazVideoUpscalerSourceVideoURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     resolution: InputTopazVideoUpscalerResolution::OneThousandEightyP,
    ///                     fps_engine: None,
    ///                     tuning: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_topaz_video_upscaler(
        &self,
        request: &SubmitBodyTopazVideoUpscaler,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/topaz-video-upscaler",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Convert SDR video to 10-bit HDR with richer highlights, color, and tonal separation. The output keeps the source resolution.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_topaz_video_upscaler_hyperion25(
    ///             &SubmitBodyTopazVideoUpscalerHyperion25 {
    ///                 input: InputTopazVideoUpscalerHyperion25 {
    ///                     num_outputs: None,
    ///                     source_video: InputTopazVideoUpscalerHyperion25SourceVideo::URL {
    ///                         data: InputTopazVideoUpscalerHyperion25SourceVideoURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_topaz_video_upscaler_hyperion25(
        &self,
        request: &SubmitBodyTopazVideoUpscalerHyperion25,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/topaz-video-upscaler-hyperion-2-5",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Faster generative diffusion upscaling at half the cost of Starlight Precise.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_topaz_video_upscaler_starlight_fast(
    ///             &SubmitBodyTopazVideoUpscalerStarlightFast {
    ///                 input: InputTopazVideoUpscalerStarlightFast {
    ///                     num_outputs: None,
    ///                     source_video: InputTopazVideoUpscalerStarlightFastSourceVideo::URL {
    ///                         data: InputTopazVideoUpscalerStarlightFastSourceVideoURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     resolution: InputTopazVideoUpscalerStarlightFastResolution::OneThousandEightyP,
    ///                     reduce_sharpening: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_topaz_video_upscaler_starlight_fast(
        &self,
        request: &SubmitBodyTopazVideoUpscalerStarlightFast,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/topaz-video-upscaler-starlight-fast",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Generative diffusion upscaling balancing detail and sharpness for medium-to-high quality sources.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_topaz_video_upscaler_starlight_hq(
    ///             &SubmitBodyTopazVideoUpscalerStarlightHq {
    ///                 input: InputTopazVideoUpscalerStarlightHq {
    ///                     num_outputs: None,
    ///                     source_video: InputTopazVideoUpscalerStarlightHqSourceVideo::URL {
    ///                         data: InputTopazVideoUpscalerStarlightHqSourceVideoURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     resolution: InputTopazVideoUpscalerStarlightHqResolution::OneThousandEightyP,
    ///                     reduce_sharpening: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_topaz_video_upscaler_starlight_hq(
        &self,
        request: &SubmitBodyTopazVideoUpscalerStarlightHq,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/topaz-video-upscaler-starlight-hq",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Generative diffusion upscaling for AI-generated and archival video with realistic faces, textures, and text.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_topaz_video_upscaler_starlight_precise(
    ///             &SubmitBodyTopazVideoUpscalerStarlightPrecise {
    ///                 input: InputTopazVideoUpscalerStarlightPrecise {
    ///                     num_outputs: None,
    ///                     source_video: InputTopazVideoUpscalerStarlightPreciseSourceVideo::URL {
    ///                         data: InputTopazVideoUpscalerStarlightPreciseSourceVideoURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     resolution:
    ///                         InputTopazVideoUpscalerStarlightPreciseResolution::OneThousandEightyP,
    ///                     reduce_sharpening: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_topaz_video_upscaler_starlight_precise(
        &self,
        request: &SubmitBodyTopazVideoUpscalerStarlightPrecise,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/topaz-video-upscaler-starlight-precise",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Talking video with natural lip-sync and expressive animation.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_veed_fabric10(
    ///             &SubmitBodyVeedFabric10 {
    ///                 input: InputVeedFabric10 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputVeedFabric10AspectRatio::Sixteen9,
    ///                     resolution: InputVeedFabric10Resolution::FourHundredEightyP,
    ///                     start_image: InputVeedFabric10StartImage::URL {
    ///                         data: InputVeedFabric10StartImageURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     audio: InputVeedFabric10Audio::URL {
    ///                         data: InputVeedFabric10AudioURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_veed_fabric10(
        &self,
        request: &SubmitBodyVeedFabric10,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/veed-fabric-10",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Lip-synced talking video from an image and up to five minutes of speech.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_veed_fabric20(
    ///             &SubmitBodyVeedFabric20 {
    ///                 input: InputVeedFabric20 {
    ///                     num_outputs: None,
    ///                     start_image: InputVeedFabric20StartImage::URL {
    ///                         data: InputVeedFabric20StartImageURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     audio: InputVeedFabric20Audio::URL {
    ///                         data: InputVeedFabric20AudioURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     resolution: InputVeedFabric20Resolution::SevenHundredTwentyP,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_veed_fabric20(
        &self,
        request: &SubmitBodyVeedFabric20,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/veed-fabric-20",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Lip-synced talking video from an image and up to 14 seconds of speech, with a prompt that directs emotion, gestures and the camera.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_veed_fabric_h3(
    ///             &SubmitBodyVeedFabricH3 {
    ///                 input: InputVeedFabricH3 {
    ///                     num_outputs: None,
    ///                     start_image: InputVeedFabricH3StartImage::URL {
    ///                         data: InputVeedFabricH3StartImageURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     audio: InputVeedFabricH3Audio::URL {
    ///                         data: InputVeedFabricH3AudioURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     prompt: None,
    ///                     resolution: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_veed_fabric_h3(
        &self,
        request: &SubmitBodyVeedFabricH3,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/veed-fabric-h3",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Remove a video's background and return transparent WebM.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_veed_video_background_removal(
    ///             &SubmitBodyVeedVideoBackgroundRemoval {
    ///                 input: InputVeedVideoBackgroundRemoval {
    ///                     num_outputs: None,
    ///                     source_video: InputVeedVideoBackgroundRemovalSourceVideo::URL {
    ///                         data: InputVeedVideoBackgroundRemovalSourceVideoURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     },
    ///                     subject_is_person: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_veed_video_background_removal(
        &self,
        request: &SubmitBodyVeedVideoBackgroundRemoval,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/veed-video-background-removal",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Hollywood-grade, cinematic video straight from text—your go-to for hero campaigns.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_veo3(
    ///             &SubmitBodyVeo3 {
    ///                 input: InputVeo3 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputVeo3AspectRatio::Sixteen9,
    ///                     resolution: InputVeo3Resolution::SevenHundredTwentyP,
    ///                     duration_ms: 1,
    ///                     generate_audio: None,
    ///                     start_image: None,
    ///                     negative_prompt: None,
    ///                     seed: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_veo3(
        &self,
        request: &SubmitBodyVeo3,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/veo-3",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// For unparalleled detail and nuance, perfect for when your vision requires the best possible quality.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_veo31(
    ///             &SubmitBodyVeo31 {
    ///                 input: InputVeo31 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputVeo31AspectRatio::Sixteen9,
    ///                     resolution: InputVeo31Resolution::SevenHundredTwentyP,
    ///                     duration_ms: None,
    ///                     generate_audio: None,
    ///                     negative_prompt: None,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     source_video: None,
    ///                     images: None,
    ///                     seed: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_veo31(
        &self,
        request: &SubmitBodyVeo31,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/veo-31",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The longest clips in the catalog — up to 16 seconds with native dialogue and sound, from a text prompt, from a start frame, or between a start and end frame
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_vidu_q3(
    ///             &SubmitBodyViduQ3 {
    ///                 input: InputViduQ3 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     seed: None,
    ///                     aspect_ratio: None,
    ///                     resolution: InputViduQ3Resolution::FiveHundredFortyP,
    ///                     duration_ms: 1,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_vidu_q3(
        &self,
        request: &SubmitBodyViduQ3,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/vidu-q3",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Keep up to four subjects consistent across a clip from reference images.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_vidu_q3reference(
    ///             &SubmitBodyViduQ3Reference {
    ///                 input: InputViduQ3Reference {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     seed: None,
    ///                     aspect_ratio: InputViduQ3ReferenceAspectRatio::Sixteen9,
    ///                     resolution: InputViduQ3ReferenceResolution::FiveHundredFortyP,
    ///                     duration_ms: 1,
    ///                     images: vec![InputViduQ3ReferenceImagesItem::URL {
    ///                         data: InputViduQ3ReferenceImagesItemURL {
    ///                             url: "url".to_string(),
    ///                             ..Default::default()
    ///                         },
    ///                     }],
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_vidu_q3reference(
        &self,
        request: &SubmitBodyViduQ3Reference,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/vidu-q3-reference",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Wan 2.7 video with native audio — from a text prompt, from a first frame with an optional last frame, or from reference images that keep subjects consistent
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_wan27(
    ///             &SubmitBodyWan27 {
    ///                 input: InputWan27 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     negative_prompt: None,
    ///                     seed: None,
    ///                     aspect_ratio: None,
    ///                     resolution: InputWan27Resolution::SevenHundredTwentyP,
    ///                     duration_ms: 1,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     images: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_wan27(
        &self,
        request: &SubmitBodyWan27,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/wan-2-7",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Wan 3.0 video with native audio, up to 30 seconds in one shot — from a text prompt, from a first frame with an optional last frame, or from reference images that keep subjects consistent
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_wan30(
    ///             &SubmitBodyWan30 {
    ///                 input: InputWan30 {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputWan30AspectRatio::Adaptive,
    ///                     resolution: InputWan30Resolution::FourHundredEightyP,
    ///                     duration_ms: 1,
    ///                     generate_audio: None,
    ///                     seed: None,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     images: None,
    ///                     videos: None,
    ///                     audios: None,
    ///                     quality: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_wan30(
        &self,
        request: &SubmitBodyWan30,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/wan-3-0",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Deprecated: run `flux-kontext` with `input.quality` `max` instead.
    ///
    /// Highest-fidelity reference-image support for complex, multi-element scenes and perfectly matched branded visuals.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux_kontext_max(
    ///             &SubmitBodyFluxKontextMax {
    ///                 input: InputFluxKontextMax {
    ///                     prompt: "prompt".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux_kontext_max(
        &self,
        request: &SubmitBodyFluxKontextMax,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux-kontext-max",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Deprecated: run `flux-kontext` with `input.quality` `pro` instead.
    ///
    /// Reference-image support for character, brand, or style consistency.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux_kontext_pro(
    ///             &SubmitBodyFluxKontextPro {
    ///                 input: InputFluxKontextPro {
    ///                     prompt: "prompt".to_string(),
    ///                     ..Default::default()
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux_kontext_pro(
        &self,
        request: &SubmitBodyFluxKontextPro,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux-kontext-pro",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Deprecated: run `flux2` with `input.quality` `flex` instead.
    ///
    /// The tunable Flux.2 tier — trade denoising steps against speed per generation.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux2flex(
    ///             &SubmitBodyFlux2Flex {
    ///                 input: InputFlux2Flex {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputFlux2FlexAspectRatio::Sixteen9,
    ///                     images: None,
    ///                     output_format: None,
    ///                     seed: None,
    ///                     guidance: None,
    ///                     steps: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux2flex(
        &self,
        request: &SubmitBodyFlux2Flex,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux2-flex",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Deprecated: run `flux2` with `input.quality` `max` instead.
    ///
    /// The top Flux.2 tier, for realism and precision in final deliverables.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux2max(
    ///             &SubmitBodyFlux2Max {
    ///                 input: InputFlux2Max {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputFlux2MaxAspectRatio::Sixteen9,
    ///                     images: None,
    ///                     output_format: None,
    ///                     seed: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux2max(
        &self,
        request: &SubmitBodyFlux2Max,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux2-max",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Deprecated: run `flux2` with `input.quality` `pro` instead.
    ///
    /// The everyday Flux.2 tier — style transfer and sequential edits that hold together across passes.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_flux2pro(
    ///             &SubmitBodyFlux2Pro {
    ///                 input: InputFlux2Pro {
    ///                     prompt: "prompt".to_string(),
    ///                     num_outputs: None,
    ///                     enhance_prompt: None,
    ///                     aspect_ratio: InputFlux2ProAspectRatio::Sixteen9,
    ///                     images: None,
    ///                     output_format: None,
    ///                     seed: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_flux2pro(
        &self,
        request: &SubmitBodyFlux2Pro,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/flux2-pro",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Deprecated: run `seedance-20` with `input.quality` `mini` instead.
    ///
    /// The lightest Seedance tier — short reference-driven clips at 480p and 720p.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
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
    ///         .jobs
    ///         .submit_seedance20mini(
    ///             &SubmitBodySeedance20Mini {
    ///                 input: InputSeedance20Mini {
    ///                     num_outputs: None,
    ///                     prompt: "prompt".to_string(),
    ///                     aspect_ratio: InputSeedance20MiniAspectRatio::One1,
    ///                     resolution: InputSeedance20MiniResolution::FourHundredEightyP,
    ///                     duration_ms: 1,
    ///                     start_image: None,
    ///                     end_image: None,
    ///                     images: None,
    ///                     videos: None,
    ///                     audios: None,
    ///                 },
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit_seedance20mini(
        &self,
        request: &SubmitBodySeedance20Mini,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                "models/seedance-20-mini",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Runs any model in the catalog by its public id, with `input` passed through untyped — the same call the typed operations below make, minus the compile-time schema.
    ///
    /// Reach for it when the model is not known ahead of time: a client generated before a model shipped can still run it, and an id read from `GET /v3/models` at runtime needs no regeneration. Prefer the typed operation whenever your client already has one — `input` here is validated against the same published schema (`GET /v3/models/{model}`), so a bad field is a `400` at submit rather than an error before the call.
    ///
    /// Submits an asynchronous job and returns `202` with a job id. Fetch the result at `GET /v3/jobs/{job_id}` — each item in its `outputs[]` follows the `OutputItem` schema — or track progress via `GET /v3/jobs/{job_id}/status` / the SSE stream at `GET /v3/jobs/{job_id}/stream`.
    ///
    /// # Arguments
    ///
    /// * `model` - The model's public id (`GET /v3/models`).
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
    ///         .jobs
    ///         .submit(
    ///             &"model".to_string(),
    ///             &SubmitBody {
    ///                 input: HashMap::from([("key".to_string(), serde_json::json!("value"))]),
    ///                 webhook: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn submit(
        &self,
        model: &str,
        request: &SubmitBody,
        options: Option<RequestOptions>,
    ) -> Result<SubmitResponse, ApiError> {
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
                &format!("models/{}", model),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
