pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SubmitBodyGptImage26Sunburst {
    pub input: InputGptImage26Sunburst,
    /// URL to receive a signed completion webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

impl SubmitBodyGptImage26Sunburst {
    pub fn builder() -> SubmitBodyGptImage26SunburstBuilder {
        <SubmitBodyGptImage26SunburstBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitBodyGptImage26SunburstBuilder {
    input: Option<InputGptImage26Sunburst>,
    webhook: Option<String>,
}

impl SubmitBodyGptImage26SunburstBuilder {
    pub fn input(mut self, value: InputGptImage26Sunburst) -> Self {
        self.input = Some(value);
        self
    }

    pub fn webhook(mut self, value: impl Into<String>) -> Self {
        self.webhook = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitBodyGptImage26Sunburst`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input`](SubmitBodyGptImage26SunburstBuilder::input)
    pub fn build(self) -> Result<SubmitBodyGptImage26Sunburst, BuildError> {
        Ok(SubmitBodyGptImage26Sunburst {
            input: self.input.ok_or_else(|| BuildError::missing_field("input"))?,
            webhook: self.webhook,
        })
    }
}

