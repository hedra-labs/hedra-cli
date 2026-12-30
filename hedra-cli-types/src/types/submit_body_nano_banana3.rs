pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SubmitBodyNanoBanana3 {
    pub input: InputNanoBanana3,
    /// URL to receive a signed completion webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

impl SubmitBodyNanoBanana3 {
    pub fn builder() -> SubmitBodyNanoBanana3Builder {
        <SubmitBodyNanoBanana3Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitBodyNanoBanana3Builder {
    input: Option<InputNanoBanana3>,
    webhook: Option<String>,
}

impl SubmitBodyNanoBanana3Builder {
    pub fn input(mut self, value: InputNanoBanana3) -> Self {
        self.input = Some(value);
        self
    }

    pub fn webhook(mut self, value: impl Into<String>) -> Self {
        self.webhook = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitBodyNanoBanana3`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input`](SubmitBodyNanoBanana3Builder::input)
    pub fn build(self) -> Result<SubmitBodyNanoBanana3, BuildError> {
        Ok(SubmitBodyNanoBanana3 {
            input: self.input.ok_or_else(|| BuildError::missing_field("input"))?,
            webhook: self.webhook,
        })
    }
}

