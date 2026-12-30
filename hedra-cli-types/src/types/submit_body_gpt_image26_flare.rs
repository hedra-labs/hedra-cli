pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SubmitBodyGptImage26Flare {
    pub input: InputGptImage26Flare,
    /// URL to receive a signed completion webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

impl SubmitBodyGptImage26Flare {
    pub fn builder() -> SubmitBodyGptImage26FlareBuilder {
        <SubmitBodyGptImage26FlareBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitBodyGptImage26FlareBuilder {
    input: Option<InputGptImage26Flare>,
    webhook: Option<String>,
}

impl SubmitBodyGptImage26FlareBuilder {
    pub fn input(mut self, value: InputGptImage26Flare) -> Self {
        self.input = Some(value);
        self
    }

    pub fn webhook(mut self, value: impl Into<String>) -> Self {
        self.webhook = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitBodyGptImage26Flare`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input`](SubmitBodyGptImage26FlareBuilder::input)
    pub fn build(self) -> Result<SubmitBodyGptImage26Flare, BuildError> {
        Ok(SubmitBodyGptImage26Flare {
            input: self.input.ok_or_else(|| BuildError::missing_field("input"))?,
            webhook: self.webhook,
        })
    }
}

