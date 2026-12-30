pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Spot capacity options for this launch.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SandboxSpot {
    /// Omit or use global for automatic placement, which can choose any listed region, including outside the United States. For B300 Spot, choose a region from spot.regional_usd_per_gpu_hour on GET /sandboxes/gpus to require that region even on retries. If unavailable, the launch fails. A routed sandbox name (created with `ports`) stays pinned to its existing region across recreates on the same GPU model and pricing class; requesting a different region for a pinned name returns 409 `ALREADY_EXISTS` — use the pinned region, omit `spot.region`, or choose a new sandbox name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<SandboxSpotRegion>,
}

impl SandboxSpot {
    pub fn builder() -> SandboxSpotBuilder {
        <SandboxSpotBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SandboxSpotBuilder {
    region: Option<SandboxSpotRegion>,
}

impl SandboxSpotBuilder {
    pub fn region(mut self, value: SandboxSpotRegion) -> Self {
        self.region = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SandboxSpot`].
    pub fn build(self) -> Result<SandboxSpot, BuildError> {
        Ok(SandboxSpot {
            region: self.region,
        })
    }
}
