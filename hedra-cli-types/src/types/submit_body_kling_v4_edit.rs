pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SubmitBodyKlingV4Edit {
    pub input: InputKlingV4Edit,
    /// URL to receive a signed completion webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

impl SubmitBodyKlingV4Edit {
    pub fn builder() -> SubmitBodyKlingV4EditBuilder {
        <SubmitBodyKlingV4EditBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitBodyKlingV4EditBuilder {
    input: Option<InputKlingV4Edit>,
    webhook: Option<String>,
}

impl SubmitBodyKlingV4EditBuilder {
    pub fn input(mut self, value: InputKlingV4Edit) -> Self {
        self.input = Some(value);
        self
    }

    pub fn webhook(mut self, value: impl Into<String>) -> Self {
        self.webhook = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitBodyKlingV4Edit`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input`](SubmitBodyKlingV4EditBuilder::input)
    pub fn build(self) -> Result<SubmitBodyKlingV4Edit, BuildError> {
        Ok(SubmitBodyKlingV4Edit {
            input: self.input.ok_or_else(|| BuildError::missing_field("input"))?,
            webhook: self.webhook,
        })
    }
}

