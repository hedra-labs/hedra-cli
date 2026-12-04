pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Output resolution.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum InputMagi2Resolution {
    #[serde(rename = "1080p")]
    OneThousandEightyP,
}
impl fmt::Display for InputMagi2Resolution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::OneThousandEightyP => "1080p",
        };
        write!(f, "{}", s)
    }
}
