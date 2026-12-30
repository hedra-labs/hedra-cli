pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// What the session may open. Send no body, or leave out `scopes`, for
/// every scope the key holds.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateSandboxSessionRequest {
    /// The scopes to mint, each within the key's: `sandbox:read` for `Logs`, `sandbox:write` for `PortForward` with `sandboxes:write`, and `sandbox:exec` for `Exec` and `Invoke` with `sandboxes:exec`. A scope the key lacks answers HTTP 403 `PERMISSION_DENIED`. Leave it out to mint every scope the key holds. A session with `sandbox:write` or `sandbox:exec` resumes a paused sandbox; one with `sandbox:read` alone does not, so ask for `["sandbox:read"]` to read logs without resuming it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<SandboxSessionScope>>,
}

impl CreateSandboxSessionRequest {
    pub fn builder() -> CreateSandboxSessionRequestBuilder {
        <CreateSandboxSessionRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSandboxSessionRequestBuilder {
    scopes: Option<Vec<SandboxSessionScope>>,
}

impl CreateSandboxSessionRequestBuilder {
    pub fn scopes(mut self, value: Vec<SandboxSessionScope>) -> Self {
        self.scopes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateSandboxSessionRequest`].
    pub fn build(self) -> Result<CreateSandboxSessionRequest, BuildError> {
        Ok(CreateSandboxSessionRequest {
            scopes: self.scopes,
        })
    }
}
