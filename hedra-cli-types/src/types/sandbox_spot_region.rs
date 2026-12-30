pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SandboxSpotRegion {
    Global,
    UsWest2,
    ApSouth2,
    ApSoutheast5,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SandboxSpotRegion {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Global => serializer.serialize_str("global"),
            Self::UsWest2 => serializer.serialize_str("us-west-2"),
            Self::ApSouth2 => serializer.serialize_str("ap-south-2"),
            Self::ApSoutheast5 => serializer.serialize_str("ap-southeast-5"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SandboxSpotRegion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "global" => Ok(Self::Global),
            "us-west-2" => Ok(Self::UsWest2),
            "ap-south-2" => Ok(Self::ApSouth2),
            "ap-southeast-5" => Ok(Self::ApSoutheast5),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SandboxSpotRegion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Global => write!(f, "global"),
            Self::UsWest2 => write!(f, "us-west-2"),
            Self::ApSouth2 => write!(f, "ap-south-2"),
            Self::ApSoutheast5 => write!(f, "ap-southeast-5"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
