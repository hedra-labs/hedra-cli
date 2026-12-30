pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for pause
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PauseQueryRequest {
    /// The instance's replica number, from 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replica: Option<i64>,
}

impl PauseQueryRequest {
    pub fn builder() -> PauseQueryRequestBuilder {
        <PauseQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PauseQueryRequestBuilder {
    replica: Option<i64>,
}

impl PauseQueryRequestBuilder {
    pub fn replica(mut self, value: i64) -> Self {
        self.replica = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PauseQueryRequest`].
    pub fn build(self) -> Result<PauseQueryRequest, BuildError> {
        Ok(PauseQueryRequest {
            replica: self.replica,
        })
    }
}

