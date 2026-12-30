pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct JobSummary {
    /// The job's id — server-issued, and opaque.
    #[serde(default)]
    pub job_id: String,
    /// The resolved model id this job ran on.
    #[serde(default)]
    pub model: String,
    /// The level this job ran at, present only for models that offer levels. To replay flux-3.1-image, pass this value as input.mode. For other models use input.quality.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<String>,
    pub status: JobStatus,
    /// ISO-8601 instant the job was submitted.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    /// Who submitted the job: you, another member of your workspace, or its service key. Set on every listed job.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<SandboxCreator>,
    /// Net cost of this job, the same value `GET /v3/jobs/{job_id}` returns; 0 when fully refunded; absent until charged and while a chat completion is in progress.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    /// ISO-4217 currency code for `cost`. Present exactly when `cost` is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
}

impl JobSummary {
    pub fn builder() -> JobSummaryBuilder {
        <JobSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct JobSummaryBuilder {
    job_id: Option<String>,
    model: Option<String>,
    quality: Option<String>,
    status: Option<JobStatus>,
    created_at: Option<DateTime<FixedOffset>>,
    created_by: Option<SandboxCreator>,
    cost: Option<f64>,
    currency: Option<String>,
}

impl JobSummaryBuilder {
    pub fn job_id(mut self, value: impl Into<String>) -> Self {
        self.job_id = Some(value.into());
        self
    }

    pub fn model(mut self, value: impl Into<String>) -> Self {
        self.model = Some(value.into());
        self
    }

    pub fn quality(mut self, value: impl Into<String>) -> Self {
        self.quality = Some(value.into());
        self
    }

    pub fn status(mut self, value: JobStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn created_by(mut self, value: SandboxCreator) -> Self {
        self.created_by = Some(value);
        self
    }

    pub fn cost(mut self, value: f64) -> Self {
        self.cost = Some(value);
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`JobSummary`].
    /// This method will fail if any of the following fields are not set:
    /// - [`job_id`](JobSummaryBuilder::job_id)
    /// - [`model`](JobSummaryBuilder::model)
    /// - [`status`](JobSummaryBuilder::status)
    /// - [`created_at`](JobSummaryBuilder::created_at)
    pub fn build(self) -> Result<JobSummary, BuildError> {
        Ok(JobSummary {
            job_id: self.job_id.ok_or_else(|| BuildError::missing_field("job_id"))?,
            model: self.model.ok_or_else(|| BuildError::missing_field("model"))?,
            quality: self.quality,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            created_at: self.created_at.ok_or_else(|| BuildError::missing_field("created_at"))?,
            created_by: self.created_by,
            cost: self.cost,
            currency: self.currency,
        })
    }
}
