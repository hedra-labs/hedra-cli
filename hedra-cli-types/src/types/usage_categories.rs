pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A `group_by=day` bucket's `spent`, split three ways.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UsageCategories {
    /// Net amount spent on the sandboxes created this day that have a GPU.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub gpu_sandboxes: f64,
    /// Net amount spent on the sandboxes created this day that have no GPU.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub cpu_sandboxes: f64,
    /// Net amount spent on the jobs submitted this day, chat completions included.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub model_apis: f64,
}

impl UsageCategories {
    pub fn builder() -> UsageCategoriesBuilder {
        <UsageCategoriesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsageCategoriesBuilder {
    gpu_sandboxes: Option<f64>,
    cpu_sandboxes: Option<f64>,
    model_apis: Option<f64>,
}

impl UsageCategoriesBuilder {
    pub fn gpu_sandboxes(mut self, value: f64) -> Self {
        self.gpu_sandboxes = Some(value);
        self
    }

    pub fn cpu_sandboxes(mut self, value: f64) -> Self {
        self.cpu_sandboxes = Some(value);
        self
    }

    pub fn model_apis(mut self, value: f64) -> Self {
        self.model_apis = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UsageCategories`].
    /// This method will fail if any of the following fields are not set:
    /// - [`gpu_sandboxes`](UsageCategoriesBuilder::gpu_sandboxes)
    /// - [`cpu_sandboxes`](UsageCategoriesBuilder::cpu_sandboxes)
    /// - [`model_apis`](UsageCategoriesBuilder::model_apis)
    pub fn build(self) -> Result<UsageCategories, BuildError> {
        Ok(UsageCategories {
            gpu_sandboxes: self.gpu_sandboxes.ok_or_else(|| BuildError::missing_field("gpu_sandboxes"))?,
            cpu_sandboxes: self.cpu_sandboxes.ok_or_else(|| BuildError::missing_field("cpu_sandboxes"))?,
            model_apis: self.model_apis.ok_or_else(|| BuildError::missing_field("model_apis"))?,
        })
    }
}
