pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SubmitBodyKlingV4Flash {
    #[serde(default)]
    pub input: InputKlingV4Flash,
    /// URL to receive a signed completion webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

impl SubmitBodyKlingV4Flash {
    pub fn builder() -> SubmitBodyKlingV4FlashBuilder {
        <SubmitBodyKlingV4FlashBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitBodyKlingV4FlashBuilder {
    input: Option<InputKlingV4Flash>,
    webhook: Option<String>,
}

impl SubmitBodyKlingV4FlashBuilder {
    pub fn input(mut self, value: InputKlingV4Flash) -> Self {
        self.input = Some(value);
        self
    }

    pub fn webhook(mut self, value: impl Into<String>) -> Self {
        self.webhook = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitBodyKlingV4Flash`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input`](SubmitBodyKlingV4FlashBuilder::input)
    pub fn build(self) -> Result<SubmitBodyKlingV4Flash, BuildError> {
        Ok(SubmitBodyKlingV4Flash {
            input: self.input.ok_or_else(|| BuildError::missing_field("input"))?,
            webhook: self.webhook,
        })
    }
}

