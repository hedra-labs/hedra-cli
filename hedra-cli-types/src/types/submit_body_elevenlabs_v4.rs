pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SubmitBodyElevenlabsV4 {
    #[serde(default)]
    pub input: InputElevenlabsV4,
    /// URL to receive a signed completion webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

impl SubmitBodyElevenlabsV4 {
    pub fn builder() -> SubmitBodyElevenlabsV4Builder {
        <SubmitBodyElevenlabsV4Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitBodyElevenlabsV4Builder {
    input: Option<InputElevenlabsV4>,
    webhook: Option<String>,
}

impl SubmitBodyElevenlabsV4Builder {
    pub fn input(mut self, value: InputElevenlabsV4) -> Self {
        self.input = Some(value);
        self
    }

    pub fn webhook(mut self, value: impl Into<String>) -> Self {
        self.webhook = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitBodyElevenlabsV4`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input`](SubmitBodyElevenlabsV4Builder::input)
    pub fn build(self) -> Result<SubmitBodyElevenlabsV4, BuildError> {
        Ok(SubmitBodyElevenlabsV4 {
            input: self.input.ok_or_else(|| BuildError::missing_field("input"))?,
            webhook: self.webhook,
        })
    }
}

