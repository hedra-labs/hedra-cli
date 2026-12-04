pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A GPU model as spot capacity: what a create with `spot` gets.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SandboxGpuSpot {
    /// One GPU-hour on spot capacity at your workspace's price, after its discount on the spot price.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub usd_per_gpu_hour: f64,
    /// Whether one more spot sandbox of this model fits in the spot GPUs free right now on spot machines already launched; null when that is unknown. Spot machines are launched when a spot sandbox waits for one, so `false` does not refuse a create: the sandbox waits `starting` while one is launched, and fails `no_capacity` if none can be launched in time. `true` promises no more than the model's `available` does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available: Option<bool>,
    /// The GPU counts per instance that the spot pools serving this model offer, ascending; null when unknown. It reads as the model's `gpu_counts` does: a listed count can still wait for a spot machine to be launched, and fail `no_capacity`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu_counts: Option<Vec<i64>>,
    /// Whether a spot sandbox of this model created with `ports` gets an `internet_url`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub internet: Option<bool>,
    /// Whether a spot sandbox of this model may name `secrets` or reference a saved Secret from `env`; null when that is unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secrets_supported: Option<bool>,
}

impl SandboxGpuSpot {
    pub fn builder() -> SandboxGpuSpotBuilder {
        <SandboxGpuSpotBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SandboxGpuSpotBuilder {
    usd_per_gpu_hour: Option<f64>,
    available: Option<bool>,
    gpu_counts: Option<Vec<i64>>,
    internet: Option<bool>,
    secrets_supported: Option<bool>,
}

impl SandboxGpuSpotBuilder {
    pub fn usd_per_gpu_hour(mut self, value: f64) -> Self {
        self.usd_per_gpu_hour = Some(value);
        self
    }

    pub fn available(mut self, value: bool) -> Self {
        self.available = Some(value);
        self
    }

    pub fn gpu_counts(mut self, value: Vec<i64>) -> Self {
        self.gpu_counts = Some(value);
        self
    }

    pub fn internet(mut self, value: bool) -> Self {
        self.internet = Some(value);
        self
    }

    pub fn secrets_supported(mut self, value: bool) -> Self {
        self.secrets_supported = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SandboxGpuSpot`].
    /// This method will fail if any of the following fields are not set:
    /// - [`usd_per_gpu_hour`](SandboxGpuSpotBuilder::usd_per_gpu_hour)
    pub fn build(self) -> Result<SandboxGpuSpot, BuildError> {
        Ok(SandboxGpuSpot {
            usd_per_gpu_hour: self.usd_per_gpu_hour.ok_or_else(|| BuildError::missing_field("usd_per_gpu_hour"))?,
            available: self.available,
            gpu_counts: self.gpu_counts,
            internet: self.internet,
            secrets_supported: self.secrets_supported,
        })
    }
}
