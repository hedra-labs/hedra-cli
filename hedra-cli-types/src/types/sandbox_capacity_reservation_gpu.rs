pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One GPU model your workspace's capacity reservation covers.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SandboxCapacityReservationGpu {
    /// The GPU model, as `gpu` names it (`h100`).
    #[serde(default)]
    pub gpu_model: String,
    /// GPUs on the nodes reserved for your workspace that your sandboxes of this model can be placed on now, across every GPU count; null when unknown. While `free_gpus` is null, the reserved nodes in a pool whose report is out of date count as the GPUs recorded when they were reserved, which need not all take a sandbox now; the other reserved nodes are counted from their reports.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reserved_gpus: Option<i64>,
    /// Of `reserved_gpus`, the ones no sandbox holds now, counted on the reserved nodes; null when that count is out of date. `in_use_gpus` is counted from your sandboxes instead, so the two need not add up to `reserved_gpus`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub free_gpus: Option<i64>,
    /// GPUs your creating, active and stopping sandboxes of this model that bill to the reservation (`billing_mode: capacity_reservation`) hold, every replica counted. It is counted from your sandboxes, not on the reserved nodes as `free_gpus` is, so the two need not add up to `reserved_gpus`.
    #[serde(default)]
    pub in_use_gpus: i64,
}

impl SandboxCapacityReservationGpu {
    pub fn builder() -> SandboxCapacityReservationGpuBuilder {
        <SandboxCapacityReservationGpuBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SandboxCapacityReservationGpuBuilder {
    gpu_model: Option<String>,
    reserved_gpus: Option<i64>,
    free_gpus: Option<i64>,
    in_use_gpus: Option<i64>,
}

impl SandboxCapacityReservationGpuBuilder {
    pub fn gpu_model(mut self, value: impl Into<String>) -> Self {
        self.gpu_model = Some(value.into());
        self
    }

    pub fn reserved_gpus(mut self, value: i64) -> Self {
        self.reserved_gpus = Some(value);
        self
    }

    pub fn free_gpus(mut self, value: i64) -> Self {
        self.free_gpus = Some(value);
        self
    }

    pub fn in_use_gpus(mut self, value: i64) -> Self {
        self.in_use_gpus = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SandboxCapacityReservationGpu`].
    /// This method will fail if any of the following fields are not set:
    /// - [`gpu_model`](SandboxCapacityReservationGpuBuilder::gpu_model)
    /// - [`in_use_gpus`](SandboxCapacityReservationGpuBuilder::in_use_gpus)
    pub fn build(self) -> Result<SandboxCapacityReservationGpu, BuildError> {
        Ok(SandboxCapacityReservationGpu {
            gpu_model: self.gpu_model.ok_or_else(|| BuildError::missing_field("gpu_model"))?,
            reserved_gpus: self.reserved_gpus,
            free_gpus: self.free_gpus,
            in_use_gpus: self.in_use_gpus.ok_or_else(|| BuildError::missing_field("in_use_gpus"))?,
        })
    }
}
