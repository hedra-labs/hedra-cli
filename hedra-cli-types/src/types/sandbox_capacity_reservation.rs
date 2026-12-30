pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Your workspace's capacity reservation: nodes reserved for your
/// workspace, which its sandboxes created on a reserved GPU model without
/// `spot` run on without paying a lease.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SandboxCapacityReservation {
    /// When your reservation stops taking new sandboxes: a sandbox created after it bills `lease`, and running sandboxes that bill to the reservation (`billing_mode: capacity_reservation`) are stopped shortly after it (`end_reason: capacity_reservation_ended`). It moves later as each invoice is paid, and earlier if the reservation is ended early; it need not be the end date of your contract. A later `ends_at` reaches running sandboxes within minutes; until it does, they keep the earlier one.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub ends_at: DateTime<FixedOffset>,
    /// Whether the reservation is in force now: `ends_at` is in the future. While it is, a sandbox created without `spot` on a GPU model in `gpus` bills to the reservation (`billing_mode: capacity_reservation`).
    #[serde(default)]
    pub active: bool,
    /// One entry per GPU model the reservation covers. Empty while `active` is false. Can also be empty while `active` is true, while the reservation is still being set up on its nodes or no nodes are reserved yet; a sandbox created then gets `billing_mode: lease`. `in_use_gpus` is reported only for the GPU models listed here, so capacity-reservation sandboxes of a model not listed, and ones still running in the minutes after `ends_at`, are not counted.
    #[serde(default)]
    pub gpus: Vec<SandboxCapacityReservationGpu>,
}

impl SandboxCapacityReservation {
    pub fn builder() -> SandboxCapacityReservationBuilder {
        <SandboxCapacityReservationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SandboxCapacityReservationBuilder {
    ends_at: Option<DateTime<FixedOffset>>,
    active: Option<bool>,
    gpus: Option<Vec<SandboxCapacityReservationGpu>>,
}

impl SandboxCapacityReservationBuilder {
    pub fn ends_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.ends_at = Some(value);
        self
    }

    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }

    pub fn gpus(mut self, value: Vec<SandboxCapacityReservationGpu>) -> Self {
        self.gpus = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SandboxCapacityReservation`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ends_at`](SandboxCapacityReservationBuilder::ends_at)
    /// - [`active`](SandboxCapacityReservationBuilder::active)
    /// - [`gpus`](SandboxCapacityReservationBuilder::gpus)
    pub fn build(self) -> Result<SandboxCapacityReservation, BuildError> {
        Ok(SandboxCapacityReservation {
            ends_at: self.ends_at.ok_or_else(|| BuildError::missing_field("ends_at"))?,
            active: self.active.ok_or_else(|| BuildError::missing_field("active"))?,
            gpus: self.gpus.ok_or_else(|| BuildError::missing_field("gpus"))?,
        })
    }
}
