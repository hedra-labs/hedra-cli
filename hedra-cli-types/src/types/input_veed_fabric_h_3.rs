pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Model-specific inputs for `veed-fabric-h3`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InputVeedFabricH3 {
    /// Number of outputs generated per job. Only 1 is supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_outputs: Option<i64>,
    /// Start frame. From 128px to 5760px on each side, with an aspect ratio from 0.25 to 4, and at most 30 MB.
    pub start_image: InputVeedFabricH3StartImage,
    /// Driving audio. From 0.25s to 14s and at most 50 MB.
    pub audio: InputVeedFabricH3Audio,
    /// Generation prompt. At most 2000 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// Output resolution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<InputVeedFabricH3Resolution>,
}

impl InputVeedFabricH3 {
    pub fn builder() -> InputVeedFabricH3Builder {
        <InputVeedFabricH3Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InputVeedFabricH3Builder {
    num_outputs: Option<i64>,
    start_image: Option<InputVeedFabricH3StartImage>,
    audio: Option<InputVeedFabricH3Audio>,
    prompt: Option<String>,
    resolution: Option<InputVeedFabricH3Resolution>,
}

impl InputVeedFabricH3Builder {
    pub fn num_outputs(mut self, value: i64) -> Self {
        self.num_outputs = Some(value);
        self
    }

    pub fn start_image(mut self, value: InputVeedFabricH3StartImage) -> Self {
        self.start_image = Some(value);
        self
    }

    pub fn audio(mut self, value: InputVeedFabricH3Audio) -> Self {
        self.audio = Some(value);
        self
    }

    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    pub fn resolution(mut self, value: InputVeedFabricH3Resolution) -> Self {
        self.resolution = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InputVeedFabricH3`].
    /// This method will fail if any of the following fields are not set:
    /// - [`start_image`](InputVeedFabricH3Builder::start_image)
    /// - [`audio`](InputVeedFabricH3Builder::audio)
    pub fn build(self) -> Result<InputVeedFabricH3, BuildError> {
        Ok(InputVeedFabricH3 {
            num_outputs: self.num_outputs,
            start_image: self.start_image.ok_or_else(|| BuildError::missing_field("start_image"))?,
            audio: self.audio.ok_or_else(|| BuildError::missing_field("audio"))?,
            prompt: self.prompt,
            resolution: self.resolution,
        })
    }
}
