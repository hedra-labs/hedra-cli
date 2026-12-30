pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// What happened to an instance. `created`: the instance was created.
/// `fork`: the instance was forked or a forked copy ended before starting.
/// `waiting`: no machine could take it yet, such as while Hedra launches a
/// spot machine for it. `scheduled`: Hedra placed it on a machine.
/// `image_pulled`: the machine pulled its image, or already held it.
/// `started`: its container started. `ready`: its container passed its
/// health check. `draining`: its machine is being drained. `stopping`: it
/// began stopping. An instance need not record every kind, and a restart or
/// a replacement records `waiting` to `ready` again.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SandboxEventKind {
    Created,
    Fork,
    Waiting,
    Scheduled,
    ImagePulled,
    Started,
    Ready,
    Draining,
    Stopping,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SandboxEventKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Created => serializer.serialize_str("created"),
            Self::Fork => serializer.serialize_str("fork"),
            Self::Waiting => serializer.serialize_str("waiting"),
            Self::Scheduled => serializer.serialize_str("scheduled"),
            Self::ImagePulled => serializer.serialize_str("image_pulled"),
            Self::Started => serializer.serialize_str("started"),
            Self::Ready => serializer.serialize_str("ready"),
            Self::Draining => serializer.serialize_str("draining"),
            Self::Stopping => serializer.serialize_str("stopping"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SandboxEventKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "created" => Ok(Self::Created),
            "fork" => Ok(Self::Fork),
            "waiting" => Ok(Self::Waiting),
            "scheduled" => Ok(Self::Scheduled),
            "image_pulled" => Ok(Self::ImagePulled),
            "started" => Ok(Self::Started),
            "ready" => Ok(Self::Ready),
            "draining" => Ok(Self::Draining),
            "stopping" => Ok(Self::Stopping),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SandboxEventKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Created => write!(f, "created"),
            Self::Fork => write!(f, "fork"),
            Self::Waiting => write!(f, "waiting"),
            Self::Scheduled => write!(f, "scheduled"),
            Self::ImagePulled => write!(f, "image_pulled"),
            Self::Started => write!(f, "started"),
            Self::Ready => write!(f, "ready"),
            Self::Draining => write!(f, "draining"),
            Self::Stopping => write!(f, "stopping"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
