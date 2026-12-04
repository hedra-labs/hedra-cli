pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A sandbox on spot capacity. It has no fields yet: an object, so that a
/// later option, such as the most you would pay, is a field of it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SandboxSpot {
}

impl SandboxSpot {
    pub fn builder() -> SandboxSpotBuilder {
        <SandboxSpotBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SandboxSpotBuilder {
}

impl SandboxSpotBuilder {

    /// Consumes the builder and constructs a [`SandboxSpot`].
    pub fn build(self) -> Result<SandboxSpot, BuildError> {
        Ok(SandboxSpot {
        })
    }
}
