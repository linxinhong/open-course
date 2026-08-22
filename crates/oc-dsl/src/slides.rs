//! The MAIC slide object model — `Slide` page + theme layer.
//!
//! Spine module: re-exports the element model ([`elements`]) and owns the
//! page-level types (`Slide`, `SlideTheme`, `SlideBackground`, animations).
//! Ported from `@openmaic/dsl` `src/slides.ts` (v0.7.0, MIT).

mod elements;

pub use elements::{
    is_ppt_element_type, ChartData, ChartOptions, ChartType, CodeLine, ElementLinkType,
    ElementTypes, Gradient, GradientColor, GradientType, ImageClipDataRange, ImageElementClip,
    ImageElementFilters, ImageType, LinePoint, LineStyleType, PPTAudioElement, PPTBaseElement,
    PPTChartElement, PPTCodeElement, PPTElement, PPTElementLink, PPTElementOutline,
    PPTElementShadow, PPTImageElement, PPTLatexElement, PPTLineElement, PPTShapeElement,
    PPTTableElement, PPTTextElement, PPTVideoElement, ShapePathFormulasKeys, ShapeText,
    ShapeTextAlign, TableCell, TableCellBorder, TableCellBorders, TableCellStyle, TableTheme,
    TextAlign, TextType, VAlign, PPT_ELEMENT_TYPES,
};

use serde::{Deserialize, Serialize};

/// Slide theme.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlideTheme {
    pub background_color: String,
    pub theme_colors: Vec<String>,
    pub font_color: String,
    pub font_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outline: Option<PPTElementOutline>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow: Option<PPTElementShadow>,
}

/// Background image fit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SlideBackgroundImageSize {
    Cover,
    Contain,
    Repeat,
}

/// Background image.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlideBackgroundImage {
    pub src: String,
    pub size: SlideBackgroundImageSize,
}

/// Background flavor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SlideBackgroundType {
    Solid,
    Image,
    Gradient,
}

/// Slide background.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlideBackground {
    pub r#type: SlideBackgroundType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<SlideBackgroundImage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gradient: Option<Gradient>,
}

/// Page turn animation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurningMode {
    #[serde(rename = "no")]
    No,
    #[serde(rename = "fade")]
    Fade,
    #[serde(rename = "slideX")]
    SlideX,
    #[serde(rename = "slideY")]
    SlideY,
    #[serde(rename = "random")]
    Random,
    #[serde(rename = "slideX3D")]
    SlideX3D,
    #[serde(rename = "slideY3D")]
    SlideY3D,
    #[serde(rename = "rotate")]
    Rotate,
    #[serde(rename = "scaleY")]
    ScaleY,
    #[serde(rename = "scaleX")]
    ScaleX,
    #[serde(rename = "scale")]
    Scale,
    #[serde(rename = "scaleReverse")]
    ScaleReverse,
}

/// Section tag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SectionTag {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Slide semantic role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SlideType {
    Cover,
    Contents,
    Transition,
    Content,
    End,
}

/// Animation flavor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AnimationType {
    In,
    Out,
    Attention,
}

/// Animation trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AnimationTrigger {
    Click,
    Meantime,
    Auto,
}

/// Element animation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PPTAnimation {
    pub id: String,
    /// Element id this animation targets.
    pub el_id: String,
    pub effect: String,
    pub r#type: AnimationType,
    /// Duration in ms.
    pub duration: f64,
    pub trigger: AnimationTrigger,
}

/// A slide page (the PPTist canvas).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Slide {
    pub id: String,
    pub viewport_size: f64,
    pub viewport_ratio: f64,
    pub theme: SlideTheme,
    pub elements: Vec<PPTElement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<SlideBackground>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animations: Option<Vec<PPTAnimation>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turning_mode: Option<TurningMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section_tag: Option<SectionTag>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<SlideType>,
    /// Speaker notes carried over from a source .pptx.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
}

/// A reusable slide template.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlideTemplate {
    pub name: String,
    pub id: String,
    pub cover: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
}
