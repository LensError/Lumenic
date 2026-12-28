use crate::gfx::viewport::{Canvas2DCmd, SceneSnapshot, TextureFilter};
use crate::sys::id::WidgetId;
use crate::ui::types::{Color, Gradient, Rect, RectShape, TextAlign, TextureId};

pub use lumenic_core::{OwnedSpan, Role, SpanKind, StrokeSegment};

/// Lightweight semantic metadata node for `--mcp` inspection and accessibility.
#[derive(Clone, Debug, PartialEq)]
pub struct SemanticNode {
    /// Deterministic scoped widget identifier.
    pub id: WidgetId,
    /// Accessibility and UI interaction role.
    pub role: Role,
    /// Accessible label or displayed text caption.
    pub label: String,
    /// Optional current widget value (such as toggle state, text value, or slider value).
    pub value: Option<String>,
    /// Logical layout bounding box `[x, y, w, h]`.
    pub bounds: Rect,
    /// Whether this node currently holds keyboard focus.
    pub focused: bool,
    /// Whether interaction is enabled for this node.
    pub enabled: bool,
    /// Whether this node participates in `Tab` focus traversal.
    pub focusable: bool,
    /// Whether this node lives inside a global overlay layer.
    pub is_overlay: bool,
}

/// Backend-agnostic GPU draw command emitted by `UiContext`.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCmd {
    /// Signed-distance-field rounded rectangle, circle, squircle, shadow, or frosted glass quad.
    Rect {
        /// Logical rectangle bounds before `transform`.
        rect: Rect,
        /// Flat fill background color.
        bg: Color,
        /// Optional two-stop background linear/radial gradient.
        bg_grad: Option<Gradient>,
        /// Border thickness in logical points.
        border_width: f32,
        /// Flat border stroke color.
        border_color: Color,
        /// Optional linear border gradient.
        bd_grad: Option<Gradient>,
        /// Corner rounding radius in logical points (or fillet radius when `shape == RectShape::Bevel`).
        radius: f32,
        /// Independent corner radii `[tl, tr, br, bl]` in logical points (or chamfer sizes when `shape == RectShape::Bevel`).
        corner_radii: [f32; 4],
        /// Drop-shadow Gaussian blur radius in logical points.
        shadow_blur: f32,
        /// Drop-shadow color.
        shadow_color: Color,
        /// Corner geometry mode (`Box`, `Circle`, `Squircle`, `Bevel`, `Hexagon`, or `HexagonPointy`).
        shape: RectShape,
        /// Enables Dual-Kawase frosted glass backdrop blur.
        glass: bool,
        /// Enables radial pointer-proximity border illumination (`Reveal`).
        cursor_glow: bool,
        /// Active pointer ripple origin and progress `(center, t)`.
        ripple: Option<([f32; 2], f32)>,
        /// Active diagonal loading shimmer phase `0.0..=1.0`.
        shimmer_phase: Option<f32>,
        /// 2D transform `[scale, rotate_rad, translate_x, translate_y]`.
        transform: [f32; 4],
    },
    /// Shaped plain text run rasterized through `GlyphAtlas`.
    Text {
        /// Logical layout text bounds.
        rect: Rect,
        /// UTF-8 string to shape and draw.
        text: String,
        /// Foreground glyph color.
        color: Color,
        /// Font size in logical points.
        size: f32,
        /// Numeric font weight (`100..=900`).
        weight: u16,
        /// Forces monospace fallback when no explicit `font_family` is set.
        mono: bool,
        /// Optional registered custom or system font family name.
        font_family: Option<String>,
        /// Enables multi-line word/glyph wrapping inside `rect.w`.
        wrap: bool,
        /// Truncates overflowing single-line text with `...`.
        ellipsis: bool,
        /// Horizontal text alignment inside `rect`.
        align: TextAlign,
        /// Extra letter spacing in `em` units.
        tracking: f32,
        /// Line-height multiplier relative to `size`.
        line_height: f32,
        /// 2D transform `[scale, rotate_rad, translate_x, translate_y]`.
        transform: [f32; 4],
    },
    /// Textured quad sampled from an uploaded GPU RGBA8 texture.
    Image {
        /// Destination rectangle in logical coordinates.
        rect: Rect,
        /// Texture handle registered on the GPU backend.
        tex: TextureId,
        /// Texture sampling filter (`Nearest` or `Linear`).
        filter: TextureFilter,
        /// Normalized texture UV rectangle `[u0, v0, u1, v1]`.
        uv: [f32; 4],
        /// Multiplicative RGBA tint color.
        tint: Color,
        /// Optional border stroke thickness in logical points.
        border_width: f32,
        /// Border stroke color.
        border_color: Color,
        /// Corner rounding radius in logical points.
        radius: f32,
        /// Independent corner radii `[tl, tr, br, bl]` in logical points.
        corner_radii: [f32; 4],
        /// Clip mask shape (`Box`, `Circle`, `Squircle`, `Bevel`, `Hexagon`, or `HexagonPointy`).
        shape: RectShape,
        /// 2D transform `[scale, rotate_rad, translate_x, translate_y]`.
        transform: [f32; 4],
    },
    /// Shaped multi-span rich text run supporting bold, italic, code pills, mentions, and links.
    RichText {
        /// Logical layout text bounds.
        rect: Rect,
        /// Ordered inline styled spans.
        spans: Vec<OwnedSpan>,
        /// Default text color for unstyled spans.
        default_color: Color,
        /// Pill background color for [`SpanKind::Code`] spans.
        code_bg: Color,
        /// Pill background color for [`SpanKind::Mention`] spans.
        mention_bg: Color,
        /// Color used for [`SpanKind::Link`] text and underlines.
        link_color: Color,
        /// Font size in logical points.
        size: f32,
        /// Optional registered custom or system font family name.
        font_family: Option<String>,
        /// Enables multi-line wrapping inside `rect.w`.
        wrap: bool,
        /// Truncates overflowing single-line text with `...`.
        ellipsis: bool,
        /// Horizontal alignment inside `rect`.
        align: TextAlign,
        /// Extra letter spacing in `em` units.
        tracking: f32,
        /// Line-height multiplier relative to `size`.
        line_height: f32,
        /// 2D transform `[scale, rotate_rad, translate_x, translate_y]`.
        transform: [f32; 4],
    },
    /// GPU `sdSegment` polyline sparkline curve with optional under-curve fill.
    Sparkline {
        /// Logical plot area rectangle.
        rect: Rect,
        /// Normalized or arbitrary sample values (`min..max` scaled cleanly).
        samples: Vec<f32>,
        /// Polyline stroke color.
        color: Color,
        /// Optional shaded area fill color under the curve.
        fill_color: Option<Color>,
        /// Stroke width in logical points.
        stroke_width: f32,
    },
    /// Lightweight GPU `sdSegment` vector stroke batch for icons, checkmarks, chevrons, and spinners.
    Segments {
        /// Logical bounding rectangle for this stroke batch.
        rect: Rect,
        /// Stroke segments in normalized `[0..1]` or local logical coordinates.
        segments: Vec<StrokeSegment>,
        /// When `true`, segment coordinates scale by `rect.w`/`rect.h` and stroke width by `rect.w.min(rect.h)`.
        normalized: bool,
    },
    /// Embedded 2D canvas primitives and/or 3D scene snapshot rendered inside `rect`.
    Viewport {
        /// Logical viewport bounds.
        rect: Rect,
        /// Batched 2D primitives and custom shader/instanced passes.
        canvas: Vec<Canvas2DCmd>,
        /// Resolved 3D camera + mesh draw list snapshot.
        scene: SceneSnapshot,
    },
    /// Pushes an intersection scissor rectangle onto the active clip stack.
    PushClip(Rect),
    /// Pops the most recent scissor rectangle from the clip stack.
    PopClip,
}

/// Flat per-frame command buffer separating base UI from deferred global overlays.
#[derive(Clone, Debug, Default)]
pub struct DrawList {
    /// Commands emitted in base document flow order.
    pub base_cmds: Vec<DrawCmd>,
    /// Commands emitted in deferred global overlay order.
    pub overlay_cmds: Vec<DrawCmd>,
}

impl DrawList {
    /// Clears draw commands while preserving allocated capacity.
    pub fn clear(&mut self) {
        self.base_cmds.clear();
        self.overlay_cmds.clear();
    }

    /// Iterates all draw commands in render order (base commands followed by overlays).
    pub fn all_commands(&self) -> impl Iterator<Item = &DrawCmd> {
        self.base_cmds.iter().chain(self.overlay_cmds.iter())
    }
}
