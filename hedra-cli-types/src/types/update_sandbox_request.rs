pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateSandboxRequest {
    /// When a `lease` sandbox stops: a time with its UTC offset, later than now and at most 365 days from now. A sandbox that can be paused accepts any time after now (earlier or later). For a sandbox that cannot be paused, the time must be at or after the current paid lease end; a time inside that lease returns HTTP 400 `INVALID_ARGUMENT` with the minimum timestamp. `null` removes the end time, so the sandbox runs until you stop it or its wallet cannot pay. A `capacity_reservation` sandbox answers HTTP 400 `FAILED_PRECONDITION` for `ttl_ends_at`; stop it with `POST /v3/sandboxes/{sandbox}/stop`. For a sandbox that can be paused, `ttl_ends_at` is the end of its current run: null while it is paused, and set by a resume to the resume plus the ttl last set: `ttl_seconds` from the create, or the time from a `PATCH` of `ttl_ends_at` to the end it set, moving a few seconds later once the platform records the resume. After a resume by a request to the sandbox's `url` or a session, the new end shows within about a minute. Lists show `ttl_ends_at` null for such a sandbox; read the sandbox to see its end. It stops after `ttl_ends_at`, normally within about 2 minutes, and the time past the end is never charged. A `PATCH` of `ttl_ends_at` answers HTTP 400 `FAILED_PRECONDITION` while the sandbox is paused, while a pause or a resume is in progress, and once `ttl_ends_at` has passed; after a resume it applies to the new run, and `null` clears the end time until a later `PATCH` sets one. A pause asked before `ttl_ends_at` that the platform has not taken by then lets the sandbox run past its end, uncharged, for at most 70 minutes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl_ends_at: Option<DateTime<FixedOffset>>,
}

impl UpdateSandboxRequest {
    pub fn builder() -> UpdateSandboxRequestBuilder {
        <UpdateSandboxRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSandboxRequestBuilder {
    ttl_ends_at: Option<DateTime<FixedOffset>>,
}

impl UpdateSandboxRequestBuilder {
    pub fn ttl_ends_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.ttl_ends_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSandboxRequest`].
    pub fn build(self) -> Result<UpdateSandboxRequest, BuildError> {
        Ok(UpdateSandboxRequest {
            ttl_ends_at: self.ttl_ends_at,
        })
    }
}

