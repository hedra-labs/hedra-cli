pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Model-specific inputs for `kling-v4-edit`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InputKlingV4Edit {
    /// Number of outputs generated per job. Only 1 is supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_outputs: Option<i64>,
    /// Generation prompt. At most 26000 characters.
    #[serde(default)]
    pub prompt: String,
    /// Source video. From 3s to 30.05s, from 700px to 4553px on each side, and at most 524.2 MB.
    pub source_video: InputKlingV4EditSourceVideo,
    /// Reference images. 1 to 10 images, each at least 300px on each side, with an aspect ratio from 0.4 to 2.5, and at most 10.4 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<InputKlingV4EditImagesItem>>,
    /// Output resolution to generate at.
    pub resolution: InputKlingV4EditResolution,
}

impl InputKlingV4Edit {
    pub fn builder() -> InputKlingV4EditBuilder {
        <InputKlingV4EditBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InputKlingV4EditBuilder {
    num_outputs: Option<i64>,
    prompt: Option<String>,
    source_video: Option<InputKlingV4EditSourceVideo>,
    images: Option<Vec<InputKlingV4EditImagesItem>>,
    resolution: Option<InputKlingV4EditResolution>,
}

impl InputKlingV4EditBuilder {
    pub fn num_outputs(mut self, value: i64) -> Self {
        self.num_outputs = Some(value);
        self
    }

    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    pub fn source_video(mut self, value: InputKlingV4EditSourceVideo) -> Self {
        self.source_video = Some(value);
        self
    }

    pub fn images(mut self, value: Vec<InputKlingV4EditImagesItem>) -> Self {
        self.images = Some(value);
        self
    }

    pub fn resolution(mut self, value: InputKlingV4EditResolution) -> Self {
        self.resolution = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InputKlingV4Edit`].
    /// This method will fail if any of the following fields are not set:
    /// - [`prompt`](InputKlingV4EditBuilder::prompt)
    /// - [`source_video`](InputKlingV4EditBuilder::source_video)
    /// - [`resolution`](InputKlingV4EditBuilder::resolution)
    pub fn build(self) -> Result<InputKlingV4Edit, BuildError> {
        Ok(InputKlingV4Edit {
            num_outputs: self.num_outputs,
            prompt: self.prompt.ok_or_else(|| BuildError::missing_field("prompt"))?,
            source_video: self.source_video.ok_or_else(|| BuildError::missing_field("source_video"))?,
            images: self.images,
            resolution: self.resolution.ok_or_else(|| BuildError::missing_field("resolution"))?,
        })
    }
}
