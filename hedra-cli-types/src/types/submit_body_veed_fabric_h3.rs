pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SubmitBodyVeedFabricH3 {
    pub input: InputVeedFabricH3,
    /// URL to receive a signed completion webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

impl SubmitBodyVeedFabricH3 {
    pub fn builder() -> SubmitBodyVeedFabricH3Builder {
        <SubmitBodyVeedFabricH3Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitBodyVeedFabricH3Builder {
    input: Option<InputVeedFabricH3>,
    webhook: Option<String>,
}

impl SubmitBodyVeedFabricH3Builder {
    pub fn input(mut self, value: InputVeedFabricH3) -> Self {
        self.input = Some(value);
        self
    }

    pub fn webhook(mut self, value: impl Into<String>) -> Self {
        self.webhook = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitBodyVeedFabricH3`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input`](SubmitBodyVeedFabricH3Builder::input)
    pub fn build(self) -> Result<SubmitBodyVeedFabricH3, BuildError> {
        Ok(SubmitBodyVeedFabricH3 {
            input: self.input.ok_or_else(|| BuildError::missing_field("input"))?,
            webhook: self.webhook,
        })
    }
}

