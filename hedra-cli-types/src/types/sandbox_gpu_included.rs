pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The CPU, memory and scratch disk each GPU comes with in one offer.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SandboxGpuIncluded {
    /// CPU cores per GPU.
    #[serde(default)]
    pub cpu: i64,
    /// Memory per GPU, in GB.
    #[serde(default)]
    pub memory_gb: i64,
    /// Scratch disk per GPU, in GB.
    #[serde(default)]
    pub scratch_gb: i64,
}

impl SandboxGpuIncluded {
    pub fn builder() -> SandboxGpuIncludedBuilder {
        <SandboxGpuIncludedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SandboxGpuIncludedBuilder {
    cpu: Option<i64>,
    memory_gb: Option<i64>,
    scratch_gb: Option<i64>,
}

impl SandboxGpuIncludedBuilder {
    pub fn cpu(mut self, value: i64) -> Self {
        self.cpu = Some(value);
        self
    }

    pub fn memory_gb(mut self, value: i64) -> Self {
        self.memory_gb = Some(value);
        self
    }

    pub fn scratch_gb(mut self, value: i64) -> Self {
        self.scratch_gb = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SandboxGpuIncluded`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cpu`](SandboxGpuIncludedBuilder::cpu)
    /// - [`memory_gb`](SandboxGpuIncludedBuilder::memory_gb)
    /// - [`scratch_gb`](SandboxGpuIncludedBuilder::scratch_gb)
    pub fn build(self) -> Result<SandboxGpuIncluded, BuildError> {
        Ok(SandboxGpuIncluded {
            cpu: self.cpu.ok_or_else(|| BuildError::missing_field("cpu"))?,
            memory_gb: self.memory_gb.ok_or_else(|| BuildError::missing_field("memory_gb"))?,
            scratch_gb: self.scratch_gb.ok_or_else(|| BuildError::missing_field("scratch_gb"))?,
        })
    }
}
