pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Model-specific inputs for `kling-v4-flash`.
/// 
/// Accepted field combinations (one per input mode):
/// (1) requires: duration_ms, prompt, start_image; must omit: aspect_ratio, images, videos
/// (2) requires: aspect_ratio, duration_ms, prompt; must omit: images, start_image, videos
/// (3) requires: duration_ms, images, prompt
/// (4) requires: duration_ms, prompt, videos
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct InputKlingV4Flash {
    /// Number of outputs generated per job. Only 1 is supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_outputs: Option<i64>,
    /// Generation prompt. At most 26000 characters.
    #[serde(default)]
    pub prompt: String,
    /// Output aspect ratio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect_ratio: Option<InputKlingV4FlashAspectRatio>,
    /// Output resolution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<InputKlingV4FlashResolution>,
    /// Duration in ms.
    #[serde(default)]
    pub duration_ms: i64,
    /// Start frame. With an aspect ratio from 0.4 to 2.5 and at most 10.4 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_image: Option<InputKlingV4FlashStartImage>,
    /// Reference images. 1 to 10 images, each with an aspect ratio from 0.4 to 2.5 and at most 10.4 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<InputKlingV4FlashImagesItem>>,
    /// Reference videos. 1 to 5 videos, each from 3s to 20.05s, from 700px to 4553px on each side, and at most 524.2 MB, at most 20.05s in total.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub videos: Option<Vec<InputKlingV4FlashVideosItem>>,
}

impl InputKlingV4Flash {
    pub fn builder() -> InputKlingV4FlashBuilder {
        <InputKlingV4FlashBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InputKlingV4FlashBuilder {
    num_outputs: Option<i64>,
    prompt: Option<String>,
    aspect_ratio: Option<InputKlingV4FlashAspectRatio>,
    resolution: Option<InputKlingV4FlashResolution>,
    duration_ms: Option<i64>,
    start_image: Option<InputKlingV4FlashStartImage>,
    images: Option<Vec<InputKlingV4FlashImagesItem>>,
    videos: Option<Vec<InputKlingV4FlashVideosItem>>,
}

impl InputKlingV4FlashBuilder {
    pub fn num_outputs(mut self, value: i64) -> Self {
        self.num_outputs = Some(value);
        self
    }

    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    pub fn aspect_ratio(mut self, value: InputKlingV4FlashAspectRatio) -> Self {
        self.aspect_ratio = Some(value);
        self
    }

    pub fn resolution(mut self, value: InputKlingV4FlashResolution) -> Self {
        self.resolution = Some(value);
        self
    }

    pub fn duration_ms(mut self, value: i64) -> Self {
        self.duration_ms = Some(value);
        self
    }

    pub fn start_image(mut self, value: InputKlingV4FlashStartImage) -> Self {
        self.start_image = Some(value);
        self
    }

    pub fn images(mut self, value: Vec<InputKlingV4FlashImagesItem>) -> Self {
        self.images = Some(value);
        self
    }

    pub fn videos(mut self, value: Vec<InputKlingV4FlashVideosItem>) -> Self {
        self.videos = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InputKlingV4Flash`].
    /// This method will fail if any of the following fields are not set:
    /// - [`prompt`](InputKlingV4FlashBuilder::prompt)
    /// - [`duration_ms`](InputKlingV4FlashBuilder::duration_ms)
    pub fn build(self) -> Result<InputKlingV4Flash, BuildError> {
        Ok(InputKlingV4Flash {
            num_outputs: self.num_outputs,
            prompt: self.prompt.ok_or_else(|| BuildError::missing_field("prompt"))?,
            aspect_ratio: self.aspect_ratio,
            resolution: self.resolution,
            duration_ms: self.duration_ms.ok_or_else(|| BuildError::missing_field("duration_ms"))?,
            start_image: self.start_image,
            images: self.images,
            videos: self.videos,
        })
    }
}
