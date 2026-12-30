use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct KeysClient {
    pub http_client: HttpClient,
}

impl KeysClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// List visible API keys for a workspace (metadata only).
    ///
    /// Workspace-bound API keys are restricted to their own workspace and receive
    /// 403 if a different `workspace_id` is requested.
    ///
    /// # Arguments
    ///
    /// * `workspace_id` - List keys of this workspace; omitted means the authenticating credential's workspace. Workspace-bound API keys may only list keys in their own workspace (other workspace IDs return 403).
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
    ///         .keys
    ///         .list(
    ///             &KeysListQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &KeysListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<KeyListResponse, ApiError> {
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
                "keys",
                None,
                QueryBuilder::new()
                    .serialize("workspace_id", request.workspace_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Revoke a key, so it no longer authenticates.
    ///
    /// Revoking a key also disables the webhook endpoint and the log drains the
    /// key last changed: each reads `enabled: false` until you enable it again.
    /// Re-enable a log drain with a PATCH that sends your own `url`, `headers` and
    /// `secret` with `enabled: true`: the revoked key may have set all three, and
    /// reads never return the header values or the secret. Re-enable the
    /// webhook endpoint with a PUT whose `url` you choose, because the stored
    /// `url` may be the one the revoked key set.
    ///
    /// Workspace-bound API keys may only revoke keys bound to their own workspace;
    /// attempting to revoke a key in another workspace or an unbound personal key
    /// returns 404.
    ///
    /// # Arguments
    ///
    /// * `key_id` - The key's public identifier.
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
    ///     client.keys.revoke(&"key_id".to_string(), None).await;
    /// }
    /// ```
    pub async fn revoke(
        &self,
        key_id: &str,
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
                &format!("keys/{}", key_id),
                None,
                None,
                options,
            )
            .await
    }
}
