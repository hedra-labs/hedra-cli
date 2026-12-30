pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Request for session (body + query parameters)
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SessionRequest {
    /// The instance's replica number, from 0.
    #[serde(skip)]
    pub replica: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<CreateSandboxSessionRequest>,
}

impl SessionRequest {
    pub fn builder() -> SessionRequestBuilder {
        <SessionRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SessionRequestBuilder {
    replica: Option<i64>,
    body: Option<CreateSandboxSessionRequest>,
}

impl SessionRequestBuilder {
    pub fn replica(mut self, value: i64) -> Self {
        self.replica = Some(value);
        self
    }

    pub fn body(mut self, value: CreateSandboxSessionRequest) -> Self {
        self.body = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SessionRequest`].
    pub fn build(self) -> Result<SessionRequest, BuildError> {
        Ok(SessionRequest {
            replica: self.replica,
            body: self.body,
        })
    }
}

