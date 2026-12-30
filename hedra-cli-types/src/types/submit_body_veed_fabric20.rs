pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SubmitBodyVeedFabric20 {
    pub input: InputVeedFabric20,
    /// URL to receive a signed completion webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

impl SubmitBodyVeedFabric20 {
    pub fn builder() -> SubmitBodyVeedFabric20Builder {
        <SubmitBodyVeedFabric20Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitBodyVeedFabric20Builder {
    input: Option<InputVeedFabric20>,
    webhook: Option<String>,
}

impl SubmitBodyVeedFabric20Builder {
    pub fn input(mut self, value: InputVeedFabric20) -> Self {
        self.input = Some(value);
        self
    }

    pub fn webhook(mut self, value: impl Into<String>) -> Self {
        self.webhook = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitBodyVeedFabric20`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input`](SubmitBodyVeedFabric20Builder::input)
    pub fn build(self) -> Result<SubmitBodyVeedFabric20, BuildError> {
        Ok(SubmitBodyVeedFabric20 {
            input: self.input.ok_or_else(|| BuildError::missing_field("input"))?,
            webhook: self.webhook,
        })
    }
}

