pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Model-specific inputs for `magi-2`.
/// 
/// Accepted field combinations (one per input mode):
/// (1) requires: aspect_ratio, duration_ms, prompt, start_image; must omit: audios, images, videos
/// (2) requires: aspect_ratio, duration_ms, images, prompt; must omit: end_image, start_image
/// (3) requires: aspect_ratio, duration_ms, prompt; must omit: audios, end_image, images, start_image, videos
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InputMagi2 {
    /// Number of outputs generated per job. Only 1 is supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_outputs: Option<i64>,
    /// Generation prompt. From 1 to 15000 characters.
    #[serde(default)]
    pub prompt: String,
    /// Output aspect ratio.
    pub aspect_ratio: InputMagi2AspectRatio,
    /// Output resolution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<InputMagi2Resolution>,
    /// Duration in ms.
    #[serde(default)]
    pub duration_ms: i64,
    /// Whether to generate native audio for the video.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generate_audio: Option<bool>,
    /// Start frame. At most 10.4 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_image: Option<InputMagi2StartImage>,
    /// End frame. At most 10.4 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_image: Option<InputMagi2EndImage>,
    /// Reference images. 1 to 10 images, each at most 10.4 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<InputMagi2ImagesItem>>,
    /// Reference videos. 1 to 5 videos, each at least 2s and at most 524.2 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub videos: Option<Vec<InputMagi2VideosItem>>,
    /// Reference audios. 1 to 5 audio files, each at least 2s and at most 104.8 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audios: Option<Vec<InputMagi2AudiosItem>>,
}

impl InputMagi2 {
    pub fn builder() -> InputMagi2Builder {
        <InputMagi2Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InputMagi2Builder {
    num_outputs: Option<i64>,
    prompt: Option<String>,
    aspect_ratio: Option<InputMagi2AspectRatio>,
    resolution: Option<InputMagi2Resolution>,
    duration_ms: Option<i64>,
    generate_audio: Option<bool>,
    start_image: Option<InputMagi2StartImage>,
    end_image: Option<InputMagi2EndImage>,
    images: Option<Vec<InputMagi2ImagesItem>>,
    videos: Option<Vec<InputMagi2VideosItem>>,
    audios: Option<Vec<InputMagi2AudiosItem>>,
}

impl InputMagi2Builder {
    pub fn num_outputs(mut self, value: i64) -> Self {
        self.num_outputs = Some(value);
        self
    }

    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    pub fn aspect_ratio(mut self, value: InputMagi2AspectRatio) -> Self {
        self.aspect_ratio = Some(value);
        self
    }

    pub fn resolution(mut self, value: InputMagi2Resolution) -> Self {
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

    pub fn start_image(mut self, value: InputMagi2StartImage) -> Self {
        self.start_image = Some(value);
        self
    }

    pub fn end_image(mut self, value: InputMagi2EndImage) -> Self {
        self.end_image = Some(value);
        self
    }

    pub fn images(mut self, value: Vec<InputMagi2ImagesItem>) -> Self {
        self.images = Some(value);
        self
    }

    pub fn videos(mut self, value: Vec<InputMagi2VideosItem>) -> Self {
        self.videos = Some(value);
        self
    }

    pub fn audios(mut self, value: Vec<InputMagi2AudiosItem>) -> Self {
        self.audios = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InputMagi2`].
    /// This method will fail if any of the following fields are not set:
    /// - [`prompt`](InputMagi2Builder::prompt)
    /// - [`aspect_ratio`](InputMagi2Builder::aspect_ratio)
    /// - [`duration_ms`](InputMagi2Builder::duration_ms)
    pub fn build(self) -> Result<InputMagi2, BuildError> {
        Ok(InputMagi2 {
            num_outputs: self.num_outputs,
            prompt: self.prompt.ok_or_else(|| BuildError::missing_field("prompt"))?,
            aspect_ratio: self.aspect_ratio.ok_or_else(|| BuildError::missing_field("aspect_ratio"))?,
            resolution: self.resolution,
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
