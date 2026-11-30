pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SubmitBodyKlingV4 {
    pub input: InputKlingV4,
    /// URL to receive a signed completion webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

impl SubmitBodyKlingV4 {
    pub fn builder() -> SubmitBodyKlingV4Builder {
        <SubmitBodyKlingV4Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitBodyKlingV4Builder {
    input: Option<InputKlingV4>,
    webhook: Option<String>,
}

impl SubmitBodyKlingV4Builder {
    pub fn input(mut self, value: InputKlingV4) -> Self {
        self.input = Some(value);
        self
    }

    pub fn webhook(mut self, value: impl Into<String>) -> Self {
        self.webhook = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitBodyKlingV4`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input`](SubmitBodyKlingV4Builder::input)
    pub fn build(self) -> Result<SubmitBodyKlingV4, BuildError> {
        Ok(SubmitBodyKlingV4 {
            input: self.input.ok_or_else(|| BuildError::missing_field("input"))?,
            webhook: self.webhook,
        })
    }
}

