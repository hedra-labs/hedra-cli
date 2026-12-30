pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "status")]
#[non_exhaustive]
pub enum SandboxGpuPriceListResponseDataItem {
        #[serde(rename = "listed")]
        #[non_exhaustive]
        Listed {
            #[serde(default)]
            gpu_model: String,
            #[serde(default)]
            offers: Vec<SandboxListedGpuOffersItem>,
        },

        #[serde(rename = "preview")]
        #[non_exhaustive]
        Preview {
            #[serde(default)]
            gpu_model: String,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl SandboxGpuPriceListResponseDataItem {
    pub fn listed(gpu_model: String, offers: Vec<SandboxListedGpuOffersItem>) -> Self {
        Self::Listed { gpu_model, offers }
    }

    pub fn preview(gpu_model: String) -> Self {
        Self::Preview { gpu_model }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
