pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SubmitBodyMuseVideo2 {
    pub input: InputMuseVideo2,
    /// URL to receive a signed completion webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

impl SubmitBodyMuseVideo2 {
    pub fn builder() -> SubmitBodyMuseVideo2Builder {
        <SubmitBodyMuseVideo2Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitBodyMuseVideo2Builder {
    input: Option<InputMuseVideo2>,
    webhook: Option<String>,
}

impl SubmitBodyMuseVideo2Builder {
    pub fn input(mut self, value: InputMuseVideo2) -> Self {
        self.input = Some(value);
        self
    }

    pub fn webhook(mut self, value: impl Into<String>) -> Self {
        self.webhook = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitBodyMuseVideo2`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input`](SubmitBodyMuseVideo2Builder::input)
    pub fn build(self) -> Result<SubmitBodyMuseVideo2, BuildError> {
        Ok(SubmitBodyMuseVideo2 {
            input: self.input.ok_or_else(|| BuildError::missing_field("input"))?,
            webhook: self.webhook,
        })
    }
}

