pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Model-specific inputs for `muse-video-2`.
/// 
/// Accepted field combinations (one per input mode):
/// (1) requires: aspect_ratio, duration_ms, prompt, start_image; must omit: audios, images, videos
/// (2) requires: aspect_ratio, duration_ms, prompt; must omit: start_image
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InputMuseVideo2 {
    /// Number of outputs generated per job. Only 1 is supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_outputs: Option<i64>,
    /// Generation prompt. From 1 to 31964 characters.
    #[serde(default)]
    pub prompt: String,
    /// Output aspect ratio.
    pub aspect_ratio: InputMuseVideo2AspectRatio,
    /// Output resolution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<InputMuseVideo2Resolution>,
    /// Duration in ms.
    #[serde(default)]
    pub duration_ms: i64,
    /// Start frame. At most 4096px on each side and at most 10.4 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_image: Option<InputMuseVideo2StartImage>,
    /// Reference images. 1 to 20 images, each at most 4096px on each side and at most 10.4 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<InputMuseVideo2ImagesItem>>,
    /// Reference videos. 1 to 5 videos, each from 4s to 30s, from 720px to 1680px on each side, and at most 524.2 MB, at most 30s in total.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub videos: Option<Vec<InputMuseVideo2VideosItem>>,
    /// Reference audios. 1 to 5 audio files, each at most 30s and at most 104.8 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audios: Option<Vec<InputMuseVideo2AudiosItem>>,
}

impl InputMuseVideo2 {
    pub fn builder() -> InputMuseVideo2Builder {
        <InputMuseVideo2Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InputMuseVideo2Builder {
    num_outputs: Option<i64>,
    prompt: Option<String>,
    aspect_ratio: Option<InputMuseVideo2AspectRatio>,
    resolution: Option<InputMuseVideo2Resolution>,
    duration_ms: Option<i64>,
    start_image: Option<InputMuseVideo2StartImage>,
    images: Option<Vec<InputMuseVideo2ImagesItem>>,
    videos: Option<Vec<InputMuseVideo2VideosItem>>,
    audios: Option<Vec<InputMuseVideo2AudiosItem>>,
}

impl InputMuseVideo2Builder {
    pub fn num_outputs(mut self, value: i64) -> Self {
        self.num_outputs = Some(value);
        self
    }

    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    pub fn aspect_ratio(mut self, value: InputMuseVideo2AspectRatio) -> Self {
        self.aspect_ratio = Some(value);
        self
    }

    pub fn resolution(mut self, value: InputMuseVideo2Resolution) -> Self {
        self.resolution = Some(value);
        self
    }

    pub fn duration_ms(mut self, value: i64) -> Self {
        self.duration_ms = Some(value);
        self
    }

    pub fn start_image(mut self, value: InputMuseVideo2StartImage) -> Self {
        self.start_image = Some(value);
        self
    }

    pub fn images(mut self, value: Vec<InputMuseVideo2ImagesItem>) -> Self {
        self.images = Some(value);
        self
    }

    pub fn videos(mut self, value: Vec<InputMuseVideo2VideosItem>) -> Self {
        self.videos = Some(value);
        self
    }

    pub fn audios(mut self, value: Vec<InputMuseVideo2AudiosItem>) -> Self {
        self.audios = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InputMuseVideo2`].
    /// This method will fail if any of the following fields are not set:
    /// - [`prompt`](InputMuseVideo2Builder::prompt)
    /// - [`aspect_ratio`](InputMuseVideo2Builder::aspect_ratio)
    /// - [`duration_ms`](InputMuseVideo2Builder::duration_ms)
    pub fn build(self) -> Result<InputMuseVideo2, BuildError> {
        Ok(InputMuseVideo2 {
            num_outputs: self.num_outputs,
            prompt: self.prompt.ok_or_else(|| BuildError::missing_field("prompt"))?,
            aspect_ratio: self.aspect_ratio.ok_or_else(|| BuildError::missing_field("aspect_ratio"))?,
            resolution: self.resolution,
            duration_ms: self.duration_ms.ok_or_else(|| BuildError::missing_field("duration_ms"))?,
            start_image: self.start_image,
            images: self.images,
            videos: self.videos,
            audios: self.audios,
        })
    }
}
