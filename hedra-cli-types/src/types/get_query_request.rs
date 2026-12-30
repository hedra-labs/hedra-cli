pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for get
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetQueryRequest {
    /// Optional long-poll duration in seconds (0 to 30) to wait for a starting sandbox to transition before answering.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait_seconds: Option<f64>,
}

impl GetQueryRequest {
    pub fn builder() -> GetQueryRequestBuilder {
        <GetQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetQueryRequestBuilder {
    wait_seconds: Option<f64>,
}

impl GetQueryRequestBuilder {
    pub fn wait_seconds(mut self, value: f64) -> Self {
        self.wait_seconds = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetQueryRequest`].
    pub fn build(self) -> Result<GetQueryRequest, BuildError> {
        Ok(GetQueryRequest {
            wait_seconds: self.wait_seconds,
        })
    }
}

