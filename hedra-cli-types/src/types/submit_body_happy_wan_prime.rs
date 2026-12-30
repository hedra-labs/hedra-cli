pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SubmitBodyHappyWanPrime {
    pub input: InputHappyWanPrime,
    /// URL to receive a signed completion webhook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
}

impl SubmitBodyHappyWanPrime {
    pub fn builder() -> SubmitBodyHappyWanPrimeBuilder {
        <SubmitBodyHappyWanPrimeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitBodyHappyWanPrimeBuilder {
    input: Option<InputHappyWanPrime>,
    webhook: Option<String>,
}

impl SubmitBodyHappyWanPrimeBuilder {
    pub fn input(mut self, value: InputHappyWanPrime) -> Self {
        self.input = Some(value);
        self
    }

    pub fn webhook(mut self, value: impl Into<String>) -> Self {
        self.webhook = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitBodyHappyWanPrime`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input`](SubmitBodyHappyWanPrimeBuilder::input)
    pub fn build(self) -> Result<SubmitBodyHappyWanPrime, BuildError> {
        Ok(SubmitBodyHappyWanPrime {
            input: self.input.ok_or_else(|| BuildError::missing_field("input"))?,
            webhook: self.webhook,
        })
    }
}

