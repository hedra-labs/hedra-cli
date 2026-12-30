pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SubmitBodyKlingV45Preview {
    pub input: InputKlingV45Preview,
    /// URL to receive a signed completion webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

impl SubmitBodyKlingV45Preview {
    pub fn builder() -> SubmitBodyKlingV45PreviewBuilder {
        <SubmitBodyKlingV45PreviewBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitBodyKlingV45PreviewBuilder {
    input: Option<InputKlingV45Preview>,
    webhook: Option<String>,
}

impl SubmitBodyKlingV45PreviewBuilder {
    pub fn input(mut self, value: InputKlingV45Preview) -> Self {
        self.input = Some(value);
        self
    }

    pub fn webhook(mut self, value: impl Into<String>) -> Self {
        self.webhook = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitBodyKlingV45Preview`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input`](SubmitBodyKlingV45PreviewBuilder::input)
    pub fn build(self) -> Result<SubmitBodyKlingV45Preview, BuildError> {
        Ok(SubmitBodyKlingV45Preview {
            input: self.input.ok_or_else(|| BuildError::missing_field("input"))?,
            webhook: self.webhook,
        })
    }
}

