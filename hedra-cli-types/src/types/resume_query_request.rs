pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for resume
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ResumeQueryRequest {
    /// The instance's replica number, from 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replica: Option<i64>,
}

impl ResumeQueryRequest {
    pub fn builder() -> ResumeQueryRequestBuilder {
        <ResumeQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ResumeQueryRequestBuilder {
    replica: Option<i64>,
}

impl ResumeQueryRequestBuilder {
    pub fn replica(mut self, value: i64) -> Self {
        self.replica = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ResumeQueryRequest`].
    pub fn build(self) -> Result<ResumeQueryRequest, BuildError> {
        Ok(ResumeQueryRequest {
            replica: self.replica,
        })
    }
}

