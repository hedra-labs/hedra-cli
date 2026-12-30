pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One usage bucket. ``key`` is ``"total"`` for the summary, a UTC ISO date
/// for ``group_by=day``, or a public model ID or sandbox model bucket key for
/// ``group_by=model``. Sandbox model buckets use ``sandbox/<gpu_model>`` for
/// on-demand, ``sandbox/spot/<gpu_model>`` for spot, or
/// ``sandbox/<pricing_class>/<gpu_model>`` for another pricing class.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UsageBucket {
    /// `"total"` for the summary, a UTC date (`YYYY-MM-DD`) for `group_by=day`, or a public model ID or sandbox model bucket key for `group_by=model`. GPU sandboxes use `sandbox/<gpu_model>` for on-demand, `sandbox/spot/<gpu_model>` for spot, or `sandbox/<pricing_class>/<gpu_model>` for another pricing class.
    #[serde(default)]
    pub key: String,
    /// Jobs submitted in this bucket, chat completions included.
    #[serde(default)]
    pub jobs: i64,
    /// Net amount spent in this bucket.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub spent: f64,
    /// Present on every `group_by=day` bucket and absent otherwise: `spent` split into `model_apis`, the day's job spend, chat completions included, and `gpu_sandboxes` and `cpu_sandboxes`, the spend of the sandboxes with and without a GPU created that day. The three add up to `spent` to the micro-dollar.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub categories: Option<UsageCategories>,
    /// With `group_by=model`, the modality of the output type each of this model's jobs in the window recorded at submit, whether or not it completed, named as `GET /v3/models` names a model's `modality`. Absent on sandbox buckets, with `group_by=day` and `group_by=total`, and when the model's jobs map to more than one modality or to a type with no published modality.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modality: Option<Modality>,
}

impl UsageBucket {
    pub fn builder() -> UsageBucketBuilder {
        <UsageBucketBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UsageBucketBuilder {
    key: Option<String>,
    jobs: Option<i64>,
    spent: Option<f64>,
    categories: Option<UsageCategories>,
    modality: Option<Modality>,
}

impl UsageBucketBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn jobs(mut self, value: i64) -> Self {
        self.jobs = Some(value);
        self
    }

    pub fn spent(mut self, value: f64) -> Self {
        self.spent = Some(value);
        self
    }

    pub fn categories(mut self, value: UsageCategories) -> Self {
        self.categories = Some(value);
        self
    }

    pub fn modality(mut self, value: Modality) -> Self {
        self.modality = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UsageBucket`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](UsageBucketBuilder::key)
    /// - [`jobs`](UsageBucketBuilder::jobs)
    /// - [`spent`](UsageBucketBuilder::spent)
    pub fn build(self) -> Result<UsageBucket, BuildError> {
        Ok(UsageBucket {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            jobs: self.jobs.ok_or_else(|| BuildError::missing_field("jobs"))?,
            spent: self.spent.ok_or_else(|| BuildError::missing_field("spent"))?,
            categories: self.categories,
            modality: self.modality,
        })
    }
}
