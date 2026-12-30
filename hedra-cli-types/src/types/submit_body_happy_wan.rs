pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SubmitBodyHappyWan {
    pub input: InputHappyWan,
    /// URL to receive a signed completion webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

impl SubmitBodyHappyWan {
    pub fn builder() -> SubmitBodyHappyWanBuilder {
        <SubmitBodyHappyWanBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitBodyHappyWanBuilder {
    input: Option<InputHappyWan>,
    webhook: Option<String>,
}

impl SubmitBodyHappyWanBuilder {
    pub fn input(mut self, value: InputHappyWan) -> Self {
        self.input = Some(value);
        self
    }

    pub fn webhook(mut self, value: impl Into<String>) -> Self {
        self.webhook = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitBodyHappyWan`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input`](SubmitBodyHappyWanBuilder::input)
    pub fn build(self) -> Result<SubmitBodyHappyWan, BuildError> {
        Ok(SubmitBodyHappyWan {
            input: self.input.ok_or_else(|| BuildError::missing_field("input"))?,
            webhook: self.webhook,
        })
    }
}

