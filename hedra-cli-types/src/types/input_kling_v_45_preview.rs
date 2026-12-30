pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Model-specific inputs for `kling-v45-preview`.
/// 
/// Accepted field combinations (one per input mode):
/// (1) requires: duration_ms, prompt, resolution, start_image; must omit: aspect_ratio
/// (2) requires: aspect_ratio, duration_ms, prompt, resolution; must omit: end_image, start_image
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InputKlingV45Preview {
    /// Number of outputs generated per job. Only 1 is supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_outputs: Option<i64>,
    /// Generation prompt. At most 52000 characters.
    #[serde(default)]
    pub prompt: String,
    /// Output aspect ratio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect_ratio: Option<InputKlingV45PreviewAspectRatio>,
    /// Output resolution.
    pub resolution: InputKlingV45PreviewResolution,
    /// Duration in ms.
    #[serde(default)]
    pub duration_ms: i64,
    /// Start frame. At least 300px on each side, with an aspect ratio from 0.4 to 2.5, and at most 30 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_image: Option<InputKlingV45PreviewStartImage>,
    /// End frame. At least 300px on each side, with an aspect ratio from 0.4 to 2.5, and at most 30 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_image: Option<InputKlingV45PreviewEndImage>,
}

impl InputKlingV45Preview {
    pub fn builder() -> InputKlingV45PreviewBuilder {
        <InputKlingV45PreviewBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InputKlingV45PreviewBuilder {
    num_outputs: Option<i64>,
    prompt: Option<String>,
    aspect_ratio: Option<InputKlingV45PreviewAspectRatio>,
    resolution: Option<InputKlingV45PreviewResolution>,
    duration_ms: Option<i64>,
    start_image: Option<InputKlingV45PreviewStartImage>,
    end_image: Option<InputKlingV45PreviewEndImage>,
}

impl InputKlingV45PreviewBuilder {
    pub fn num_outputs(mut self, value: i64) -> Self {
        self.num_outputs = Some(value);
        self
    }

    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    pub fn aspect_ratio(mut self, value: InputKlingV45PreviewAspectRatio) -> Self {
        self.aspect_ratio = Some(value);
        self
    }

    pub fn resolution(mut self, value: InputKlingV45PreviewResolution) -> Self {
        self.resolution = Some(value);
        self
    }

    pub fn duration_ms(mut self, value: i64) -> Self {
        self.duration_ms = Some(value);
        self
    }

    pub fn start_image(mut self, value: InputKlingV45PreviewStartImage) -> Self {
        self.start_image = Some(value);
        self
    }

    pub fn end_image(mut self, value: InputKlingV45PreviewEndImage) -> Self {
        self.end_image = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InputKlingV45Preview`].
    /// This method will fail if any of the following fields are not set:
    /// - [`prompt`](InputKlingV45PreviewBuilder::prompt)
    /// - [`resolution`](InputKlingV45PreviewBuilder::resolution)
    /// - [`duration_ms`](InputKlingV45PreviewBuilder::duration_ms)
    pub fn build(self) -> Result<InputKlingV45Preview, BuildError> {
        Ok(InputKlingV45Preview {
            num_outputs: self.num_outputs,
            prompt: self.prompt.ok_or_else(|| BuildError::missing_field("prompt"))?,
            aspect_ratio: self.aspect_ratio,
            resolution: self.resolution.ok_or_else(|| BuildError::missing_field("resolution"))?,
            duration_ms: self.duration_ms.ok_or_else(|| BuildError::missing_field("duration_ms"))?,
            start_image: self.start_image,
            end_image: self.end_image,
        })
    }
}
