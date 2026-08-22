//! The MAIC slide object model — `Slide`'s element layer.
//!
//! Ported from `@openmaic/dsl` `src/slides.ts` (v0.7.0, MIT). Every element is
//! a `PPTElement` union member discriminated on `type`, matching the OpenMAIC
//! wire shape. Because `PPTElement` is internally tagged (`tag = "type"`), the
//! shared `PPTBaseElement` fields are inlined per variant — serde does not
//! support `#[serde(flatten)]` inside an internally tagged enum.

use serde::{Deserialize, Serialize};

/// Shape path formulas (values are the `@openmaic` `ShapePathFormulasKeys`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShapePathFormulasKeys {
    RoundRect,
    RoundRectDiagonal,
    RoundRectSingle,
    RoundRectSameSide,
    CutRectDiagonal,
    CutRectSingle,
    CutRectSameSide,
    CutRoundRect,
    Message,
    RoundMessage,
    L,
    RingRect,
    Plus,
    Triangle,
    ParallelogramLeft,
    ParallelogramRight,
    Trapezoid,
    Bullet,
    Indicator,
    Donut,
    DiagStripe,
}

/// Element kind discriminants (mirrors `ElementTypes`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ElementTypes {
    Text,
    Image,
    Shape,
    Line,
    Chart,
    Table,
    Latex,
    Video,
    Audio,
    Code,
}

/// Gradient flavor: linear or radial.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GradientType {
    Linear,
    Radial,
}

/// A single gradient stop: percentage position + color.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GradientColor {
    /// Percentage position (0-100).
    pub pos: f64,
    pub color: String,
}

/// A linear or radial gradient.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Gradient {
    pub r#type: GradientType,
    pub colors: Vec<GradientColor>,
    /// Gradient angle (linear gradients only).
    pub rotate: f64,
}

/// Line stroke style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LineStyleType {
    Solid,
    Dashed,
    Dotted,
}

/// Element shadow.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PPTElementShadow {
    /// Horizontal offset.
    pub h: f64,
    /// Vertical offset.
    pub v: f64,
    /// Blur amount.
    pub blur: f64,
    pub color: String,
}

/// Element border/outline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PPTElementOutline {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<LineStyleType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

/// Link flavor: web URL or another slide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ElementLinkType {
    Web,
    Slide,
}

/// Element hyperlink.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PPTElementLink {
    pub r#type: ElementLinkType,
    pub target: String,
}

/// Common element properties shared by every `PPTElement` variant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PPTBaseElement {
    pub id: String,
    /// Horizontal position from the canvas left edge.
    pub left: f64,
    /// Vertical position from the canvas top edge.
    pub top: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock: Option<bool>,
    /// Elements sharing a group id belong to the same group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    pub width: f64,
    pub height: f64,
    pub rotate: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<PPTElementLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Text element semantic role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextType {
    Title,
    Subtitle,
    Content,
    Item,
    #[serde(rename = "itemTitle")]
    ItemTitle,
    Notes,
    Header,
    Footer,
    #[serde(rename = "partNumber")]
    PartNumber,
    #[serde(rename = "itemNumber")]
    ItemNumber,
}

/// Vertical anchor of text within its box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VAlign {
    Top,
    Middle,
    Bottom,
}

/// Text element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PPTTextElement {
    pub id: String,
    pub left: f64,
    pub top: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    pub width: f64,
    pub height: f64,
    pub rotate: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<PPTElementLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// HTML string.
    pub content: String,
    pub default_font_name: String,
    pub default_color: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outline: Option<PPTElementOutline>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_height: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word_space: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow: Option<PPTElementShadow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paragraph_space: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vertical: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_type: Option<TextType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub v_align: Option<VAlign>,
}

/// Image filter names → CSS filter values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageElementFilters {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blur: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contrast: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grayscale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saturate: Option<String>,
    #[serde(rename = "hue-rotate", skip_serializing_if = "Option::is_none")]
    pub hue_rotate: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sepia: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invert: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opacity: Option<String>,
}

/// Image clip range: two percentage points `[[x1, y1], [x2, y2]]`.
pub type ImageClipDataRange = [[f64; 2]; 2];

/// Image cropping info.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageElementClip {
    pub range: ImageClipDataRange,
    pub shape: String,
}

/// Image semantic role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ImageType {
    PageFigure,
    ItemFigure,
    Background,
}

/// Image element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PPTImageElement {
    pub id: String,
    pub left: f64,
    pub top: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    pub width: f64,
    pub height: f64,
    pub rotate: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<PPTElementLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub fixed_ratio: bool,
    /// Asset reference (or legacy URL / placeholder id).
    pub src: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outline: Option<PPTElementOutline>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<ImageElementFilters>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clip: Option<ImageElementClip>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flip_h: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flip_v: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow: Option<PPTElementShadow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_mask: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_type: Option<ImageType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub soft_edge: Option<f64>,
}

/// Vertical alignment of text inside a shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShapeTextAlign {
    Top,
    Middle,
    Bottom,
}

/// Text inside a shape.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeText {
    pub content: String,
    pub default_font_name: String,
    pub default_color: String,
    pub align: ShapeTextAlign,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_height: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word_space: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paragraph_space: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_type: Option<TextType>,
}

/// Shape element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PPTShapeElement {
    pub id: String,
    pub left: f64,
    pub top: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    pub width: f64,
    pub height: f64,
    pub rotate: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<PPTElementLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// SVG viewBox, e.g. `[1000, 1000]`.
    pub view_box: [f64; 2],
    /// SVG path `d` attribute.
    pub path: String,
    pub fixed_ratio: bool,
    pub fill: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gradient: Option<Gradient>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outline: Option<PPTElementOutline>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flip_h: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flip_v: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow: Option<PPTElementShadow>,
    /// Hard-to-parse shapes degrade to images on export.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub special: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<ShapeText>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path_formula: Option<ShapePathFormulasKeys>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keypoints: Option<Vec<f64>>,
}

/// Line endpoint marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinePoint {
    #[serde(rename = "")]
    Empty,
    #[serde(rename = "arrow")]
    Arrow,
    #[serde(rename = "dot")]
    Dot,
}

/// Line element. Extends `PPTBaseElement` minus `height` / `rotate`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PPTLineElement {
    pub id: String,
    pub left: f64,
    pub top: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    pub width: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<PPTElementLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub start: [f64; 2],
    pub end: [f64; 2],
    pub style: LineStyleType,
    pub color: String,
    pub points: [LinePoint; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow: Option<PPTElementShadow>,
    /// Polyline control point.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub broken: Option<[f64; 2]>,
    /// Double polyline control point.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub broken2: Option<[f64; 2]>,
    /// Quadratic curve control point.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curve: Option<[f64; 2]>,
    /// Cubic curve control points.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cubic: Option<[[f64; 2]; 2]>,
}

/// Chart flavor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChartType {
    Bar,
    Column,
    Line,
    Pie,
    Ring,
    Area,
    Radar,
    Scatter,
}

/// Chart rendering options.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_smooth: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stack: Option<bool>,
}

/// Chart data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartData {
    pub labels: Vec<String>,
    pub legends: Vec<String>,
    pub series: Vec<Vec<f64>>,
}

/// Chart element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PPTChartElement {
    pub id: String,
    pub left: f64,
    pub top: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    pub width: f64,
    pub height: f64,
    pub rotate: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<PPTElementLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    pub chart_type: ChartType,
    pub data: ChartData,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<ChartOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outline: Option<PPTElementOutline>,
    pub theme_colors: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_color: Option<String>,
}

/// Horizontal text alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextAlign {
    Left,
    Center,
    Right,
    Justify,
}

/// Table cell style.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableCellStyle {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bold: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub em: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub underline: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strikethrough: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backcolor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fontsize: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fontname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<TextAlign>,
}

/// A single side of a per-cell border, already scaled to px.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableCellBorder {
    pub width: f64,
    pub style: LineStyleType,
    pub color: String,
}

/// Per-cell borders.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableCellBorders {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top: Option<TableCellBorder>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bottom: Option<TableCellBorder>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left: Option<TableCellBorder>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub right: Option<TableCellBorder>,
}

/// Table cell.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableCell {
    pub id: String,
    pub colspan: i64,
    pub rowspan: i64,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<TableCellStyle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub v_align: Option<VAlign>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub borders: Option<TableCellBorders>,
}

/// Table theme.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableTheme {
    pub color: String,
    pub row_header: bool,
    pub row_footer: bool,
    pub col_header: bool,
    pub col_footer: bool,
}

/// Table element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PPTTableElement {
    pub id: String,
    pub left: f64,
    pub top: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    pub width: f64,
    pub height: f64,
    pub rotate: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<PPTElementLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub outline: PPTElementOutline,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<TableTheme>,
    pub col_widths: Vec<f64>,
    pub cell_min_height: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row_heights: Option<Vec<f64>>,
    pub data: Vec<Vec<TableCell>>,
}

/// LaTeX element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PPTLatexElement {
    pub id: String,
    pub left: f64,
    pub top: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    pub width: f64,
    pub height: f64,
    pub rotate: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<PPTElementLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub latex: String,
    /// KaTeX-rendered HTML (new path).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// Legacy SVG path (back-compat).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stroke_width: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_box: Option<[f64; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fixed_ratio: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub align: Option<TextAlign>,
}

/// Video element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PPTVideoElement {
    pub id: String,
    pub left: f64,
    pub top: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    pub width: f64,
    pub height: f64,
    pub rotate: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<PPTElementLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Asset reference (or legacy URL / placeholder id).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub src: Option<String>,
    /// Asset reference for generated video.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub media_ref: Option<String>,
    pub autoplay: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poster: Option<String>,
    /// Video suffix, used when the resource link has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ext: Option<String>,
}

/// Audio element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PPTAudioElement {
    pub id: String,
    pub left: f64,
    pub top: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    pub width: f64,
    pub height: f64,
    pub rotate: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<PPTElementLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub fixed_ratio: bool,
    pub color: String,
    pub r#loop: bool,
    pub autoplay: bool,
    pub src: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ext: Option<String>,
}

/// A code line with a stable id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeLine {
    pub id: String,
    pub content: String,
}

/// Code element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PPTCodeElement {
    pub id: String,
    pub left: f64,
    pub top: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    pub width: f64,
    pub height: f64,
    pub rotate: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<PPTElementLink>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Language identifier, e.g. `python`.
    pub language: String,
    pub lines: Vec<CodeLine>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_line_numbers: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size: Option<i64>,
}

/// The `PPTElement` union — every element kind the canvas can hold.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum PPTElement {
    Text(PPTTextElement),
    Image(PPTImageElement),
    Shape(PPTShapeElement),
    Line(PPTLineElement),
    Chart(PPTChartElement),
    Table(PPTTableElement),
    Latex(PPTLatexElement),
    Video(PPTVideoElement),
    Audio(PPTAudioElement),
    Code(PPTCodeElement),
}

/// All valid `PPTElement` type discriminants.
pub const PPT_ELEMENT_TYPES: &[&str] = &[
    "text", "image", "shape", "line", "chart", "table", "latex", "video", "audio", "code",
];

/// Narrow a string to a valid element type discriminant.
pub fn is_ppt_element_type(value: &str) -> bool {
    PPT_ELEMENT_TYPES.contains(&value)
}
