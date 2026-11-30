pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Model-specific inputs for `kling-v4`.
/// 
/// Accepted field combinations (one per input mode):
/// (1) requires: duration_ms, prompt, resolution, start_image; must omit: aspect_ratio, images, videos
/// (2) requires: aspect_ratio, duration_ms, prompt, resolution; must omit: end_image, images, start_image, videos
/// (3) requires: duration_ms, images, prompt, resolution
/// (4) requires: duration_ms, prompt, resolution, videos
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InputKlingV4 {
    /// Number of outputs generated per job. Only 1 is supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_outputs: Option<i64>,
    /// Generation prompt. At most 26000 characters.
    #[serde(default)]
    pub prompt: String,
    /// Output aspect ratio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect_ratio: Option<InputKlingV4AspectRatio>,
    /// Output resolution.
    pub resolution: InputKlingV4Resolution,
    /// Duration in ms.
    #[serde(default)]
    pub duration_ms: i64,
    /// Start frame. With an aspect ratio from 0.4 to 2.5 and at most 10.4 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_image: Option<InputKlingV4StartImage>,
    /// End frame. With an aspect ratio from 0.4 to 2.5 and at most 10.4 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_image: Option<InputKlingV4EndImage>,
    /// Reference images. 1 to 10 images, each with an aspect ratio from 0.4 to 2.5 and at most 10.4 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<InputKlingV4ImagesItem>>,
    /// Reference videos. 1 to 5 videos, each from 3s to 30.05s, from 700px to 4553px on each side, and at most 524.2 MB, at most 30.05s in total.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub videos: Option<Vec<InputKlingV4VideosItem>>,
}

impl InputKlingV4 {
    pub fn builder() -> InputKlingV4Builder {
        <InputKlingV4Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InputKlingV4Builder {
    num_outputs: Option<i64>,
    prompt: Option<String>,
    aspect_ratio: Option<InputKlingV4AspectRatio>,
    resolution: Option<InputKlingV4Resolution>,
    duration_ms: Option<i64>,
    start_image: Option<InputKlingV4StartImage>,
    end_image: Option<InputKlingV4EndImage>,
    images: Option<Vec<InputKlingV4ImagesItem>>,
    videos: Option<Vec<InputKlingV4VideosItem>>,
}

impl InputKlingV4Builder {
    pub fn num_outputs(mut self, value: i64) -> Self {
        self.num_outputs = Some(value);
        self
    }

    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    pub fn aspect_ratio(mut self, value: InputKlingV4AspectRatio) -> Self {
        self.aspect_ratio = Some(value);
        self
    }

    pub fn resolution(mut self, value: InputKlingV4Resolution) -> Self {
        self.resolution = Some(value);
        self
    }

    pub fn duration_ms(mut self, value: i64) -> Self {
        self.duration_ms = Some(value);
        self
    }

    pub fn start_image(mut self, value: InputKlingV4StartImage) -> Self {
        self.start_image = Some(value);
        self
    }

    pub fn end_image(mut self, value: InputKlingV4EndImage) -> Self {
        self.end_image = Some(value);
        self
    }

    pub fn images(mut self, value: Vec<InputKlingV4ImagesItem>) -> Self {
        self.images = Some(value);
        self
    }

    pub fn videos(mut self, value: Vec<InputKlingV4VideosItem>) -> Self {
        self.videos = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InputKlingV4`].
    /// This method will fail if any of the following fields are not set:
    /// - [`prompt`](InputKlingV4Builder::prompt)
    /// - [`resolution`](InputKlingV4Builder::resolution)
    /// - [`duration_ms`](InputKlingV4Builder::duration_ms)
    pub fn build(self) -> Result<InputKlingV4, BuildError> {
        Ok(InputKlingV4 {
            num_outputs: self.num_outputs,
            prompt: self.prompt.ok_or_else(|| BuildError::missing_field("prompt"))?,
            aspect_ratio: self.aspect_ratio,
            resolution: self.resolution.ok_or_else(|| BuildError::missing_field("resolution"))?,
            duration_ms: self.duration_ms.ok_or_else(|| BuildError::missing_field("duration_ms"))?,
            start_image: self.start_image,
            end_image: self.end_image,
            images: self.images,
            videos: self.videos,
        })
    }
}
