pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Model-specific inputs for `nano-banana-3`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InputNanoBanana3 {
    /// Generation prompt.
    #[serde(default)]
    pub prompt: String,
    /// Number of outputs generated per job. Only 1 is supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_outputs: Option<i64>,
    /// Rewrite the prompt before generation. An LLM expands it into a fuller description and the model receives that text instead of the submitted one; the result's `prompt` reports what ran.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enhance_prompt: Option<bool>,
    /// Output aspect ratio. 'adaptive' lets the model size the output itself — matching the source image when you pass one.
    pub aspect_ratio: InputNanoBanana3AspectRatio,
    /// Images to edit or blend, at most 10 high-fidelity objects and 4 characters. 1 to 14 images, each at most 30 MB.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<InputNanoBanana3ImagesItem>>,
    /// Ground the generation in live Google Search results, so a prompt about current events or real-world specifics draws on what the web says now. Grounded generations cost more than ungrounded ones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub google_search: Option<bool>,
    /// Let the grounding search return images as well as text, so the model sees what it found rather than only reading about it. Turning this on grounds the generation whether or not google_search is also set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_search: Option<bool>,
    /// Output resolution.
    pub resolution: InputNanoBanana3Resolution,
    /// How much the model plans before it draws. Omit for the model's own default ('medium'); 'minimal' uses fewer thinking tokens, while 'high' reasons further at higher cost and latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thinking_level: Option<InputNanoBanana3ThinkingLevel>,
}

impl InputNanoBanana3 {
    pub fn builder() -> InputNanoBanana3Builder {
        <InputNanoBanana3Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct InputNanoBanana3Builder {
    prompt: Option<String>,
    num_outputs: Option<i64>,
    enhance_prompt: Option<bool>,
    aspect_ratio: Option<InputNanoBanana3AspectRatio>,
    images: Option<Vec<InputNanoBanana3ImagesItem>>,
    google_search: Option<bool>,
    image_search: Option<bool>,
    resolution: Option<InputNanoBanana3Resolution>,
    thinking_level: Option<InputNanoBanana3ThinkingLevel>,
}

impl InputNanoBanana3Builder {
    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    pub fn num_outputs(mut self, value: i64) -> Self {
        self.num_outputs = Some(value);
        self
    }

    pub fn enhance_prompt(mut self, value: bool) -> Self {
        self.enhance_prompt = Some(value);
        self
    }

    pub fn aspect_ratio(mut self, value: InputNanoBanana3AspectRatio) -> Self {
        self.aspect_ratio = Some(value);
        self
    }

    pub fn images(mut self, value: Vec<InputNanoBanana3ImagesItem>) -> Self {
        self.images = Some(value);
        self
    }

    pub fn google_search(mut self, value: bool) -> Self {
        self.google_search = Some(value);
        self
    }

    pub fn image_search(mut self, value: bool) -> Self {
        self.image_search = Some(value);
        self
    }

    pub fn resolution(mut self, value: InputNanoBanana3Resolution) -> Self {
        self.resolution = Some(value);
        self
    }

    pub fn thinking_level(mut self, value: InputNanoBanana3ThinkingLevel) -> Self {
        self.thinking_level = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`InputNanoBanana3`].
    /// This method will fail if any of the following fields are not set:
    /// - [`prompt`](InputNanoBanana3Builder::prompt)
    /// - [`aspect_ratio`](InputNanoBanana3Builder::aspect_ratio)
    /// - [`resolution`](InputNanoBanana3Builder::resolution)
    pub fn build(self) -> Result<InputNanoBanana3, BuildError> {
        Ok(InputNanoBanana3 {
            prompt: self.prompt.ok_or_else(|| BuildError::missing_field("prompt"))?,
            num_outputs: self.num_outputs,
            enhance_prompt: self.enhance_prompt,
            aspect_ratio: self.aspect_ratio.ok_or_else(|| BuildError::missing_field("aspect_ratio"))?,
            images: self.images,
            google_search: self.google_search,
            image_search: self.image_search,
            resolution: self.resolution.ok_or_else(|| BuildError::missing_field("resolution"))?,
            thinking_level: self.thinking_level,
        })
    }
}
