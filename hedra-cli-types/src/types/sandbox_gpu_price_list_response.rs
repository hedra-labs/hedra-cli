pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SandboxGpuPriceListResponse {
    /// Every GPU model with a list price, then the previews.
    #[serde(default)]
    pub data: Vec<SandboxGpuPriceListResponseDataItem>,
    /// Opaque cursor for the next page, or null when this response completes the list. Always present. Endpoints that serve the whole collection at once always return null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

impl SandboxGpuPriceListResponse {
    pub fn builder() -> SandboxGpuPriceListResponseBuilder {
        <SandboxGpuPriceListResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SandboxGpuPriceListResponseBuilder {
    data: Option<Vec<SandboxGpuPriceListResponseDataItem>>,
    next_cursor: Option<String>,
}

impl SandboxGpuPriceListResponseBuilder {
    pub fn data(mut self, value: Vec<SandboxGpuPriceListResponseDataItem>) -> Self {
        self.data = Some(value);
        self
    }

    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SandboxGpuPriceListResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](SandboxGpuPriceListResponseBuilder::data)
    pub fn build(self) -> Result<SandboxGpuPriceListResponse, BuildError> {
        Ok(SandboxGpuPriceListResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
            next_cursor: self.next_cursor,
        })
    }
}
