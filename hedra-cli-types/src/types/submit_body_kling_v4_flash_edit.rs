pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SubmitBodyKlingV4FlashEdit {
    pub input: InputKlingV4FlashEdit,
    /// URL to receive a signed completion webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

impl SubmitBodyKlingV4FlashEdit {
    pub fn builder() -> SubmitBodyKlingV4FlashEditBuilder {
        <SubmitBodyKlingV4FlashEditBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitBodyKlingV4FlashEditBuilder {
    input: Option<InputKlingV4FlashEdit>,
    webhook: Option<String>,
}

impl SubmitBodyKlingV4FlashEditBuilder {
    pub fn input(mut self, value: InputKlingV4FlashEdit) -> Self {
        self.input = Some(value);
        self
    }

    pub fn webhook(mut self, value: impl Into<String>) -> Self {
        self.webhook = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitBodyKlingV4FlashEdit`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input`](SubmitBodyKlingV4FlashEditBuilder::input)
    pub fn build(self) -> Result<SubmitBodyKlingV4FlashEdit, BuildError> {
        Ok(SubmitBodyKlingV4FlashEdit {
            input: self.input.ok_or_else(|| BuildError::missing_field("input"))?,
            webhook: self.webhook,
        })
    }
}

