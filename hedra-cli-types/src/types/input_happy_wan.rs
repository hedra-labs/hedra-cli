pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Model-specific inputs for `happy-wan`.
/// 
/// Accepted field combinations (one per input mode):
/// (1) requires: aspect_ratio, duration_ms, prompt, resolution; must omit: audios, images, videos
/// (2) requires: aspect_ratio, duration_ms, prompt, resolution; must omit: end_image, start_image
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InputHappyWan {
    /// Number of outputs generated per job. Only 1 is supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_outputs: Option<i64>,
    /// Generation prompt. From 1 to 25000 characters.
    #[serde(default)]
    pub prompt: String,
    /// Output aspect ratio.
    pub aspect_ratio: InputHappyWanAspectRatio,
    /// Output resolution.
    pub resolution: InputHappyWanResolution,
    /// Duration in ms.
    #[serde(default)]
    pub duration_ms: i64,
    /// Whether to generate native audio for the video.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generate_audio: Option<bool>,
    /// Start frame. From 240px to 8000px on each side, with an aspect ratio from 0.125 to 8, and at most 30 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_image: Option<InputHappyWanStartImage>,
    /// End frame. From 240px to 8000px on each side, with an aspect ratio from 0.125 to 8, and at most 30 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_image: Option<InputHappyWanEndImage>,
    /// Reference images. 1 to 50 images, each from 240px to 8000px on each side, with an aspect ratio from 0.125 to 8, and at most 30 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<InputHappyWanImagesItem>>,
    /// Reference videos. 1 to 10 videos, each from 2s to 45s, from 240px to 4096px on each side, with an aspect ratio from 0.125 to 8, and at most 200 MB, at most 45s in total.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub videos: Option<Vec<InputHappyWanVideosItem>>,
    /// Reference audios. 1 to 10 audio files, each from 2s to 45s and at most 15 MB, at most 45s in total.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audios: Option<Vec<InputHappyWanAudiosItem>>,
}

impl InputHappyWan {
    pub fn builder() -> InputHappyWanBuilder {
        <InputHappyWanBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InputHappyWanBuilder {
    num_outputs: Option<i64>,
    prompt: Option<String>,
    aspect_ratio: Option<InputHappyWanAspectRatio>,
    resolution: Option<InputHappyWanResolution>,
    duration_ms: Option<i64>,
    generate_audio: Option<bool>,
    start_image: Option<InputHappyWanStartImage>,
    end_image: Option<InputHappyWanEndImage>,
    images: Option<Vec<InputHappyWanImagesItem>>,
    videos: Option<Vec<InputHappyWanVideosItem>>,
    audios: Option<Vec<InputHappyWanAudiosItem>>,
}

impl InputHappyWanBuilder {
    pub fn num_outputs(mut self, value: i64) -> Self {
        self.num_outputs = Some(value);
        self
    }

    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    pub fn aspect_ratio(mut self, value: InputHappyWanAspectRatio) -> Self {
        self.aspect_ratio = Some(value);
        self
    }

    pub fn resolution(mut self, value: InputHappyWanResolution) -> Self {
        self.resolution = Some(value);
        self
    }

    pub fn duration_ms(mut self, value: i64) -> Self {
        self.duration_ms = Some(value);
        self
    }

    pub fn generate_audio(mut self, value: bool) -> Self {
        self.generate_audio = Some(value);
        self
    }

    pub fn start_image(mut self, value: InputHappyWanStartImage) -> Self {
        self.start_image = Some(value);
        self
    }

    pub fn end_image(mut self, value: InputHappyWanEndImage) -> Self {
        self.end_image = Some(value);
        self
    }

    pub fn images(mut self, value: Vec<InputHappyWanImagesItem>) -> Self {
        self.images = Some(value);
        self
    }

    pub fn videos(mut self, value: Vec<InputHappyWanVideosItem>) -> Self {
        self.videos = Some(value);
        self
    }

    pub fn audios(mut self, value: Vec<InputHappyWanAudiosItem>) -> Self {
        self.audios = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InputHappyWan`].
    /// This method will fail if any of the following fields are not set:
    /// - [`prompt`](InputHappyWanBuilder::prompt)
    /// - [`aspect_ratio`](InputHappyWanBuilder::aspect_ratio)
    /// - [`resolution`](InputHappyWanBuilder::resolution)
    /// - [`duration_ms`](InputHappyWanBuilder::duration_ms)
    pub fn build(self) -> Result<InputHappyWan, BuildError> {
        Ok(InputHappyWan {
            num_outputs: self.num_outputs,
            prompt: self.prompt.ok_or_else(|| BuildError::missing_field("prompt"))?,
            aspect_ratio: self.aspect_ratio.ok_or_else(|| BuildError::missing_field("aspect_ratio"))?,
            resolution: self.resolution.ok_or_else(|| BuildError::missing_field("resolution"))?,
            duration_ms: self.duration_ms.ok_or_else(|| BuildError::missing_field("duration_ms"))?,
            generate_audio: self.generate_audio,
            start_image: self.start_image,
            end_image: self.end_image,
            images: self.images,
            videos: self.videos,
            audios: self.audios,
        })
    }
}
