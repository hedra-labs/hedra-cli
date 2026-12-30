pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Model-specific inputs for `veed-fabric-20`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InputVeedFabric20 {
    /// Number of outputs generated per job. Only 1 is supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_outputs: Option<i64>,
    /// Start frame. At most 10.4 MB.
    pub start_image: InputVeedFabric20StartImage,
    /// Driving audio. At most 300s and at most 104.8 MB.
    pub audio: InputVeedFabric20Audio,
    /// Output resolution.
    pub resolution: InputVeedFabric20Resolution,
}

impl InputVeedFabric20 {
    pub fn builder() -> InputVeedFabric20Builder {
        <InputVeedFabric20Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InputVeedFabric20Builder {
    num_outputs: Option<i64>,
    start_image: Option<InputVeedFabric20StartImage>,
    audio: Option<InputVeedFabric20Audio>,
    resolution: Option<InputVeedFabric20Resolution>,
}

impl InputVeedFabric20Builder {
    pub fn num_outputs(mut self, value: i64) -> Self {
        self.num_outputs = Some(value);
        self
    }

    pub fn start_image(mut self, value: InputVeedFabric20StartImage) -> Self {
        self.start_image = Some(value);
        self
    }

    pub fn audio(mut self, value: InputVeedFabric20Audio) -> Self {
        self.audio = Some(value);
        self
    }

    pub fn resolution(mut self, value: InputVeedFabric20Resolution) -> Self {
        self.resolution = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InputVeedFabric20`].
    /// This method will fail if any of the following fields are not set:
    /// - [`start_image`](InputVeedFabric20Builder::start_image)
    /// - [`audio`](InputVeedFabric20Builder::audio)
    /// - [`resolution`](InputVeedFabric20Builder::resolution)
    pub fn build(self) -> Result<InputVeedFabric20, BuildError> {
        Ok(InputVeedFabric20 {
            num_outputs: self.num_outputs,
            start_image: self.start_image.ok_or_else(|| BuildError::missing_field("start_image"))?,
            audio: self.audio.ok_or_else(|| BuildError::missing_field("audio"))?,
            resolution: self.resolution.ok_or_else(|| BuildError::missing_field("resolution"))?,
        })
    }
}
