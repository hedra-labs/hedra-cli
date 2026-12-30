pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "pricing_class")]
#[non_exhaustive]
pub enum SandboxListedGpuOffersItem {
        #[serde(rename = "on_demand")]
        #[non_exhaustive]
        OnDemand {
            #[serde(default)]
            #[serde(with = "crate::core::number_serializers")]
            usd_per_gpu_hour: f64,
            #[serde(skip_serializing_if = "Option::is_none")]
            included_per_gpu: Option<SandboxGpuIncluded>,
        },

        #[serde(rename = "spot")]
        #[non_exhaustive]
        Spot {
            #[serde(default)]
            #[serde(with = "crate::core::number_serializers")]
            usd_per_gpu_hour: f64,
            #[serde(skip_serializing_if = "Option::is_none")]
            included_per_gpu: Option<SandboxGpuIncluded>,
        },

        /// Catch-all variant for unrecognized discriminant values.
        /// If the server sends a discriminant not recognized by the current SDK
        /// version, the raw payload is captured here so callers can still inspect it.
        #[serde(untagged)]
        __Unknown(serde_json::Value),
}

impl SandboxListedGpuOffersItem {
    pub fn on_demand(usd_per_gpu_hour: f64) -> Self {
        Self::OnDemand { usd_per_gpu_hour, included_per_gpu: None }
    }

    pub fn spot(usd_per_gpu_hour: f64) -> Self {
        Self::Spot { usd_per_gpu_hour, included_per_gpu: None }
    }

    pub fn on_demand_with_included_per_gpu(usd_per_gpu_hour: f64, included_per_gpu: SandboxGpuIncluded) -> Self {
        Self::OnDemand { usd_per_gpu_hour, included_per_gpu: Some(included_per_gpu) }
    }

    pub fn spot_with_included_per_gpu(usd_per_gpu_hour: f64, included_per_gpu: SandboxGpuIncluded) -> Self {
        Self::Spot { usd_per_gpu_hour, included_per_gpu: Some(included_per_gpu) }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
