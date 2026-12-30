pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A scope a v3 session asks for; each opens the broker streams named.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SandboxSessionScope {
    SandboxRead,
    SandboxWrite,
    SandboxExec,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SandboxSessionScope {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SandboxRead => serializer.serialize_str("sandbox:read"),
            Self::SandboxWrite => serializer.serialize_str("sandbox:write"),
            Self::SandboxExec => serializer.serialize_str("sandbox:exec"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SandboxSessionScope {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "sandbox:read" => Ok(Self::SandboxRead),
            "sandbox:write" => Ok(Self::SandboxWrite),
            "sandbox:exec" => Ok(Self::SandboxExec),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SandboxSessionScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SandboxRead => write!(f, "sandbox:read"),
            Self::SandboxWrite => write!(f, "sandbox:write"),
            Self::SandboxExec => write!(f, "sandbox:exec"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
