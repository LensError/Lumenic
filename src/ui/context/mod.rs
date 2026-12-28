mod input_router;
mod layout;
mod style;

pub use style::{BoxStyle, ButtonResponse, RichResponse, StyleBuilder, TextInputResponse};

use std::collections::{HashMap, HashSet};

use crate::gfx::viewport::{Canvas2DCmd, Scene3D, SceneSnapshot, TextureFilter};
use crate::sys::id::{IdStack, WidgetId};
use crate::ui::draw::{DrawCmd, DrawList, OwnedSpan, Role, SemanticNode, SpanKind, StrokeSegment};
use crate::ui::physics::{FlipState, RippleEffect, SpringState, TweenState};
use crate::ui::types::{
    Align, Color, CsdAction, CsdStyle, CursorIcon, GestureResponse, Gradient, ImageFit, Justify,
    Key, Modifiers, PerfStats, PointerButton, Rect, RectShape, Span, TextAlign, TextureId, Theme,
};

pub(crate) const NONE_NODE: u32 = u32::MAX;
const DOUBLE_CLICK_WINDOW_S: f64 = 0.4;
const TOOLTIP_DELAY_S: f32 = 0.4;

/// Immediate-mode composable widget trait implemented by configure-before-build widget structs.
///
/// Widgets can be emitted either via `widget.show(ui)` or uniformly via `ui.add(widget)`.
pub trait Widget {
    /// Interactive response or style builder returned after emitting this widget.
    type Response<'u>;

    /// Emits this widget into `ui` and returns its response.
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u>;
}

/// Visual styling overrides for floating tooltips emitted by `.tooltip(...)` / `UiContext::tooltip`.
#[derive(Clone, Debug, PartialEq)]
pub struct TooltipStyle {
    /// Background color (defaults to `theme.surface`).
    pub bg: Option<Color>,
    /// Border width in logical points (defaults to `1.0`).
    pub border_width: Option<f32>,
    /// Border color (defaults to `theme.border`).
    pub border_color: Option<Color>,
    /// Text foreground color (defaults to `theme.text`).
    pub fg: Option<Color>,
    /// Font size in logical points (defaults to `12.0`).
    pub font_size: Option<f32>,
    /// Corner radius in logical points (defaults to `6.0`).
    pub radius: Option<f32>,
    /// Horizontal and vertical padding `[px, py]` (defaults to `[8.0, 5.0]`).
    pub padding: Option<[f32; 2]>,
    /// Drop shadow `(blur, color)` (`None` disables shadow).
    pub shadow: Option<(f32, Color)>,
    /// Hover delay in seconds before showing (defaults to `0.4`).
    pub delay_s: Option<f32>,
}

impl Default for TooltipStyle {
    fn default() -> Self {
        Self {
            bg: None,
            border_width: None,
            border_color: None,
            fg: None,
            font_size: None,
            radius: None,
            padding: None,
            shadow: Some((10.0, Color::rgba(0, 0, 0, 125))),
            delay_s: None,
        }
    }
}

/// Visual styling overrides for the floating drag ghost overlay emitted by `UiContext::drag_source`.
#[derive(Clone, Debug, PartialEq)]
pub struct DragGhostStyle {
    /// Background color (defaults to semi-opaque `theme.surface`).
    pub bg: Option<Color>,
    /// Border width in logical points (defaults to `1.5`).
    pub border_width: Option<f32>,
    /// Border color (defaults to `theme.primary`).
    pub border_color: Option<Color>,
    /// Text foreground color (defaults to `theme.text`).
    pub fg: Option<Color>,
    /// Font size in logical points (defaults to `12.0`).
    pub font_size: Option<f32>,
    /// Corner radius in logical points (defaults to `theme.radius`).
    pub radius: Option<f32>,
    /// Horizontal and vertical padding `[px, py]` (defaults to `[10.0, 6.0]`).
    pub padding: Option<[f32; 2]>,
    /// Drop shadow `(blur, color)` (`None` disables shadow).
    pub shadow: Option<(f32, Color)>,
}

impl Default for DragGhostStyle {
    fn default() -> Self {
        Self {
            bg: None,
            border_width: None,
            border_color: None,
            fg: None,
            font_size: None,
            radius: None,
            padding: None,
            shadow: Some((12.0, Color::rgba(0, 0, 0, 120))),
        }
    }
}

/// Payload carried by an active in-UI drag-and-drop operation (`UiContext::drag_source` / `drop_target`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DragPayload {
    /// Application-defined MIME-like or domain tag (e.g. `"layer"`, `"file_id"`, `"card"`).
    pub kind: String,
    /// Serialized item identifier or payload data.
    pub data: String,
    /// Human-readable preview caption rendered inside the floating drag ghost.
    pub label: String,
}

/// Shaped glyph metric in unscrolled text-local logical coordinates for exact hit-testing and caret math.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GlyphMetric {
    pub start: usize,
    pub end: usize,
    pub x: f32,
    pub w: f32,
}

/// Shaped visual line in unscrolled text-local logical coordinates.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LineMetric {
    pub top: f32,
    pub height: f32,
    pub width: f32,
    pub align_x: f32,
    pub start_byte: usize,
    pub end_byte: usize,
    pub glyphs: Vec<GlyphMetric>,
}

/// Cached exact shaped text geometry for interactive text inputs and selectable labels.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct TextLayoutSnapshot {
    pub text_rect: Rect,
    pub total_w: f32,
    pub total_h: f32,
    pub line_height: f32,
    pub lines: Vec<LineMetric>,
}

impl TextLayoutSnapshot {
    /// Builds a fallback monospace snapshot when no `GlyphAtlas` measurer is attached (e.g. headless unit tests).
    pub(crate) fn fallback_plain(
        text: &str,
        text_rect: Rect,
        font_sz: f32,
        line_height_mult: f32,
        wrap: bool,
    ) -> Self {
        let char_w = (font_sz * 0.56).max(1.0);
        let lh = (font_sz * line_height_mult.max(0.5)).max(1.0);
        let max_cols = if wrap && text_rect.w > char_w {
            (text_rect.w / char_w).floor().max(1.0) as usize
        } else {
            usize::MAX
        };
        let mut lines = Vec::new();
        let mut y = 0.0_f32;
        let mut max_w = 0.0_f32;
        let mut raw_start = 0usize;
        for raw_line in text.split('\n') {
            let mut cur_start = raw_start;
            let mut cur_glyphs = Vec::new();
            let mut col = 0usize;
            for (rel_b, ch) in raw_line.char_indices() {
                if wrap && col >= max_cols && !cur_glyphs.is_empty() {
                    let end_b = raw_start + rel_b;
                    let w = col as f32 * char_w;
                    max_w = max_w.max(w);
                    lines.push(LineMetric {
                        top: y,
                        height: lh,
                        width: w,
                        align_x: 0.0,
                        start_byte: cur_start,
                        end_byte: end_b,
                        glyphs: core::mem::take(&mut cur_glyphs),
                    });
                    y += lh;
                    cur_start = end_b;
                    col = 0;
                }
                let b0 = raw_start + rel_b;
                let b1 = b0 + ch.len_utf8();
                cur_glyphs.push(GlyphMetric {
                    start: b0,
                    end: b1,
                    x: col as f32 * char_w,
                    w: char_w,
                });
                col += 1;
            }
            let end_b = raw_start + raw_line.len();
            let w = col as f32 * char_w;
            max_w = max_w.max(w);
            lines.push(LineMetric {
                top: y,
                height: lh,
                width: w,
                align_x: 0.0,
                start_byte: cur_start,
                end_byte: end_b,
                glyphs: cur_glyphs,
            });
            y += lh;
            raw_start = end_b + 1;
        }
        Self {
            text_rect,
            total_w: max_w,
            total_h: y.max(lh),
            line_height: lh,
            lines,
        }
    }

    /// Maps an unscrolled text-local point `(lx, ly)` to the closest UTF-8 byte boundary.
    pub(crate) fn hit_test_local(&self, lx: f32, ly: f32) -> usize {
        if self.lines.is_empty() {
            return 0;
        }
        let line_idx = self
            .lines
            .iter()
            .position(|l| ly < l.top + l.height)
            .unwrap_or(self.lines.len() - 1);
        let line = &self.lines[line_idx];
        let rx = lx - line.align_x;
        if rx <= 0.0 || line.glyphs.is_empty() {
            return line.start_byte;
        }
        for g in &line.glyphs {
            if rx < g.x + g.w * 0.5 {
                return g.start;
            }
        }
        line.end_byte
    }

    /// Returns the visual line index and unscrolled local caret `[x, y, h]` for `byte_offset`.
    pub(crate) fn caret_local(&self, byte_offset: usize) -> (usize, f32, f32, f32) {
        if self.lines.is_empty() {
            return (0, 0.0, 0.0, self.line_height.max(12.0));
        }
        let mut chosen = self.lines.len() - 1;
        for (i, l) in self.lines.iter().enumerate() {
            if byte_offset <= l.end_byte {
                chosen = i;
                break;
            }
        }
        let line = &self.lines[chosen];
        let x = if byte_offset <= line.start_byte {
            line.align_x
        } else {
            let mut cx = line.align_x + line.width;
            for g in &line.glyphs {
                if byte_offset <= g.start {
                    cx = line.align_x + g.x;
                    break;
                }
                if byte_offset <= g.end {
                    cx = line.align_x + g.x + g.w;
                    break;
                }
            }
            cx
        };
        (chosen, x, line.top, line.height)
    }

    /// Returns unscrolled local selection highlight rectangles for UTF-8 byte range `[s0, s1)`.
    pub(crate) fn selection_rects_local(&self, s0: usize, s1: usize) -> Vec<Rect> {
        let mut out = Vec::new();
        if s1 <= s0 || self.lines.is_empty() {
            return out;
        }
        for line in &self.lines {
            let ov0 = s0.max(line.start_byte);
            let ov1 = s1.min(line.end_byte);
            if ov1 < ov0 || (ov1 == ov0 && !(s0 <= line.end_byte && s1 > line.end_byte)) {
                continue;
            }
            let x0 = if ov0 <= line.start_byte {
                line.align_x
            } else {
                line.glyphs
                    .iter()
                    .find(|g| ov0 < g.end)
                    .map_or(line.align_x + line.width, |g| line.align_x + g.x)
            };
            let mut x1 = if ov1 >= line.end_byte {
                line.align_x + line.width
            } else {
                line.glyphs
                    .iter()
                    .find(|g| ov1 <= g.start)
                    .map_or(line.align_x + line.width, |g| line.align_x + g.x)
            };
            if s1 > line.end_byte && (x1 - x0) < 4.0 {
                x1 = x0 + 6.0;
            }
            if x1 > x0 + 0.5 {
                out.push(Rect::new(x0, line.top, x1 - x0, line.height));
            }
        }
        out
    }

    /// Moves `byte_offset` visually up/down by `line_delta` rows preserving `preferred_x`.
    pub(crate) fn move_visual_vertical(
        &self,
        byte_offset: usize,
        line_delta: isize,
        preferred_x: Option<f32>,
    ) -> (usize, f32) {
        if self.lines.is_empty() {
            return (0, 0.0);
        }
        let (cur_line, cur_x, _, _) = self.caret_local(byte_offset);
        let target_x = preferred_x.unwrap_or(cur_x);
        let next_line =
            (cur_line as isize + line_delta).clamp(0, (self.lines.len() - 1) as isize) as usize;
        let l = &self.lines[next_line];
        let next_byte = self.hit_test_local(target_x, l.top + l.height * 0.5);
        (next_byte, target_x)
    }

    /// Returns the start or end byte offset of the visual line containing `byte_offset`.
    pub(crate) fn visual_line_edge(&self, byte_offset: usize, end: bool) -> usize {
        if self.lines.is_empty() {
            return 0;
        }
        let (line_idx, _, _, _) = self.caret_local(byte_offset);
        if end {
            self.lines[line_idx].end_byte
        } else {
            self.lines[line_idx].start_byte
        }
    }
}

/// Internal text measurement hook implemented by `gfx::text::GlyphAtlas`.
pub(crate) trait TextMeasure {
    fn measure_plain(
        &mut self,
        text: &str,
        font_size: f32,
        max_width: Option<f32>,
        wrap: bool,
        ellipsis: bool,
    ) -> [f32; 2];

    fn measure_plain_weighted(
        &mut self,
        text: &str,
        font_size: f32,
        weight: u16,
        max_width: Option<f32>,
        wrap: bool,
        ellipsis: bool,
    ) -> [f32; 2] {
        let _ = weight;
        self.measure_plain(text, font_size, max_width, wrap, ellipsis)
    }

    #[allow(clippy::too_many_arguments)]
    fn measure_plain_styled(
        &mut self,
        text: &str,
        font_size: f32,
        weight: u16,
        mono: bool,
        max_width: Option<f32>,
        wrap: bool,
        ellipsis: bool,
    ) -> [f32; 2] {
        let _ = mono;
        self.measure_plain_weighted(text, font_size, weight, max_width, wrap, ellipsis)
    }

    #[allow(clippy::too_many_arguments)]
    fn measure_plain_formatted(
        &mut self,
        text: &str,
        font_size: f32,
        weight: u16,
        mono: bool,
        font_family: Option<&str>,
        tracking: f32,
        line_height: f32,
        max_width: Option<f32>,
        wrap: bool,
        ellipsis: bool,
    ) -> [f32; 2] {
        let _ = (font_family, tracking, line_height);
        self.measure_plain_styled(text, font_size, weight, mono, max_width, wrap, ellipsis)
    }

    fn measure_rich(
        &mut self,
        spans: &[OwnedSpan],
        font_size: f32,
        max_width: Option<f32>,
        wrap: bool,
        ellipsis: bool,
    ) -> [f32; 2];

    #[allow(clippy::too_many_arguments)]
    fn measure_rich_formatted(
        &mut self,
        spans: &[OwnedSpan],
        font_size: f32,
        font_family: Option<&str>,
        tracking: f32,
        line_height: f32,
        max_width: Option<f32>,
        wrap: bool,
        ellipsis: bool,
    ) -> [f32; 2] {
        let _ = (font_family, tracking, line_height);
        self.measure_rich(spans, font_size, max_width, wrap, ellipsis)
    }

    #[allow(clippy::too_many_arguments)]
    fn measure_rich_link_rects(
        &mut self,
        spans: &[OwnedSpan],
        rect: Rect,
        font_size: f32,
        font_family: Option<&str>,
        wrap: bool,
        align: TextAlign,
        tracking: f32,
        line_height: f32,
    ) -> Vec<(usize, Rect)> {
        let _ = (font_family, align, tracking);
        let char_w = (font_size * 0.58).max(1.0);
        let lh = (font_size * line_height.max(0.5)).max(1.0);
        let mut cursor_x = rect.x;
        let mut cursor_y = rect.y;
        let max_x = if wrap && rect.w > 0.0 {
            rect.x + rect.w
        } else {
            f32::INFINITY
        };
        let mut out = Vec::new();
        for (idx, sp) in spans.iter().enumerate() {
            let sw = sp.text.chars().count() as f32 * char_w;
            if wrap && cursor_x > rect.x && cursor_x + sw > max_x {
                cursor_x = rect.x;
                cursor_y += lh;
            }
            if sp.kind == SpanKind::Link {
                out.push((idx, Rect::new(cursor_x, cursor_y, sw.max(8.0), lh)));
            }
            cursor_x += sw;
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn layout_plain_snapshot(
        &mut self,
        text: &str,
        rect: Rect,
        font_size: f32,
        weight: u16,
        mono: bool,
        font_family: Option<&str>,
        wrap: bool,
        align: TextAlign,
        tracking: f32,
        line_height: f32,
    ) -> TextLayoutSnapshot {
        let _ = (weight, mono, font_family, align, tracking);
        TextLayoutSnapshot::fallback_plain(text, rect, font_size, line_height, wrap)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AxisKind {
    Row,
    Col,
    Grid,
    ZStack,
    Leaf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OverlayKind {
    Modal,
    Popup,
    Tooltip,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct OverlayEntry {
    pub id: WidgetId,
    pub kind: OverlayKind,
    pub bounds: Rect,
    pub trigger_rect: Rect,
    pub trap_focus: bool,
    pub dismiss_on_outside_click: bool,
    pub dismiss_on_escape: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ScrollHitTarget {
    pub id: WidgetId,
    pub bounds: Rect,
    pub clip: Option<Rect>,
    pub is_overlay: bool,
    pub axis_x: bool,
    pub axis_y: bool,
    pub max_x: f32,
    pub max_y: f32,
}

#[derive(Clone, Debug, Default)]
pub(crate) enum NodePayload {
    #[default]
    None,
    Text(String),
    Rich {
        spans: Vec<OwnedSpan>,
        links: Vec<(WidgetId, String)>,
    },
    Sparkline(Vec<f32>),
    Segments {
        segments: Vec<StrokeSegment>,
        normalized: bool,
    },
    Image(TextureId),
    Viewport(Box<(Vec<Canvas2DCmd>, SceneSnapshot)>),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Style {
    pub pad_l: f32,
    pub pad_r: f32,
    pub pad_t: f32,
    pub pad_b: f32,
    pub margin_l: f32,
    pub margin_r: f32,
    pub margin_t: f32,
    pub margin_b: f32,
    pub gap: f32,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub min_w: Option<f32>,
    pub max_w: Option<f32>,
    pub min_h: Option<f32>,
    pub max_h: Option<f32>,
    pub grow: f32,
    pub shrink: f32,
    pub bg: Option<Color>,
    pub fg: Option<Color>,
    pub border_width: f32,
    pub border_color: Color,
    pub radius: f32,
    pub shape: RectShape,
    pub font_size: Option<f32>,
    pub font_weight: Option<u16>,
    pub mono: bool,
    pub wrap: bool,
    pub ellipsis: bool,
    pub justify: Justify,
    pub align: Option<Align>,
    pub align_self: Option<Align>,
    pub text_align: TextAlign,
    pub opacity: f32,
    pub clip: bool,
    pub flex_wrap: bool,
    pub no_scrollbar: bool,
    pub no_focus_ring: bool,
    pub passthrough: bool,
    pub selectable: bool,
    pub svg_fg_tint: bool,
    pub line_height: f32,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            pad_l: 0.0,
            pad_r: 0.0,
            pad_t: 0.0,
            pad_b: 0.0,
            margin_l: 0.0,
            margin_r: 0.0,
            margin_t: 0.0,
            margin_b: 0.0,
            gap: 0.0,
            width: None,
            height: None,
            min_w: None,
            max_w: None,
            min_h: None,
            max_h: None,
            grow: 0.0,
            shrink: 0.0,
            bg: None,
            fg: None,
            border_width: 0.0,
            border_color: Color::TRANSPARENT,
            radius: 0.0,
            shape: RectShape::Box,
            font_size: None,
            font_weight: None,
            mono: false,
            wrap: false,
            ellipsis: false,
            justify: Justify::Start,
            align: None,
            align_self: None,
            text_align: TextAlign::Left,
            opacity: 1.0,
            clip: false,
            flex_wrap: false,
            no_scrollbar: false,
            no_focus_ring: false,
            passthrough: false,
            selectable: false,
            svg_fg_tint: false,
            line_height: 1.35,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ExtraStyle {
    pub shadow_blur: f32,
    pub shadow_color: Color,
    pub glass: bool,
    pub anim_layout_id: Option<WidgetId>,
    pub cursor_glow: bool,
    pub shimmer: bool,
    pub pos: Option<[f32; 2]>,
    pub offset: Option<[f32; 2]>,
    pub clamp_viewport: bool,
    pub placeholder: Option<String>,
    pub tooltip: Option<String>,
    pub image_tint: Color,
    pub image_fit: ImageFit,
    pub image_filter: TextureFilter,
    pub image_size: Option<[u32; 2]>,
    pub fill_color: Option<Color>,
    pub fill_auto: bool,
    pub stroke_width: f32,
    pub hover_bg: Option<Color>,
    pub active_bg: Option<Color>,
    pub hover_fg: Option<Color>,
    pub active_fg: Option<Color>,
    pub hover_bd: Option<Color>,
    pub focus_bd: Option<Color>,
    pub focus_ring_width: Option<f32>,
    pub focus_ring_offset: Option<f32>,
    pub focus_ring_color: Option<Color>,
    pub disabled_bg: Option<Color>,
    pub disabled_fg: Option<Color>,
    pub ripple: Option<bool>,
    pub scrollbar_w: Option<f32>,
    pub scrollbar_track: Option<Color>,
    pub scrollbar_thumb: Option<Color>,
    pub corner_radii: Option<[f32; 4]>,
    pub border_sides: Option<[f32; 4]>,
    pub border_sides_color: Color,
    pub width_frac: Option<f32>,
    pub height_frac: Option<f32>,
    pub aspect_ratio: Option<f32>,
    pub sticky_top: Option<f32>,
    pub grid_cols: Option<usize>,
    pub grid_min_col_w: Option<f32>,
    pub tracking: f32,
    pub selection_bg: Option<Color>,
    pub cursor: Option<CursorIcon>,
    pub hit_slop: f32,
    pub bg_grad: Option<Gradient>,
    pub bd_grad: Option<Gradient>,
    pub scale: f32,
    pub rotate_rad: f32,
    pub translate: [f32; 2],
    pub font_family: Option<String>,
    pub corner_fillet: f32,
    pub z_index: i16,
    pub transition_ms: f32,
    pub caret_color: Option<Color>,
    pub placeholder_color: Option<Color>,
}

impl Default for ExtraStyle {
    fn default() -> Self {
        Self {
            shadow_blur: 0.0,
            shadow_color: Color::TRANSPARENT,
            glass: false,
            anim_layout_id: None,
            cursor_glow: false,
            shimmer: false,
            pos: None,
            offset: None,
            clamp_viewport: false,
            placeholder: None,
            tooltip: None,
            image_tint: Color::WHITE,
            image_fit: ImageFit::Fill,
            image_filter: TextureFilter::Linear,
            image_size: None,
            fill_color: None,
            fill_auto: false,
            stroke_width: 2.0,
            hover_bg: None,
            active_bg: None,
            hover_fg: None,
            active_fg: None,
            hover_bd: None,
            focus_bd: None,
            focus_ring_width: None,
            focus_ring_offset: None,
            focus_ring_color: None,
            disabled_bg: None,
            disabled_fg: None,
            ripple: None,
            scrollbar_w: None,
            scrollbar_track: None,
            scrollbar_thumb: None,
            corner_radii: None,
            border_sides: None,
            border_sides_color: Color::TRANSPARENT,
            width_frac: None,
            height_frac: None,
            aspect_ratio: None,
            sticky_top: None,
            grid_cols: None,
            grid_min_col_w: None,
            tracking: 0.0,
            selection_bg: None,
            cursor: None,
            hit_slop: 0.0,
            bg_grad: None,
            bd_grad: None,
            scale: 1.0,
            rotate_rad: 0.0,
            translate: [0.0, 0.0],
            font_family: None,
            corner_fillet: 0.0,
            z_index: 0,
            transition_ms: 0.0,
            caret_color: None,
            placeholder_color: None,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct HitNode {
    pub id: WidgetId,
    pub bounds: Rect,
    pub clip: Option<Rect>,
    pub focusable: bool,
    pub enabled: bool,
    pub is_overlay: bool,
    pub cursor: Option<CursorIcon>,
    pub inv_xform: Option<[f32; 4]>,
    pub ripple: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ScrollState {
    pub target_y: f32,
    pub spring: SpringState,
    pub max_y: f32,
    pub target_x: f32,
    pub spring_x: SpringState,
    pub max_x: f32,
    pub total_h: f32,
    pub inner_h: f32,
    pub total_w: f32,
    pub inner_w: f32,
    pub scrollbar_drag_offset: Option<f32>,
}

impl Default for ScrollState {
    fn default() -> Self {
        Self {
            target_y: 0.0,
            spring: SpringState::new(0.0),
            max_y: 0.0,
            target_x: 0.0,
            spring_x: SpringState::new(0.0),
            max_x: 0.0,
            total_h: 0.0,
            inner_h: 0.0,
            total_w: 0.0,
            inner_w: 0.0,
            scrollbar_drag_offset: None,
        }
    }
}

pub(crate) fn scrollbar_widget_id(scroll_id: WidgetId) -> WidgetId {
    WidgetId(scroll_id.0 ^ 0x517C_C1B7_2722_0A95)
}

pub(crate) fn hscrollbar_widget_id(scroll_id: WidgetId) -> WidgetId {
    WidgetId(scroll_id.0 ^ 0x2545_F491_4F6C_DD1D)
}

#[derive(Clone, Debug)]
pub(crate) struct LayoutNode {
    pub id: WidgetId,
    pub role: Role,
    pub kind: AxisKind,
    pub style: Style,
    pub extra: u32,
    pub label: String,
    pub semantic_value: Option<String>,
    pub payload: NodePayload,
    pub is_scroll: bool,
    pub scroll_axis_x: bool,
    pub scroll_axis_y: bool,
    pub scroll_offset_y: f32,
    pub focusable: bool,
    pub hit_testable: bool,
    pub enabled: bool,
    pub is_overlay: bool,
    pub first_child: u32,
    pub last_child: u32,
    pub next_sibling: u32,
    pub child_count: u32,
    pub intrinsic_w: f32,
    pub intrinsic_h: f32,
    pub content_w: f32,
    pub content_h: f32,
    pub rect: Rect,
}

impl LayoutNode {
    pub(crate) fn new_leaf(id: WidgetId, role: Role, label: String) -> Self {
        Self {
            id,
            role,
            kind: AxisKind::Leaf,
            style: Style::default(),
            extra: NONE_NODE,
            label,
            semantic_value: None,
            payload: NodePayload::None,
            is_scroll: false,
            scroll_axis_x: false,
            scroll_axis_y: false,
            scroll_offset_y: 0.0,
            focusable: false,
            hit_testable: false,
            enabled: true,
            is_overlay: false,
            first_child: NONE_NODE,
            last_child: NONE_NODE,
            next_sibling: NONE_NODE,
            child_count: 0,
            intrinsic_w: 0.0,
            intrinsic_h: 0.0,
            content_w: 0.0,
            content_h: 0.0,
            rect: Rect::ZERO,
        }
    }
}

impl Default for LayoutNode {
    fn default() -> Self {
        Self::new_leaf(WidgetId(0), Role::Container, String::new())
    }
}

/// Immediate-mode UI frame builder, 2-pass layout engine, physics runtime, and input router.
pub struct UiContext {
    pub(crate) ids: IdStack,
    pub(crate) theme: Theme,
    draw_list: DrawList,
    pending_semantics: Vec<SemanticNode>,
    semantics: Vec<SemanticNode>,
    pending_hits: Vec<HitNode>,
    pending_interacts: Vec<(usize, usize, HitNode)>,
    hits: Vec<HitNode>,
    pending_rects: HashMap<WidgetId, Rect>,
    pub(crate) prev_rects: HashMap<WidgetId, Rect>,
    pub(crate) nodes: Vec<LayoutNode>,
    pub(crate) extra_styles: Vec<ExtraStyle>,
    pool_high_water_bytes: usize,
    pub(crate) container_stack: Vec<usize>,
    overlay_roots: Vec<usize>,
    pub(crate) prev_overlays: Vec<OverlayEntry>,
    pub(crate) pending_overlays: Vec<OverlayEntry>,
    pub(crate) dismiss_overlay_id: Option<WidgetId>,
    pub(crate) outside_click_dismiss_id: Option<WidgetId>,
    pub(crate) modal_focus_ids: Vec<WidgetId>,
    pub(crate) pending_modal_focus_ids: Vec<WidgetId>,
    pub(crate) active_modal_overlay_id: Option<WidgetId>,
    prev_scroll_targets: Vec<ScrollHitTarget>,
    pub(crate) pending_scroll_targets: Vec<ScrollHitTarget>,
    pub(crate) active_scroll_y_id: Option<WidgetId>,
    pub(crate) active_scroll_x_id: Option<WidgetId>,
    pub(crate) click_consumed: bool,
    pub(crate) disabled_scope_depth: u32,
    pub(crate) viewport_w: f32,
    pub(crate) viewport_h: f32,
    scale_factor: f32,
    pub(crate) pointer_pos: Option<[f32; 2]>,
    prev_pointer_pos: Option<[f32; 2]>,
    pub(crate) frame_pointer_delta: [f32; 2],
    pub(crate) frame_scroll_delta: [f32; 2],
    pub(crate) hovered_id: Option<WidgetId>,
    pub(crate) just_pressed_id: Option<WidgetId>,
    pub(crate) just_pressed_pos: Option<[f32; 2]>,
    pub(crate) pressed_id: Option<WidgetId>,
    pub(crate) clicked_id: Option<WidgetId>,
    pressed_right_id: Option<WidgetId>,
    pub(crate) right_clicked_id: Option<WidgetId>,
    last_click_id: Option<WidgetId>,
    last_click_time_s: f64,
    pub(crate) double_clicked_id: Option<WidgetId>,
    pub(crate) focused_id: Option<WidgetId>,
    pub(crate) focus_visible: bool,
    pub(crate) focused_is_text: bool,
    pub(crate) focused_caret: Option<(WidgetId, usize)>,
    pub(crate) focused_selection: Option<(WidgetId, usize, usize)>,
    pub(crate) activated_id: Option<WidgetId>,
    pub(crate) last_key_pressed: Option<Key>,
    pub(crate) last_modifiers: Modifiers,
    pub(crate) pending_key_events: Vec<(Key, Modifiers)>,
    pub(crate) pending_ime_preedit: Option<String>,
    pub(crate) pending_ime_commit: Option<String>,
    pub(crate) capturing_keybind_id: Option<WidgetId>,
    pub(crate) captured_key: Option<(WidgetId, Key)>,
    // Focused widget that handles Escape itself (inline editors), so the key does not also
    // dismiss the enclosing overlay. Set during a frame, read by the input router before the next.
    pub(crate) escape_capture_id: Option<WidgetId>,
    pub(crate) captured_chord: Option<(WidgetId, Modifiers, Key)>,
    pub(crate) open_dropdown_id: Option<WidgetId>,
    pub(crate) dismiss_requested: bool,
    pub(crate) has_csd_titlebar: bool,
    pub(crate) csd_titlebar_height: f32,
    pub(crate) window_icon_tex: Option<TextureId>,
    pub(crate) prev_disabled_ids: HashSet<WidgetId>,
    pending_disabled_ids: HashSet<WidgetId>,
    pub(crate) focused_tab_indent: bool,
    pub(crate) prev_caret_rects: HashMap<WidgetId, Rect>,
    pub(crate) prev_text_layouts: HashMap<WidgetId, TextLayoutSnapshot>,
    // Rects whose content follows the pointer (chart crosshairs/tooltips): any pointer move inside
    // one requests a redraw even when the hovered node is unchanged.
    pub(crate) pending_pointer_track_rects: Vec<Rect>,
    // (node id, width the widget assumed from `prev_rects`); a mismatch after layout requests one
    // more frame so fill-width content converges without waiting for input.
    pending_width_probes: Vec<(WidgetId, f32)>,
    pub(crate) prev_pointer_track_rects: Vec<Rect>,
    pub(crate) pending_text_layouts: HashMap<WidgetId, TextLayoutSnapshot>,
    pub(crate) focused_text_scroll: Option<(WidgetId, f32, f32)>,
    pub(crate) focused_caret_visible: bool,
    pub(crate) focused_caret_rect_cache: Option<Rect>,
    has_active_cursor_glow: bool,
    has_active_shimmer: bool,
    has_active_tooltip_timer: bool,
    hover_anchor_id: Option<WidgetId>,
    hover_elapsed_s: f32,
    pending_tooltip: Option<(Rect, String)>,
    next_wake_at_s: Option<f64>,
    dirty: bool,
    elapsed_time_s: f64,
    last_dt_s: f32,
    shimmer_phase: f32,
    springs: HashMap<WidgetId, (SpringState, f32, f32)>,
    tweens: HashMap<WidgetId, TweenState>,
    flips: HashMap<WidgetId, FlipState>,
    ripples: Vec<RippleEffect>,
    pub(crate) scroll_states: HashMap<WidgetId, ScrollState>,
    scroll_label_ids: HashMap<String, WidgetId>,
    pending_scroll_to_bottom: HashSet<WidgetId>,
    pending_scrollbar_rects: HashMap<WidgetId, (Rect, Rect)>,
    pub(crate) prev_scrollbar_rects: HashMap<WidgetId, (Rect, Rect)>,
    pending_hscrollbar_rects: HashMap<WidgetId, (Rect, Rect)>,
    pub(crate) prev_hscrollbar_rects: HashMap<WidgetId, (Rect, Rect)>,
    pub(crate) scroll_into_view_target: Option<WidgetId>,
    pub(crate) active_scroll_stack: Vec<(WidgetId, Rect, bool, bool)>,
    pending_in_view: HashSet<WidgetId>,
    prev_in_view: HashSet<WidgetId>,
    pub(crate) widget_text_states: HashMap<WidgetId, crate::ui::text_edit::TextEditState>,
    pub(crate) open_combobox_id: Option<WidgetId>,
    pub(crate) combobox_highlight: HashMap<WidgetId, usize>,
    // Single open floating picker (color or date popover); opening one closes the other.
    pub(crate) open_picker_id: Option<WidgetId>,
    pub(crate) color_picker_hsv: HashMap<WidgetId, [f32; 3]>,
    // Per-widget unsnapped drag accumulators (knob step snapping); removed on release.
    pub(crate) drag_accum: HashMap<WidgetId, f32>,
    // CommandPalette ranking keyed by (query, limit, labels) fingerprint, reused while unchanged.
    pub(crate) palette_rank_cache:
        HashMap<WidgetId, (u64, Vec<(usize, crate::ui::widgets::FuzzyMatch)>)>,
    pub(crate) range_drag_thumb: HashMap<WidgetId, u8>,
    pub(crate) number_scrub: Option<(WidgetId, f32, f64)>,
    pub(crate) table_resize_drag: Option<(WidgetId, f32, f32)>,
    pub(crate) tree_depth: u16,
    pub(crate) has_active_indeterminate: bool,
    text_select_anchor: Option<(WidgetId, usize)>,
    text_select_range: Option<(WidgetId, usize, usize)>,
    pub(crate) texture_sizes: HashMap<TextureId, [u32; 2]>,
    pub(crate) animated_frames: HashMap<TextureId, usize>,
    pub(crate) code_copy_feedback: HashMap<WidgetId, f64>,
    pub(crate) drag_candidate: Option<(WidgetId, [f32; 2], DragPayload)>,
    pub(crate) active_drag: Option<(WidgetId, DragPayload)>,
    pub(crate) dropped_drag: Option<([f32; 2], DragPayload)>,
    pub(crate) open_menu_bar: Option<(WidgetId, WidgetId)>,
    pub(crate) active_menu_bar_id: Option<WidgetId>,
    pub(crate) open_submenu_id: Option<WidgetId>,
    pub(crate) tooltip_style: TooltipStyle,
    pub(crate) drag_ghost_style: DragGhostStyle,
    pub(crate) viewport_scenes: HashMap<WidgetId, Scene3D>,
    pub(crate) viewport_raw_fbo_id: Option<u32>,
    hud_visible: bool,
    hud_hotkey_enabled: bool,
    perf_stats: PerfStats,
    frame_gen: u64,
    state_last_seen: HashMap<WidgetId, u64>,
    pub(crate) vlist_prefix_scratch: Vec<f32>,
}

impl Default for UiContext {
    fn default() -> Self {
        Self::new()
    }
}

impl UiContext {
    /// Creates a new `UiContext` with pre-allocated reusable layout and style pools.
    pub fn new() -> Self {
        Self {
            ids: IdStack::new(),
            theme: Theme::default(),
            draw_list: DrawList::default(),
            pending_semantics: Vec::new(),
            semantics: Vec::new(),
            pending_hits: Vec::new(),
            pending_interacts: Vec::new(),
            hits: Vec::new(),
            pending_rects: HashMap::new(),
            prev_rects: HashMap::new(),
            nodes: Vec::with_capacity(256),
            extra_styles: Vec::with_capacity(64),
            pool_high_water_bytes: 0,
            container_stack: Vec::with_capacity(32),
            overlay_roots: Vec::new(),
            prev_overlays: Vec::new(),
            pending_overlays: Vec::new(),
            dismiss_overlay_id: None,
            outside_click_dismiss_id: None,
            modal_focus_ids: Vec::new(),
            pending_modal_focus_ids: Vec::new(),
            active_modal_overlay_id: None,
            prev_scroll_targets: Vec::new(),
            pending_scroll_targets: Vec::new(),
            active_scroll_y_id: None,
            active_scroll_x_id: None,
            click_consumed: false,
            disabled_scope_depth: 0,
            viewport_w: 1024.0,
            viewport_h: 700.0,
            scale_factor: 1.0,
            pointer_pos: None,
            prev_pointer_pos: None,
            frame_pointer_delta: [0.0, 0.0],
            frame_scroll_delta: [0.0, 0.0],
            hovered_id: None,
            just_pressed_id: None,
            just_pressed_pos: None,
            pressed_id: None,
            clicked_id: None,
            pressed_right_id: None,
            right_clicked_id: None,
            last_click_id: None,
            last_click_time_s: -10.0,
            double_clicked_id: None,
            focused_id: None,
            focus_visible: false,
            focused_is_text: false,
            focused_caret: None,
            focused_selection: None,
            activated_id: None,
            last_key_pressed: None,
            last_modifiers: Modifiers::default(),
            pending_key_events: Vec::new(),
            pending_ime_preedit: None,
            pending_ime_commit: None,
            capturing_keybind_id: None,
            captured_key: None,
            escape_capture_id: None,
            captured_chord: None,
            open_dropdown_id: None,
            dismiss_requested: false,
            has_csd_titlebar: false,
            csd_titlebar_height: 0.0,
            window_icon_tex: None,
            prev_disabled_ids: HashSet::new(),
            pending_disabled_ids: HashSet::new(),
            focused_tab_indent: false,
            prev_caret_rects: HashMap::new(),
            prev_text_layouts: HashMap::new(),
            pending_pointer_track_rects: Vec::new(),
            pending_width_probes: Vec::new(),
            prev_pointer_track_rects: Vec::new(),
            pending_text_layouts: HashMap::new(),
            focused_text_scroll: None,
            focused_caret_visible: true,
            focused_caret_rect_cache: None,
            has_active_cursor_glow: false,
            has_active_shimmer: false,
            has_active_tooltip_timer: false,
            hover_anchor_id: None,
            hover_elapsed_s: 0.0,
            pending_tooltip: None,
            next_wake_at_s: None,
            dirty: true,
            elapsed_time_s: 0.0,
            last_dt_s: 0.0,
            shimmer_phase: 0.0,
            springs: HashMap::new(),
            tweens: HashMap::new(),
            flips: HashMap::new(),
            ripples: Vec::new(),
            scroll_states: HashMap::new(),
            scroll_label_ids: HashMap::new(),
            pending_scroll_to_bottom: HashSet::new(),
            pending_scrollbar_rects: HashMap::new(),
            prev_scrollbar_rects: HashMap::new(),
            pending_hscrollbar_rects: HashMap::new(),
            prev_hscrollbar_rects: HashMap::new(),
            scroll_into_view_target: None,
            active_scroll_stack: Vec::new(),
            pending_in_view: HashSet::new(),
            prev_in_view: HashSet::new(),
            widget_text_states: HashMap::new(),
            open_combobox_id: None,
            combobox_highlight: HashMap::new(),
            open_picker_id: None,
            color_picker_hsv: HashMap::new(),
            drag_accum: HashMap::new(),
            palette_rank_cache: HashMap::new(),
            range_drag_thumb: HashMap::new(),
            number_scrub: None,
            table_resize_drag: None,
            tree_depth: 0,
            has_active_indeterminate: false,
            text_select_anchor: None,
            text_select_range: None,
            texture_sizes: HashMap::new(),
            animated_frames: HashMap::new(),
            code_copy_feedback: HashMap::new(),
            drag_candidate: None,
            active_drag: None,
            dropped_drag: None,
            open_menu_bar: None,
            active_menu_bar_id: None,
            open_submenu_id: None,
            tooltip_style: TooltipStyle::default(),
            drag_ghost_style: DragGhostStyle::default(),
            viewport_scenes: HashMap::new(),
            viewport_raw_fbo_id: None,
            hud_visible: false,
            hud_hotkey_enabled: true,
            perf_stats: PerfStats::default(),
            frame_gen: 0,
            state_last_seen: HashMap::new(),
            vlist_prefix_scratch: Vec::new(),
        }
    }

    /// Emits any widget implementing [`Widget`] into this context.
    pub fn add<W: Widget>(&mut self, widget: W) -> W::Response<'_> {
        widget.show(self)
    }

    /// Sets global styling overrides for floating tooltips (`.tooltip(...)` / `UiContext::tooltip`).
    pub fn set_tooltip_style(&mut self, style: TooltipStyle) {
        if self.tooltip_style != style {
            self.tooltip_style = style;
            self.dirty = true;
        }
    }

    /// Sets global styling overrides for the floating in-UI drag ghost pill.
    pub fn set_drag_ghost_style(&mut self, style: DragGhostStyle) {
        if self.drag_ghost_style != style {
            self.drag_ghost_style = style;
            self.dirty = true;
        }
    }

    /// Returns whether the built-in `F12` telemetry overlay HUD is currently visible.
    pub fn is_hud_visible(&self) -> bool {
        self.hud_visible
    }

    /// Alias for [`UiContext::is_hud_visible`]: returns whether the built-in telemetry HUD is visible.
    pub fn hud_visible(&self) -> bool {
        self.hud_visible
    }

    /// Explicitly shows or hides the built-in `F12` telemetry overlay HUD.
    pub fn set_hud_visible(&mut self, visible: bool) {
        if self.hud_visible != visible {
            self.hud_visible = visible;
            self.dirty = true;
        }
    }

    /// Returns whether pressing `F12` automatically toggles the built-in telemetry HUD.
    pub fn hud_hotkey_enabled(&self) -> bool {
        self.hud_hotkey_enabled
    }

    /// Enables or disables the built-in `F12` hotkey that toggles the telemetry HUD.
    ///
    /// Defaults to `true`. Set to `false` in embedded hosts where the host application owns `F12`.
    pub fn set_hud_hotkey_enabled(&mut self, enabled: bool) {
        self.hud_hotkey_enabled = enabled;
    }

    /// Returns the latest frame performance telemetry counters.
    pub fn perf_stats(&self) -> PerfStats {
        self.perf_stats
    }

    /// Records GPU batch and atlas metrics measured by `Renderer`.
    pub fn update_renderer_perf(
        &mut self,
        render_ms: f32,
        sdf_instances: usize,
        atlas_size: [u32; 2],
        atlas_occupancy: f32,
    ) {
        self.perf_stats.render_time_ms = render_ms;
        self.perf_stats.sdf_instances = sdf_instances;
        self.perf_stats.glyph_atlas_size = atlas_size;
        self.perf_stats.glyph_atlas_occupancy = atlas_occupancy;
    }

    /// Records GPU timer query and vertex/instance buffer byte telemetry.
    pub(crate) fn update_gpu_perf(&mut self, gpu_time_ms: Option<f32>, gpu_buffer_bytes: usize) {
        self.perf_stats.gpu_time_ms = gpu_time_ms;
        self.perf_stats.gpu_buffer_bytes = gpu_buffer_bytes;
    }

    /// Returns a reference to the active theme.
    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    /// Replaces the active theme and marks the UI dirty when changed.
    pub fn set_theme(&mut self, theme: Theme) {
        if self.theme != theme {
            self.theme = theme;
            self.dirty = true;
        }
    }

    /// Returns the last known pointer position in logical coordinates.
    pub fn pointer_pos(&self) -> Option<[f32; 2]> {
        self.pointer_pos
    }

    /// Returns the current viewport `[width, height]` in logical points.
    pub fn viewport_size(&self) -> [f32; 2] {
        [self.viewport_w, self.viewport_h]
    }

    /// Computes the deterministic `WidgetId` for `label` within the current ID scope.
    pub fn id(&self, label: &str) -> WidgetId {
        self.ids.id(label)
    }

    /// Returns the laid-out `Rect` of `id` from the last completed frame, if present.
    /// Returns the last computed caret screen rectangle for a focused `input` or `textarea` by `id_label`.
    pub fn caret_rect(&self, id_label: &str) -> Option<Rect> {
        let id = self.ids.id(id_label);
        self.prev_caret_rects.get(&id).copied()
    }

    /// Returns the last computed caret screen rectangle for the currently focused text input, if any.
    pub fn focused_caret_rect(&self) -> Option<Rect> {
        self.focused_caret_rect_cache
    }

    /// Returns the laid-out `Rect` of widget `id` from the last completed frame, if present.
    pub fn prev_rect(&self, id: WidgetId) -> Option<Rect> {
        self.prev_rects.get(&id).copied()
    }

    /// Returns the laid-out `Rect` of the scoped `label` from the last completed frame, if present.
    pub fn prev_rect_by_label(&self, label: &str) -> Option<Rect> {
        let id = self.resolve_scroll_id(label);
        self.prev_rects.get(&id).copied()
    }

    /// Returns the high-water mark of the per-frame layout node and style pools in bytes.
    pub fn pool_high_water_bytes(&self) -> usize {
        self.pool_high_water_bytes
    }

    pub(crate) fn extra(&self, idx: usize) -> Option<&ExtraStyle> {
        let ex = self.nodes[idx].extra;
        if ex == NONE_NODE {
            None
        } else {
            self.extra_styles.get(ex as usize)
        }
    }

    pub(crate) fn extra_mut(&mut self, idx: usize) -> &mut ExtraStyle {
        let ex = self.nodes[idx].extra;
        if ex != NONE_NODE {
            return &mut self.extra_styles[ex as usize];
        }
        let new_idx = self.extra_styles.len() as u32;
        self.extra_styles.push(ExtraStyle::default());
        self.nodes[idx].extra = new_idx;
        &mut self.extra_styles[new_idx as usize]
    }

    pub(crate) fn append_child(&mut self, parent_idx: usize, child_idx: usize) {
        self.nodes[child_idx].next_sibling = NONE_NODE;
        let last = self.nodes[parent_idx].last_child;
        if last == NONE_NODE {
            self.nodes[parent_idx].first_child = child_idx as u32;
        } else {
            self.nodes[last as usize].next_sibling = child_idx as u32;
        }
        self.nodes[parent_idx].last_child = child_idx as u32;
        self.nodes[parent_idx].child_count = self.nodes[parent_idx].child_count.saturating_add(1);
    }

    pub(crate) fn nth_child(&self, parent_idx: usize, n: usize) -> Option<usize> {
        let mut cur = self.nodes[parent_idx].first_child;
        let mut i = 0usize;
        while cur != NONE_NODE {
            if i == n {
                return Some(cur as usize);
            }
            cur = self.nodes[cur as usize].next_sibling;
            i += 1;
        }
        None
    }

    /// Runs `f` inside a deterministic string ID scope (`push_id` / `pop_id`).
    pub fn scope<R>(&mut self, label: &str, f: impl FnOnce(&mut UiContext) -> R) -> R {
        self.ids.push_id(label);
        let res = f(self);
        self.ids.pop_id();
        res
    }

    /// Runs `f` inside a deterministic numeric ID scope (`push_u64` / `pop_id`).
    pub fn scope_u64<R>(&mut self, value: u64, f: impl FnOnce(&mut UiContext) -> R) -> R {
        self.ids.push_u64(value);
        let res = f(self);
        self.ids.pop_id();
        res
    }

    /// Runs `f` with interactive controls enabled (`true`) or disabled (`false`) across the subtree.
    pub fn enabled_scope<R>(&mut self, enabled: bool, f: impl FnOnce(&mut UiContext) -> R) -> R {
        if !enabled {
            self.disabled_scope_depth = self.disabled_scope_depth.saturating_add(1);
        }
        let res = f(self);
        if !enabled {
            self.disabled_scope_depth = self.disabled_scope_depth.saturating_sub(1);
        }
        res
    }

    /// Returns `true` when the current scope allows interaction (not inside `enabled_scope(false)`).
    pub fn is_scope_enabled(&self) -> bool {
        self.disabled_scope_depth == 0
    }

    /// Schedules a one-shot wake timer `delay_s` seconds from now so `LoopMode::Idle` sleeps at 0% CPU until due.
    pub fn request_wake_in(&mut self, delay_s: f64) {
        if !delay_s.is_finite() {
            return;
        }
        let target = self.elapsed_time_s + delay_s.max(0.001);
        self.next_wake_at_s = Some(self.next_wake_at_s.map_or(target, |cur| cur.min(target)));
    }

    /// Returns seconds until the earliest scheduled one-shot wake timer, if any.
    pub fn next_wake_delay(&self) -> Option<f64> {
        self.next_wake_at_s
            .map(|target| (target - self.elapsed_time_s).max(0.001))
    }

    pub(crate) fn register_overlay(&mut self, entry: OverlayEntry) {
        if let Some(existing) = self.pending_overlays.iter_mut().find(|e| e.id == entry.id) {
            *existing = entry;
        } else {
            self.pending_overlays.push(entry);
        }
    }

    pub(crate) fn overlay_should_dismiss(&self, id: WidgetId) -> bool {
        if self.dismiss_overlay_id == Some(id) || self.outside_click_dismiss_id == Some(id) {
            return true;
        }
        self.prev_overlays.is_empty() && self.dismiss_requested
    }

    pub(crate) fn consume_click(&mut self) {
        self.click_consumed = true;
    }

    /// Pushes a scoped identifier onto the deterministic FNV-1a stack.
    pub fn push_id(&mut self, label: &str) {
        self.ids.push_id(label);
    }

    /// Pushes a numeric loop index onto the identifier stack.
    pub fn push_u64(&mut self, value: u64) {
        self.ids.push_u64(value);
    }

    /// Pops the current identifier scope.
    pub fn pop_id(&mut self) {
        self.ids.pop_id();
    }

    /// Returns duplicate interactive IDs detected during the current frame.
    pub fn id_collisions(&self) -> &[WidgetId] {
        self.ids.collisions()
    }

    /// Returns the laid-out `DrawList` produced by the last completed frame.
    pub fn draw_list(&self) -> &DrawList {
        &self.draw_list
    }

    /// Returns the semantic accessibility nodes from the last completed frame.
    pub fn semantics(&self) -> &[SemanticNode] {
        &self.semantics
    }

    /// Returns the currently keyboard-focused widget ID, if any.
    pub fn focused_id(&self) -> Option<WidgetId> {
        self.focused_id
    }

    /// Returns `true` when keyboard focus is currently held by a text-entry widget (`TextInput`).
    pub fn is_text_input_focused(&self) -> bool {
        self.focused_is_text
    }

    /// Sets or clears keyboard focus programmatically (also marks `focus_visible` when focusing).
    pub fn set_focus(&mut self, id: Option<WidgetId>) {
        if id.is_none() {
            self.clear_focus();
            return;
        }
        if self.focused_id != id {
            self.focused_id = id;
            self.focus_visible = true;
            self.scroll_into_view_target = id;
            self.sync_focused_is_text();
            self.dirty = true;
        }
    }

    /// Clears keyboard focus, active text-input caret/IME state, and any pending keybind capture.
    pub fn clear_focus(&mut self) {
        let had_focus = self.focused_id.take().is_some();
        let had_capture = self.capturing_keybind_id.take().is_some();
        let had_text = self.focused_is_text;
        self.focus_visible = false;
        self.focused_is_text = false;
        self.focused_caret = None;
        self.focused_selection = None;
        self.pending_ime_preedit = None;
        self.pending_ime_commit = None;
        if had_focus || had_capture || had_text {
            self.dirty = true;
        }
    }

    /// Returns the interactive widget ID currently under the pointer, if any.
    pub fn hovered_id(&self) -> Option<WidgetId> {
        self.hovered_id
    }

    /// Returns `true` if the pointer is currently over an interactive widget or any visible UI surface.
    ///
    /// Returns `false` when the pointer is outside the viewport (after [`UiContext::on_pointer_leave`])
    /// or over transparent click-through gaps between floating panels.
    pub fn is_pointer_over_ui(&self) -> bool {
        if self.hovered_id.is_some() {
            return true;
        }
        let Some([px, py]) = self.pointer_pos else {
            return false;
        };
        self.draw_list_contains_point(px, py)
    }

    /// Returns `true` if `key` was pressed this frame outside of text input and keybind capture.
    pub fn shortcut_pressed(&self, key: Key) -> bool {
        !self.focused_is_text
            && self.capturing_keybind_id.is_none()
            && self.last_key_pressed == Some(key)
    }

    /// Returns `true` if `Escape` dismissal was triggered before or during this frame.
    pub fn dismiss_requested(&self) -> bool {
        self.dismiss_requested
    }

    /// Returns `true` if the UI has pending state changes that require a redraw without clearing the latch.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Returns `true` if the UI needs a redraw and clears the dirty latch.
    pub fn take_dirty(&mut self) -> bool {
        let was_dirty = self.dirty;
        self.dirty = false;
        was_dirty
    }

    /// Marks the UI dirty so the next idle cycle schedules a redraw.
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Registers raw TTF/OTF/TTC font bytes globally using the font's embedded OpenType family names.
    pub fn register_font_bytes(&mut self, bytes: &[u8]) {
        crate::gfx::text::register_font_bytes(bytes);
        self.dirty = true;
    }

    /// Registers raw TTF/OTF/TTC font bytes globally under `name` (in addition to its embedded OpenType family names).
    pub fn register_font(&mut self, name: &str, bytes: &[u8]) {
        crate::gfx::text::register_font(name, bytes);
        self.dirty = true;
    }

    pub(crate) fn set_texture_sizes(&mut self, sizes: &HashMap<TextureId, [u32; 2]>) {
        self.texture_sizes.clear();
        for (&id, &sz) in sizes {
            self.texture_sizes.insert(id, sz);
        }
    }

    /// Advances all active springs, tweens, FLIP transitions, scroll springs, and ripples by `dt`.
    pub fn step_physics(&mut self, dt: f32) {
        let dt_pos = if dt.is_finite() && dt > 0.0 {
            dt.min(0.05)
        } else {
            0.0
        };
        self.last_dt_s = dt_pos;
        self.elapsed_time_s += f64::from(dt_pos);
        if dt_pos > 0.0 {
            self.perf_stats.frame_time_ms = dt_pos * 1000.0;
        }
        if dt_pos <= 0.0 {
            return;
        }

        for (spring, k, c) in self.springs.values_mut() {
            spring.step(dt_pos, *k, *c);
        }
        for tw in self.tweens.values_mut() {
            tw.step(dt_pos);
        }
        for flip in self.flips.values_mut() {
            flip.step(dt_pos);
        }
        for sc in self.scroll_states.values_mut() {
            sc.spring.step(dt_pos, 320.0, 34.0);
            sc.spring_x.step(dt_pos, 320.0, 34.0);
        }
        for ripple in &mut self.ripples {
            ripple.progress += dt_pos * 2.4;
        }
        self.ripples.retain(|r| r.progress < 1.0);

        if self.has_active_shimmer {
            self.shimmer_phase = (self.shimmer_phase + dt_pos * 1.1) % 1.0;
        }
        if self.pointer_pos.is_some()
            && self.hovered_id == self.hover_anchor_id
            && (self.hovered_id.is_some() || self.has_active_tooltip_timer)
        {
            self.hover_elapsed_s = (self.hover_elapsed_s + dt_pos).min(10.0);
        }
    }

    /// Returns total accumulated UI time in seconds.
    pub fn elapsed_time_s(&self) -> f64 {
        self.elapsed_time_s
    }

    pub(crate) fn last_dt_s(&self) -> f32 {
        self.last_dt_s
    }

    /// Returns `true` while any continuous frame-rate animation (spring, tween, FLIP layout, scroll, ripple, shimmer, or indeterminate indicator) is active.
    ///
    /// One-shot timers (toasts, tooltip hover delays, caret blink) use [`Self::next_wake_delay`] so `LoopMode::Idle` stays at 0% CPU between wakes.
    pub fn has_active_animations(&self) -> bool {
        self.has_active_shimmer
            || self.has_active_indeterminate
            || !self.ripples.is_empty()
            || self.springs.values().any(|(s, _, _)| !s.is_settled())
            || self.tweens.values().any(|t| !t.spring.is_settled())
            || self.flips.values().any(|f| {
                !f.x.is_settled() || !f.y.is_settled() || !f.w.is_settled() || !f.h.is_settled()
            })
            || self
                .scroll_states
                .values()
                .any(|s| !s.spring.is_settled() || !s.spring_x.is_settled())
    }

    /// Interruptible damped harmonic spring keyed by `id_label` within the current ID scope.
    pub fn spring(&mut self, id_label: &str, target: f32, stiffness: f32, damping: f32) -> f32 {
        let id = self.ids.id(id_label);
        self.touch_state(id);
        let entry = self
            .springs
            .entry(id)
            .or_insert_with(|| (SpringState::new(target), stiffness, damping));
        entry.0.target = target;
        entry.1 = stiffness;
        entry.2 = damping;
        entry.0.value
    }

    /// Smooth velocity-preserving property tween over `duration_ms` keyed by `id_label`.
    pub fn anim(&mut self, id_label: &str, target: f32, duration_ms: f32) -> f32 {
        let id = self.ids.id(id_label);
        self.touch_state(id);
        let entry = self
            .tweens
            .entry(id)
            .or_insert_with(|| TweenState::new(target, duration_ms));
        entry.spring.target = target;
        entry.duration_ms = duration_ms;
        entry.spring.value
    }

    /// Reusable low-level pointer and scroll gesture recognizer on an explicit `rect`.
    ///
    /// Participates in tree/Z-order relative to sibling widgets and enclosing containers.
    pub fn interact(&mut self, id: WidgetId, rect: Rect) -> GestureResponse {
        let _ = self.ids.register_interactive(id);
        let parent_idx = self.container_stack.last().copied().unwrap_or(0);
        let child_pos = self.nodes[parent_idx].child_count as usize;
        let is_overlay = self.nodes[parent_idx].is_overlay;
        self.pending_interacts.push((
            parent_idx,
            child_pos,
            HitNode {
                id,
                bounds: rect,
                clip: None,
                focusable: false,
                enabled: true,
                is_overlay,
                cursor: None,
                inv_xform: None,
                ripple: false,
            },
        ));
        let hovered = self.hovered_id == Some(id);
        let dragging = self.pressed_id == Some(id);
        GestureResponse {
            hovered,
            clicked: self.clicked_id == Some(id) || self.activated_id == Some(id),
            double_clicked: self.double_clicked_id == Some(id),
            right_clicked: self.right_clicked_id == Some(id),
            dragging,
            delta: if dragging {
                self.frame_pointer_delta
            } else {
                [0.0, 0.0]
            },
            scroll_delta: if hovered {
                self.frame_scroll_delta
            } else {
                [0.0, 0.0]
            },
        }
    }

    /// Begins a new layout frame for a viewport sized in logical points at `scale_factor`.
    pub fn begin_frame(&mut self, width: f32, height: f32, scale_factor: f32) {
        self.ids.clear_frame();
        self.escape_capture_id = None;
        self.pending_width_probes.clear();
        self.draw_list.clear();
        self.pending_semantics.clear();
        self.pending_hits.clear();
        self.pending_interacts.clear();
        self.pending_rects.clear();
        self.pending_scrollbar_rects.clear();
        self.pending_hscrollbar_rects.clear();
        self.active_scroll_stack.clear();
        self.pending_in_view.clear();
        self.pending_disabled_ids.clear();
        self.pending_text_layouts.clear();
        self.pending_overlays.clear();
        self.pending_modal_focus_ids.clear();
        self.pending_scroll_targets.clear();
        self.nodes.clear();
        self.extra_styles.clear();
        self.container_stack.clear();
        self.overlay_roots.clear();
        self.focused_caret = None;
        self.focused_selection = None;
        self.focused_text_scroll = None;
        self.focused_caret_visible = true;
        self.focused_caret_rect_cache = None;
        self.focused_tab_indent = false;
        self.has_csd_titlebar = false;
        self.csd_titlebar_height = 0.0;
        self.has_active_tooltip_timer = false;
        self.has_active_indeterminate = false;
        self.click_consumed = false;
        self.disabled_scope_depth = 0;
        self.active_menu_bar_id = None;
        self.tree_depth = 0;
        self.pending_tooltip = None;
        self.next_wake_at_s = None;
        self.resolve_active_scroll_targets();

        self.viewport_w = width.max(0.0);
        self.viewport_h = height.max(0.0);
        self.scale_factor = if scale_factor.is_finite() && scale_factor > 0.0 {
            scale_factor
        } else {
            1.0
        };

        let root_id = self.ids.id("__root__");
        let mut root = LayoutNode::new_leaf(root_id, Role::Window, String::from("Window"));
        root.kind = AxisKind::Col;
        root.style.width = Some(self.viewport_w);
        root.style.height = Some(self.viewport_h);
        root.intrinsic_w = self.viewport_w;
        root.intrinsic_h = self.viewport_h;
        root.content_w = self.viewport_w;
        root.content_h = self.viewport_h;
        root.rect = Rect::new(0.0, 0.0, self.viewport_w, self.viewport_h);
        self.nodes.push(root);
        self.container_stack.push(0);
    }

    fn resolve_active_scroll_targets(&mut self) {
        self.active_scroll_y_id = None;
        self.active_scroll_x_id = None;
        let Some([px, py]) = self.pointer_pos else {
            return;
        };
        let [dx, dy] = self.frame_scroll_delta;
        if dx == 0.0 && dy == 0.0 {
            return;
        }
        let pointer_in_overlay = self
            .hits
            .iter()
            .any(|h| h.is_overlay && h.enabled && h.bounds.contains(px, py));

        let pick_axis = |targets: &[ScrollHitTarget],
                         states: &HashMap<WidgetId, ScrollState>,
                         want_x: bool,
                         delta: f32|
         -> Option<WidgetId> {
            let mut fallback: Option<WidgetId> = None;
            for t in targets.iter().rev() {
                if pointer_in_overlay && !t.is_overlay {
                    continue;
                }
                if !pointer_in_overlay && t.is_overlay {
                    continue;
                }
                let axis_ok = if want_x { t.axis_x } else { t.axis_y };
                if !axis_ok || !t.bounds.contains(px, py) {
                    continue;
                }
                if t.clip.is_some_and(|c| !c.contains(px, py)) {
                    continue;
                }
                let max_scroll = if want_x { t.max_x } else { t.max_y };
                if max_scroll <= 0.5 {
                    continue;
                }
                if fallback.is_none() {
                    fallback = Some(t.id);
                }
                let cur =
                    states
                        .get(&t.id)
                        .map_or(0.0, |s| if want_x { s.target_x } else { s.target_y });
                let can_move = if delta < 0.0 {
                    cur < max_scroll - 0.5
                } else {
                    cur > 0.5
                };
                if can_move {
                    return Some(t.id);
                }
            }
            fallback
        };

        if dy != 0.0 {
            self.active_scroll_y_id =
                pick_axis(&self.prev_scroll_targets, &self.scroll_states, false, dy);
        }
        if dx != 0.0 {
            self.active_scroll_x_id =
                pick_axis(&self.prev_scroll_targets, &self.scroll_states, true, dx);
        } else if dy != 0.0 && self.active_scroll_y_id.is_none() {
            // Standalone horizontal scroller fallback when no vertical scroller owns the wheel.
            self.active_scroll_x_id =
                pick_axis(&self.prev_scroll_targets, &self.scroll_states, true, dy);
        }
    }

    /// Finalizes 2-pass layout using heuristic text metrics.
    pub fn end_frame(&mut self) {
        self.end_frame_internal(None);
    }

    /// Finalizes 2-pass layout using a `TextMeasure` implementation (`GlyphAtlas`).
    pub(crate) fn end_frame_with(&mut self, measurer: &mut dyn TextMeasure) {
        self.end_frame_internal(Some(measurer));
    }

    fn end_frame_internal(&mut self, mut measurer: Option<&mut dyn TextMeasure>) {
        #[cfg(not(target_arch = "wasm32"))]
        let t_layout = std::time::Instant::now();

        self.container_stack.truncate(1);

        self.measure_node(
            0,
            self.theme.font_size,
            Some(self.viewport_w),
            &mut measurer,
        );
        let root_rect = Rect::new(0.0, 0.0, self.viewport_w, self.viewport_h);
        self.layout_node(0, root_rect, self.scale_factor, &mut measurer);
        self.apply_flip_transitions(0);

        self.has_active_cursor_glow = false;
        self.has_active_shimmer = false;
        let mut nodes = core::mem::take(&mut self.nodes);
        self.flush_interacts(0, 0, None);
        let mut child_pos = 0usize;
        let mut cid_u32 = nodes[0].first_child;
        while cid_u32 != NONE_NODE {
            let cid = cid_u32 as usize;
            let next = nodes[cid].next_sibling;
            self.emit_node(&mut nodes, cid, false, None, false, &mut measurer);
            child_pos += 1;
            self.flush_interacts(0, child_pos, None);
            cid_u32 = next;
        }
        self.nodes = nodes;

        if self.hud_visible {
            self.emit_telemetry_hud();
        }
        if let Some((anchor, tip_text)) = self.pending_tooltip.take() {
            self.emit_tooltip_overlay(anchor, &tip_text);
        }
        if let (Some((_, ref drag)), Some([px, py])) = (&self.active_drag, self.pointer_pos) {
            let ghost_label = drag.label.clone();
            let gs = self.drag_ghost_style.clone();
            let surface = self.theme.surface;
            let bg = gs
                .bg
                .unwrap_or_else(|| Color::rgba(surface.r, surface.g, surface.b, 235));
            let bd_w = gs.border_width.unwrap_or(1.5);
            let bd_col = gs.border_color.unwrap_or(self.theme.primary);
            let text_col = gs.fg.unwrap_or(self.theme.text);
            let font_sz = gs.font_size.unwrap_or(12.0);
            let radius = gs.radius.unwrap_or(self.theme.radius);
            let [pad_x, pad_y] = gs.padding.unwrap_or([10.0, 6.0]);
            self.ids.push_id("__drag_ghost__");
            let mut ov = self.overlay(|ui| {
                ui.txt(&ghost_label).sz(font_sz).semibold().fg(text_col);
            });
            ov = ov
                .pos(px + 12.0, py + 12.0)
                .clamp_viewport()
                .px(pad_x)
                .py(pad_y)
                .bg(bg)
                .r(radius)
                .passthrough();
            if bd_w > 0.0 {
                ov = ov.bd(bd_w, bd_col);
            }
            if let Some((blur, scol)) = gs.shadow {
                if blur > 0.0 {
                    ov = ov.shadow(blur, scol);
                }
            }
            let _ = ov;
            self.ids.pop_id();
        }

        let topmost_modal_id = self
            .pending_overlays
            .iter()
            .rev()
            .find(|e| e.kind == OverlayKind::Modal && e.trap_focus)
            .map(|e| e.id);
        self.active_modal_overlay_id = topmost_modal_id;

        let overlay_roots = core::mem::take(&mut self.overlay_roots);
        for &oid in &overlay_roots {
            let overlay_avail_w = {
                let node = &self.nodes[oid];
                let ex = self.extra(oid);
                let x = ex.and_then(|e| e.pos).map_or(0.0, |p| p[0]);
                if let Some(w) = node.style.width {
                    Some(w.min(self.viewport_w))
                } else if node.style.grow > 0.0 {
                    Some((self.viewport_w - x).max(0.0))
                } else {
                    None
                }
            };
            self.measure_node(oid, self.theme.font_size, overlay_avail_w, &mut measurer);
            let overlay_rect = {
                let node = &self.nodes[oid];
                let ex = self.extra(oid);
                let mut x = ex.and_then(|e| e.pos).map_or(0.0, |p| p[0]);
                let mut y = ex.and_then(|e| e.pos).map_or(0.0, |p| p[1]);
                let w = if node.style.grow > 0.0 && node.style.width.is_none() {
                    (self.viewport_w - x).max(0.0)
                } else {
                    node.style
                        .width
                        .unwrap_or(node.intrinsic_w)
                        .min(self.viewport_w)
                };
                let h = if node.style.grow > 0.0 && node.style.height.is_none() {
                    (self.viewport_h - y).max(0.0)
                } else {
                    node.style
                        .height
                        .unwrap_or(node.intrinsic_h)
                        .min(self.viewport_h)
                };
                if ex.is_some_and(|e| e.clamp_viewport) {
                    let min_y = if self.has_csd_titlebar {
                        self.csd_titlebar_height.max(4.0)
                    } else {
                        4.0
                    };
                    x = x.min((self.viewport_w - w - 6.0).max(4.0)).max(4.0);
                    y = y.min((self.viewport_h - h - 6.0).max(min_y)).max(min_y);
                }
                Rect::new(x, y, w, h)
            };
            self.layout_node(oid, overlay_rect, self.scale_factor, &mut measurer);
            self.apply_flip_transitions(oid);
            let mut nodes = core::mem::take(&mut self.nodes);
            let in_active_modal = topmost_modal_id
                .is_some_and(|mid| nodes[oid].id == mid || subtree_contains_id(&nodes, oid, mid));
            self.emit_node(&mut nodes, oid, true, None, in_active_modal, &mut measurer);
            self.nodes = nodes;
        }
        self.overlay_roots = overlay_roots;

        for entry in &mut self.pending_overlays {
            if let Some(&r) = self.pending_rects.get(&entry.id) {
                entry.bounds = r;
            }
        }

        let pool_used = self
            .nodes
            .len()
            .saturating_mul(core::mem::size_of::<LayoutNode>())
            .saturating_add(
                self.extra_styles
                    .len()
                    .saturating_mul(core::mem::size_of::<ExtraStyle>()),
            );
        let pool_cap = self
            .nodes
            .capacity()
            .saturating_mul(core::mem::size_of::<LayoutNode>())
            .saturating_add(
                self.extra_styles
                    .capacity()
                    .saturating_mul(core::mem::size_of::<ExtraStyle>()),
            );
        if pool_used > self.pool_high_water_bytes {
            self.pool_high_water_bytes = pool_used;
        }
        self.perf_stats.draw_calls =
            self.draw_list.base_cmds.len() + self.draw_list.overlay_cmds.len();
        self.perf_stats.node_count = self.nodes.len();
        self.perf_stats.pool_used_bytes = pool_used;
        self.perf_stats.pool_capacity_bytes = pool_cap;
        self.perf_stats.pool_high_water_bytes = self.pool_high_water_bytes;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.perf_stats.layout_time_ms = t_layout.elapsed().as_secs_f32() * 1000.0;
        }

        core::mem::swap(&mut self.semantics, &mut self.pending_semantics);
        self.pending_semantics.clear();
        core::mem::swap(&mut self.hits, &mut self.pending_hits);
        self.pending_hits.clear();
        self.pending_interacts.clear();
        core::mem::swap(&mut self.prev_overlays, &mut self.pending_overlays);
        self.pending_overlays.clear();
        core::mem::swap(&mut self.modal_focus_ids, &mut self.pending_modal_focus_ids);
        self.pending_modal_focus_ids.clear();
        core::mem::swap(
            &mut self.prev_scroll_targets,
            &mut self.pending_scroll_targets,
        );
        self.pending_scroll_targets.clear();
        self.prune_stale_state();
        for (id, used_w) in self.pending_width_probes.drain(..) {
            if let Some(r) = self.pending_rects.get(&id) {
                if (r.w - used_w).abs() > 0.5 {
                    self.dirty = true;
                }
            }
        }
        core::mem::swap(&mut self.prev_rects, &mut self.pending_rects);
        self.pending_rects.clear();
        core::mem::swap(
            &mut self.prev_scrollbar_rects,
            &mut self.pending_scrollbar_rects,
        );
        self.pending_scrollbar_rects.clear();
        core::mem::swap(
            &mut self.prev_hscrollbar_rects,
            &mut self.pending_hscrollbar_rects,
        );
        self.pending_hscrollbar_rects.clear();
        self.scroll_into_view_target = None;
        core::mem::swap(&mut self.prev_in_view, &mut self.pending_in_view);
        self.pending_in_view.clear();
        core::mem::swap(&mut self.prev_disabled_ids, &mut self.pending_disabled_ids);
        self.pending_disabled_ids.clear();
        core::mem::swap(&mut self.prev_text_layouts, &mut self.pending_text_layouts);
        core::mem::swap(
            &mut self.prev_pointer_track_rects,
            &mut self.pending_pointer_track_rects,
        );
        self.pending_pointer_track_rects.clear();
        self.pending_text_layouts.clear();

        if let Some(fid) = self.focused_id {
            let still_valid = self
                .semantics
                .iter()
                .any(|n| n.id == fid && n.focusable && n.enabled);
            if !still_valid {
                self.focused_id = None;
            }
        }
        self.sync_focused_is_text();

        if let Some([px, py]) = self.pointer_pos {
            self.hovered_id = self.hit_test(px, py);
            if self.hovered_id != self.hover_anchor_id {
                self.hover_anchor_id = self.hovered_id;
                self.hover_elapsed_s = 0.0;
            }
        }

        self.frame_pointer_delta = [0.0, 0.0];
        self.frame_scroll_delta = [0.0, 0.0];
        self.just_pressed_id = None;
        self.just_pressed_pos = None;
        self.clicked_id = None;
        self.right_clicked_id = None;
        self.double_clicked_id = None;
        self.activated_id = None;
        self.last_key_pressed = None;
        self.pending_key_events.clear();
        self.pending_ime_preedit = None;
        self.pending_ime_commit = None;
        self.captured_key = None;
        self.captured_chord = None;
        self.dismiss_requested = false;
        self.dismiss_overlay_id = None;
        self.outside_click_dismiss_id = None;
        self.dropped_drag = None;
    }

    /// Requests a redraw on every pointer move inside `rect` (logical coordinates) next frame, for
    /// content that tracks the pointer within a single hit node (crosshairs, value tooltips).
    pub(crate) fn track_pointer_in(&mut self, rect: Rect) {
        self.pending_pointer_track_rects.push(rect);
    }

    /// Records that node `id` was built assuming width `used_w` (read from `prev_rects`). If the
    /// laid-out width differs, the frame is marked dirty so the next frame redraws immediately.
    pub(crate) fn probe_width(&mut self, id: WidgetId, used_w: f32) {
        self.pending_width_probes.push((id, used_w));
    }

    /// Makes nodes `from..` (built since `from = self.nodes.len()` was read) neither hit-testable
    /// nor focusable, e.g. content of an overlay that is animating closed.
    pub(crate) fn make_inert_from(&mut self, from: usize) {
        for node in self.nodes.iter_mut().skip(from) {
            node.hit_testable = false;
            node.focusable = false;
        }
    }

    /// Snaps every spring, tween, and FLIP transition to its target (headless snapshots).
    pub(crate) fn settle_animations(&mut self) {
        for (spring, _, _) in self.springs.values_mut() {
            spring.value = spring.target;
            spring.velocity = 0.0;
        }
        for tw in self.tweens.values_mut() {
            tw.spring.value = tw.spring.target;
            tw.spring.velocity = 0.0;
        }
    }

    /// Marks per-widget state keyed by `id` as live this frame so the stale-state sweep keeps it
    /// even when no laid-out node carries that id (derived spring, cursor, or accumulator keys).
    pub(crate) fn touch_state(&mut self, id: WidgetId) {
        self.state_last_seen.insert(id, self.frame_gen);
    }

    fn prune_stale_state(&mut self) {
        self.frame_gen = self.frame_gen.wrapping_add(1);
        if !self.frame_gen.is_multiple_of(60) {
            return;
        }
        let gen = self.frame_gen;
        let seen = &mut self.state_last_seen;
        let pending = &self.pending_rects;

        for id in self
            .springs
            .keys()
            .chain(self.tweens.keys())
            .chain(self.flips.keys())
            .chain(self.prev_caret_rects.keys())
            .chain(self.range_drag_thumb.keys())
            .chain(self.combobox_highlight.keys())
            .chain(self.code_copy_feedback.keys())
            .chain(self.viewport_scenes.keys())
            .chain(self.scroll_states.keys())
            .chain(self.widget_text_states.keys())
            .chain(self.color_picker_hsv.keys())
            .chain(self.drag_accum.keys())
            .chain(self.palette_rank_cache.keys())
            .copied()
        {
            if pending.contains_key(&id) {
                seen.insert(id, gen);
            } else {
                seen.entry(id).or_insert(gen);
            }
        }

        let is_live = |id: &WidgetId, ttl: u64| -> bool {
            gen.saturating_sub(seen.get(id).copied().unwrap_or(gen)) <= ttl
        };

        self.springs.retain(|id, _| is_live(id, 300));
        self.tweens.retain(|id, _| is_live(id, 300));
        self.flips.retain(|id, _| is_live(id, 300));
        self.prev_caret_rects.retain(|id, _| is_live(id, 300));
        self.range_drag_thumb.retain(|id, _| is_live(id, 300));
        self.combobox_highlight.retain(|id, _| is_live(id, 300));
        self.code_copy_feedback.retain(|id, _| is_live(id, 300));
        self.drag_accum.retain(|id, _| is_live(id, 300));
        self.palette_rank_cache.retain(|id, _| is_live(id, 300));
        self.viewport_scenes.retain(|id, _| is_live(id, 600));

        if self.scroll_states.len() > 256 {
            self.scroll_states.retain(|id, _| is_live(id, 1800));
            let live_scrolls = &self.scroll_states;
            self.scroll_label_ids
                .retain(|_, id| live_scrolls.contains_key(id));
        }
        if self.widget_text_states.len() > 256 {
            self.widget_text_states.retain(|id, _| is_live(id, 1800));
        }
        if self.color_picker_hsv.len() > 256 {
            self.color_picker_hsv.retain(|id, _| is_live(id, 1800));
        }

        seen.retain(|_, &mut last| gen.saturating_sub(last) <= 1800);
    }

    fn emit_telemetry_hud(&mut self) {
        let s = self.perf_stats;
        let pre_draws = self.draw_list.base_cmds.len() + self.draw_list.overlay_cmds.len();
        let pool_used = s.pool_used_bytes;
        let pool_cap = s.pool_capacity_bytes;
        let pool_hwm = s.pool_high_water_bytes;
        let id_cols = self.ids.collisions().len();
        let hud_x = (self.viewport_w - 278.0).max(8.0);
        self.ids.push_id("__f12_telemetry_hud__");
        self.overlay(|ui| {
            ui.txt("Lumenic Telemetry (F12)")
                .sz(12.0)
                .fg(Color::from_hex(0x8AB4F8));
            ui.txt(&format!(
                "Frame {:.2}ms | Layout {:.2}ms | Render {:.2}ms",
                s.frame_time_ms, s.layout_time_ms, s.render_time_ms
            ))
            .sz(11.0);
            ui.txt(&format!(
                "Draws {} | SDF {} | Nodes {}",
                pre_draws,
                s.sdf_instances,
                ui.nodes.len()
            ))
            .sz(11.0);
            ui.txt(&format!("Pool {pool_used}/{pool_cap} B (HWM {pool_hwm})"))
                .sz(11.0);
            ui.txt(&format!(
                "Atlas {}x{} ({:.1}%)",
                s.glyph_atlas_size[0],
                s.glyph_atlas_size[1],
                s.glyph_atlas_occupancy * 100.0
            ))
            .sz(11.0);
            let gpu_ms = s
                .gpu_time_ms
                .map_or_else(|| "n/a".to_owned(), |v| format!("{v:.2}ms"));
            let buf_kib = s.gpu_buffer_bytes as f32 / 1024.0;
            ui.txt(&format!("GPU {gpu_ms} | VBO {buf_kib:.1} KiB"))
                .sz(11.0);
            if id_cols > 0 {
                ui.txt(&format!("ID Collisions: {id_cols}"))
                    .sz(11.0)
                    .fg(Color::from_hex(0xF87171));
            }
        })
        .pos(hud_x, 12.0)
        .w(266.0)
        .p(10.0)
        .gap(4.0)
        .bg(Color::rgba(14, 17, 24, 228))
        .bd(1.0, Color::from_hex(0x475569))
        .r(8.0);
        self.ids.pop_id();
    }

    fn emit_tooltip_overlay(&mut self, anchor: Rect, text: &str) {
        if text.is_empty() {
            return;
        }
        let surface = self.theme.surface;
        let border = self.theme.border;
        let text_col = self.theme.text;
        let mut ty = anchor.y + anchor.h + 6.0;
        if ty + 32.0 > self.viewport_h && anchor.y > 40.0 {
            ty = (anchor.y - 32.0).max(4.0);
        }
        let ts = self.tooltip_style.clone();
        let tip_bg = ts.bg.unwrap_or(surface);
        let tip_bd_w = ts.border_width.unwrap_or(1.0);
        let tip_bd_col = ts.border_color.unwrap_or(border);
        let tip_fg = ts.fg.unwrap_or(text_col);
        let tip_sz = ts.font_size.unwrap_or(12.0);
        let tip_r = ts.radius.unwrap_or(6.0);
        let [tip_px, tip_py] = ts.padding.unwrap_or([8.0, 5.0]);
        self.ids.push_id("__tooltip_overlay__");
        let mut ov = self.overlay(|ui| {
            ui.txt(text).sz(tip_sz).fg(tip_fg);
        });
        let tip_id = ov.id();
        ov.ui.nodes[ov.node_idx].role = Role::Tooltip;
        ov = ov
            .pos(anchor.x, ty)
            .clamp_viewport()
            .px(tip_px)
            .py(tip_py)
            .bg(tip_bg)
            .r(tip_r);
        if tip_bd_w > 0.0 {
            ov = ov.bd(tip_bd_w, tip_bd_col);
        }
        if let Some((blur, scol)) = ts.shadow {
            if blur > 0.0 {
                ov = ov.shadow(blur, scol);
            }
        }
        let _ = ov;
        self.register_overlay(OverlayEntry {
            id: tip_id,
            kind: OverlayKind::Tooltip,
            bounds: self.prev_rects.get(&tip_id).copied().unwrap_or(Rect::ZERO),
            trigger_rect: anchor,
            trap_focus: false,
            dismiss_on_outside_click: false,
            dismiss_on_escape: false,
        });
        self.ids.pop_id();
    }

    /// Shows a hover-delayed floating tooltip near `anchor_rect` in the overlay pass.
    pub fn tooltip(&mut self, anchor_rect: Rect, text: &str) {
        if text.is_empty() {
            return;
        }
        let delay = self
            .tooltip_style
            .delay_s
            .unwrap_or(TOOLTIP_DELAY_S)
            .max(0.0);
        let hovered = self
            .pointer_pos
            .is_some_and(|[px, py]| anchor_rect.contains(px, py));
        if hovered {
            if self.hover_elapsed_s >= delay {
                self.pending_tooltip = Some((anchor_rect, String::from(text)));
            } else {
                self.has_active_tooltip_timer = true;
                self.request_wake_in(f64::from(delay - self.hover_elapsed_s));
            }
        }
    }

    /// Shows a hover-delayed custom UI tooltip near `anchor_rect` in the overlay pass.
    pub fn tooltip_ui<F: FnOnce(&mut UiContext)>(&mut self, anchor_rect: Rect, f: F) {
        let hovered = self
            .pointer_pos
            .is_some_and(|[px, py]| anchor_rect.contains(px, py));
        if !hovered {
            return;
        }
        if self.hover_elapsed_s < TOOLTIP_DELAY_S {
            self.has_active_tooltip_timer = true;
            self.request_wake_in(f64::from(TOOLTIP_DELAY_S - self.hover_elapsed_s));
            return;
        }
        let surface = self.theme.surface;
        let border = self.theme.border;
        let mut ty = anchor_rect.y + anchor_rect.h + 6.0;
        if ty + 48.0 > self.viewport_h && anchor_rect.y > 56.0 {
            ty = (anchor_rect.y - 48.0).max(4.0);
        }
        self.ids.push_id("__tooltip_custom_overlay__");
        let ov = self.overlay(f);
        ov.ui.nodes[ov.node_idx].role = Role::Tooltip;
        ov.pos(anchor_rect.x, ty)
            .clamp_viewport()
            .p(8.0)
            .gap(4.0)
            .bg(surface)
            .bd(1.0, border)
            .r(6.0)
            .shadow(10.0, Color::rgba(0, 0, 0, 125));
        self.ids.pop_id();
    }

    fn apply_flip_transitions(&mut self, idx: usize) {
        if let Some(fid) = self.extra(idx).and_then(|e| e.anim_layout_id) {
            let target = self.nodes[idx].rect;
            let flip = self
                .flips
                .entry(fid)
                .or_insert_with(|| FlipState::new(target));
            flip.set_target(target);
            self.nodes[idx].rect = flip.rect().snap(self.scale_factor);
        }
        let mut cid = self.nodes[idx].first_child;
        while cid != NONE_NODE {
            let next = self.nodes[cid as usize].next_sibling;
            self.apply_flip_transitions(cid as usize);
            cid = next;
        }
    }

    pub(crate) fn alloc_node(&mut self, mut node: LayoutNode, attach_to_parent: bool) -> usize {
        if self.disabled_scope_depth > 0 {
            node.enabled = false;
            node.focusable = false;
        }
        let idx = self.nodes.len();
        if attach_to_parent {
            if let Some(&parent_idx) = self.container_stack.last() {
                node.is_overlay = self.nodes[parent_idx].is_overlay;
                self.nodes.push(node);
                self.append_child(parent_idx, idx);
                return idx;
            }
        }
        self.nodes.push(node);
        idx
    }

    fn build_container<F: FnOnce(&mut UiContext)>(
        &mut self,
        kind: AxisKind,
        label: &str,
        explicit_id: Option<WidgetId>,
        is_overlay_root: bool,
        f: F,
    ) -> StyleBuilder<'_> {
        let id = explicit_id.unwrap_or_else(|| {
            let ordinal = self
                .container_stack
                .last()
                .map_or(0, |&p| self.nodes[p].child_count as usize);
            self.ids.push_u64(ordinal as u64);
            let derived = self.ids.id(label);
            self.ids.pop_id();
            derived
        });

        let mut node = LayoutNode::new_leaf(id, Role::Container, String::from(label));
        node.kind = kind;
        node.is_overlay = is_overlay_root;

        let idx = self.alloc_node(node, !is_overlay_root);
        if is_overlay_root {
            self.overlay_roots.push(idx);
        }

        self.ids.push_u64(id.0);
        self.container_stack.push(idx);
        f(self);
        self.container_stack.pop();
        self.ids.pop_id();

        StyleBuilder {
            ui: self,
            node_idx: idx,
            changed: false,
        }
    }

    pub(crate) fn container_with_id<F: FnOnce(&mut UiContext)>(
        &mut self,
        kind: AxisKind,
        label: &str,
        id: WidgetId,
        f: F,
    ) -> StyleBuilder<'_> {
        self.build_container(kind, label, Some(id), false, f)
    }

    pub(crate) fn build_container_overlay_with_id<F: FnOnce(&mut UiContext)>(
        &mut self,
        label: &str,
        id: WidgetId,
        f: F,
    ) -> StyleBuilder<'_> {
        self.build_container(AxisKind::Col, label, Some(id), true, f)
    }

    /// Returns the payload of an active in-UI drag operation, if one is currently in progress.
    pub fn active_drag(&self) -> Option<&DragPayload> {
        self.active_drag.as_ref().map(|(_, p)| p)
    }

    /// Wraps `f` in a draggable container that initiates an in-UI drag-and-drop operation carrying
    /// `(kind, data, preview_label)` once dragged past `4px` from press origin.
    pub fn drag_source<F: FnOnce(&mut UiContext)>(
        &mut self,
        id_label: &str,
        kind: &str,
        data: &str,
        preview_label: &str,
        f: F,
    ) -> StyleBuilder<'_> {
        let id = self.ids.id(id_label);
        let _ = self.ids.register_interactive(id);
        let enabled = self.is_scope_enabled() && !self.prev_disabled_ids.contains(&id);
        if enabled && self.just_pressed_id == Some(id) {
            if let Some(pos) = self.just_pressed_pos.or(self.pointer_pos) {
                self.drag_candidate = Some((
                    id,
                    pos,
                    DragPayload {
                        kind: String::from(kind),
                        data: String::from(data),
                        label: String::from(preview_label),
                    },
                ));
            }
        }
        let is_dragging_self = self.active_drag.as_ref().is_some_and(|(sid, _)| *sid == id);
        let mut builder = self.container_with_id(AxisKind::Col, id_label, id, f);
        let idx = builder.node_idx;
        builder.ui.nodes[idx].hit_testable = true;
        builder.ui.extra_mut(idx).cursor = Some(if is_dragging_self {
            CursorIcon::Grabbing
        } else {
            CursorIcon::Grab
        });
        if is_dragging_self {
            builder = builder.opacity(0.45);
        }
        builder
    }

    /// Wraps `f` in a drop target zone accepting drags whose `kind` matches `accept_kind` (or `"*"`
    /// for any kind). `f(ui, is_hovered_valid)` renders the zone, and `Some(DragPayload)` is
    /// returned on the frame a matching drag is released over this target.
    pub fn drop_target<F: FnOnce(&mut UiContext, bool)>(
        &mut self,
        id_label: &str,
        accept_kind: &str,
        f: F,
    ) -> Option<DragPayload> {
        let id = self.ids.id(id_label);
        let prev_rect = self.prev_rects.get(&id).copied();
        let kind_matches = |k: &str| accept_kind == "*" || k == accept_kind;
        let is_hovered_valid = self
            .active_drag
            .as_ref()
            .is_some_and(|(_, p)| kind_matches(&p.kind))
            && prev_rect
                .zip(self.pointer_pos)
                .is_some_and(|(r, [px, py])| r.contains(px, py));

        let dropped = if let Some(([dx, dy], ref payload)) = self.dropped_drag {
            if kind_matches(&payload.kind) && prev_rect.is_some_and(|r| r.contains(dx, dy)) {
                self.dropped_drag.take().map(|(_, p)| p)
            } else {
                None
            }
        } else {
            None
        };

        let _ = self.container_with_id(AxisKind::Col, id_label, id, |ui| {
            f(ui, is_hovered_valid);
        });
        dropped
    }

    /// Horizontal flex row container.
    pub fn row<F: FnOnce(&mut UiContext)>(&mut self, f: F) -> StyleBuilder<'_> {
        self.build_container(AxisKind::Row, "row", None, false, f)
    }

    /// Wrapping horizontal flex container that flows children onto new lines when exceeding width.
    pub fn row_wrap<F: FnOnce(&mut UiContext)>(&mut self, f: F) -> StyleBuilder<'_> {
        let b = self.build_container(AxisKind::Row, "row_wrap", None, false, f);
        b.ui.nodes[b.node_idx].style.flex_wrap = true;
        b
    }

    /// Vertical flex column container.
    pub fn col<F: FnOnce(&mut UiContext)>(&mut self, f: F) -> StyleBuilder<'_> {
        self.build_container(AxisKind::Col, "col", None, false, f)
    }

    /// Layered Z-axis stack container.
    ///
    /// Children align to top-left (`Justify::Start`, `Align::Start`) unless `.center()`,
    /// `.pos(...)`, or `.offset(...)` is applied; container children without explicit size or
    /// position stretch to fill the stack.
    pub fn zstack<F: FnOnce(&mut UiContext)>(&mut self, f: F) -> StyleBuilder<'_> {
        self.build_container(AxisKind::ZStack, "zstack", None, false, f)
    }

    /// Deferred global top-layer overlay drawn outside parent scroll clips and hit-tested first.
    pub fn overlay<F: FnOnce(&mut UiContext)>(&mut self, f: F) -> StyleBuilder<'_> {
        self.build_container(AxisKind::Col, "overlay", None, true, f)
    }

    fn resolve_scroll_id(&self, id_label: &str) -> WidgetId {
        let scoped = self.ids.id(id_label);
        if self.scroll_states.contains_key(&scoped)
            || self.prev_rects.contains_key(&scoped)
            || self.prev_scrollbar_rects.contains_key(&scoped)
        {
            scoped
        } else {
            self.scroll_label_ids
                .get(id_label)
                .copied()
                .unwrap_or(scoped)
        }
    }

    fn bind_scroll_label(&mut self, id_label: &str, scoped_id: WidgetId) {
        if let Some(prev_id) = self
            .scroll_label_ids
            .insert(String::from(id_label), scoped_id)
        {
            if prev_id != scoped_id {
                if !self.scroll_states.contains_key(&scoped_id) {
                    if let Some(st) = self.scroll_states.remove(&prev_id) {
                        self.scroll_states.insert(scoped_id, st);
                    }
                } else if let Some(prev_st) = self.scroll_states.get(&prev_id).copied() {
                    if let Some(cur_st) = self.scroll_states.get_mut(&scoped_id) {
                        if prev_st.target_x != 0.0 && cur_st.target_x == 0.0 {
                            cur_st.target_x = prev_st.target_x;
                            cur_st.spring_x = prev_st.spring_x;
                        }
                        if prev_st.target_y != 0.0 && cur_st.target_y == 0.0 {
                            cur_st.target_y = prev_st.target_y;
                            cur_st.spring = prev_st.spring;
                        }
                    }
                    self.scroll_states.remove(&prev_id);
                }
                if self.pending_scroll_to_bottom.remove(&prev_id) {
                    self.pending_scroll_to_bottom.insert(scoped_id);
                }
            }
        }
        let unenscoped = WidgetId(self.ids.root_id(id_label).0);
        if unenscoped != scoped_id {
            if !self.scroll_states.contains_key(&scoped_id) {
                if let Some(st) = self.scroll_states.remove(&unenscoped) {
                    self.scroll_states.insert(scoped_id, st);
                }
            } else if let Some(un_st) = self.scroll_states.remove(&unenscoped) {
                if let Some(cur_st) = self.scroll_states.get_mut(&scoped_id) {
                    if un_st.target_x != 0.0 {
                        cur_st.target_x = un_st.target_x;
                        cur_st.spring_x = un_st.spring_x;
                    }
                    if un_st.target_y != 0.0 {
                        cur_st.target_y = un_st.target_y;
                        cur_st.spring = un_st.spring;
                    }
                }
            }
            if self.pending_scroll_to_bottom.remove(&unenscoped) {
                self.pending_scroll_to_bottom.insert(scoped_id);
            }
        }
    }

    /// Spring-damped vertically scrollable clipped container with interactive draggable scrollbar.
    pub fn scroll<F: FnOnce(&mut UiContext)>(&mut self, id_label: &str, f: F) -> StyleBuilder<'_> {
        let id = self.ids.id(id_label);
        self.bind_scroll_label(id_label, id);
        let sb_id = scrollbar_widget_id(id);
        let prev_rect = self.prev_rects.get(&id).copied();
        let prev_sb = self.prev_scrollbar_rects.get(&id).copied();
        let scroll_dy = self.frame_scroll_delta[1];
        let owns_scroll = self.active_scroll_y_id == Some(id)
            || (self.active_scroll_y_id.is_none()
                && self
                    .pointer_pos
                    .zip(prev_rect)
                    .is_some_and(|([px, py], r)| r.contains(px, py))
                && !self.pointer_pos.is_some_and(|[px, py]| {
                    self.hits
                        .iter()
                        .any(|h| h.is_overlay && h.enabled && h.bounds.contains(px, py))
                }));

        let just_pressed_sb = self.just_pressed_id == Some(sb_id);
        let pressing_sb = self.pressed_id == Some(sb_id);
        let pointer_pos = self.pointer_pos;
        let state = self.scroll_states.entry(id).or_default();

        if just_pressed_sb {
            if let (Some([_, py]), Some((_, thumb))) = (pointer_pos, prev_sb) {
                if py >= thumb.y && py <= thumb.y + thumb.h {
                    state.scrollbar_drag_offset = Some(py - thumb.y);
                } else {
                    state.scrollbar_drag_offset = Some(thumb.h * 0.5);
                }
            }
        }
        if pressing_sb {
            if let (Some([_, py]), Some((track, thumb))) = (pointer_pos, prev_sb) {
                let grab = state.scrollbar_drag_offset.unwrap_or(thumb.h * 0.5);
                let avail = (track.h - thumb.h).max(1.0);
                let t = ((py - grab - track.y) / avail).clamp(0.0, 1.0);
                state.target_y = t * state.max_y;
                state.spring.target = state.target_y;
                state.spring.value = state.target_y;
                state.spring.velocity = 0.0;
            }
        } else {
            state.scrollbar_drag_offset = None;
            if owns_scroll && scroll_dy != 0.0 {
                state.target_y = (state.target_y - scroll_dy * 32.0).clamp(0.0, state.max_y);
                state.spring.target = state.target_y;
            }
        }
        let offset_y = state.spring.value;

        let builder = self.build_container(AxisKind::Col, id_label, Some(id), false, f);
        let node = &mut builder.ui.nodes[builder.node_idx];
        node.role = Role::ScrollArea;
        node.is_scroll = true;
        node.scroll_axis_y = true;
        node.scroll_offset_y = offset_y;
        builder
    }

    /// Horizontally scrollable `Row` container with smooth spring scrolling, clipping, and draggable scrollbar.
    pub fn hscroll(&mut self, id_label: &str, f: impl FnOnce(&mut UiContext)) -> StyleBuilder<'_> {
        let id = self.ids.id(id_label);
        self.bind_scroll_label(id_label, id);
        let sb_id = scrollbar_widget_id(id);
        let prev_rect = self.prev_rects.get(&id).copied();
        let prev_sb = self.prev_scrollbar_rects.get(&id).copied();
        let scroll_dx = self.frame_scroll_delta[0];
        let scroll_dy = self.frame_scroll_delta[1];
        let owns_scroll = self.active_scroll_x_id == Some(id)
            || (self.active_scroll_x_id.is_none()
                && self.active_scroll_y_id.is_none()
                && self
                    .pointer_pos
                    .zip(prev_rect)
                    .is_some_and(|([px, py], r)| r.contains(px, py))
                && !self.pointer_pos.is_some_and(|[px, py]| {
                    self.hits
                        .iter()
                        .any(|h| h.is_overlay && h.enabled && h.bounds.contains(px, py))
                }));

        let delta = if scroll_dx != 0.0 {
            scroll_dx
        } else {
            scroll_dy
        };
        let just_pressed_sb = self.just_pressed_id == Some(sb_id);
        let pressing_sb = self.pressed_id == Some(sb_id);
        let pointer_pos = self.pointer_pos;
        let state = self.scroll_states.entry(id).or_default();

        if just_pressed_sb {
            if let (Some([px, _]), Some((_, thumb))) = (pointer_pos, prev_sb) {
                if px >= thumb.x && px <= thumb.x + thumb.w {
                    state.scrollbar_drag_offset = Some(px - thumb.x);
                } else {
                    state.scrollbar_drag_offset = Some(thumb.w * 0.5);
                }
            }
        }
        if pressing_sb {
            if let (Some([px, _]), Some((track, thumb))) = (pointer_pos, prev_sb) {
                let grab = state.scrollbar_drag_offset.unwrap_or(thumb.w * 0.5);
                let avail = (track.w - thumb.w).max(1.0);
                let t = ((px - grab - track.x) / avail).clamp(0.0, 1.0);
                state.target_x = t * state.max_x;
                state.spring_x.target = state.target_x;
                state.spring_x.value = state.target_x;
                state.spring_x.velocity = 0.0;
            }
        } else {
            state.scrollbar_drag_offset = None;
            if owns_scroll && delta != 0.0 {
                state.target_x = (state.target_x - delta * 32.0).clamp(0.0, state.max_x);
                state.spring_x.target = state.target_x;
            }
        }
        let offset_x = state.spring_x.value;

        let builder = self.build_container(AxisKind::Row, id_label, Some(id), false, f);
        let node = &mut builder.ui.nodes[builder.node_idx];
        node.role = Role::ScrollArea;
        node.is_scroll = true;
        node.scroll_axis_x = true;
        node.scroll_offset_y = offset_x;
        builder
    }

    /// Two-dimensional (vertical + horizontal) scrollable clipped container with draggable scrollbars on both axes.
    pub fn scroll_xy(
        &mut self,
        id_label: &str,
        f: impl FnOnce(&mut UiContext),
    ) -> StyleBuilder<'_> {
        let id = self.ids.id(id_label);
        self.bind_scroll_label(id_label, id);
        let vsb_id = scrollbar_widget_id(id);
        let hsb_id = hscrollbar_widget_id(id);
        let prev_rect = self.prev_rects.get(&id).copied();
        let prev_vsb = self.prev_scrollbar_rects.get(&id).copied();
        let prev_hsb = self.prev_hscrollbar_rects.get(&id).copied();
        let [scroll_dx, scroll_dy] = self.frame_scroll_delta;
        let in_rect = self
            .pointer_pos
            .zip(prev_rect)
            .is_some_and(|([px, py], r)| r.contains(px, py))
            && !self.pointer_pos.is_some_and(|[px, py]| {
                self.hits
                    .iter()
                    .any(|h| h.is_overlay && h.enabled && h.bounds.contains(px, py))
            });
        let owns_y =
            self.active_scroll_y_id == Some(id) || (self.active_scroll_y_id.is_none() && in_rect);
        let owns_x =
            self.active_scroll_x_id == Some(id) || (self.active_scroll_x_id.is_none() && in_rect);

        let just_pressed_v = self.just_pressed_id == Some(vsb_id);
        let pressing_v = self.pressed_id == Some(vsb_id);
        let just_pressed_h = self.just_pressed_id == Some(hsb_id);
        let pressing_h = self.pressed_id == Some(hsb_id);
        let pointer_pos = self.pointer_pos;
        let state = self.scroll_states.entry(id).or_default();

        if just_pressed_v {
            if let (Some([_, py]), Some((_, thumb))) = (pointer_pos, prev_vsb) {
                state.scrollbar_drag_offset = Some(if py >= thumb.y && py <= thumb.y + thumb.h {
                    py - thumb.y
                } else {
                    thumb.h * 0.5
                });
            }
        } else if just_pressed_h {
            if let (Some([px, _]), Some((_, thumb))) = (pointer_pos, prev_hsb) {
                state.scrollbar_drag_offset = Some(if px >= thumb.x && px <= thumb.x + thumb.w {
                    px - thumb.x
                } else {
                    thumb.w * 0.5
                });
            }
        }

        if pressing_v {
            if let (Some([_, py]), Some((track, thumb))) = (pointer_pos, prev_vsb) {
                let grab = state.scrollbar_drag_offset.unwrap_or(thumb.h * 0.5);
                let avail = (track.h - thumb.h).max(1.0);
                let t = ((py - grab - track.y) / avail).clamp(0.0, 1.0);
                state.target_y = t * state.max_y;
                state.spring.target = state.target_y;
                state.spring.value = state.target_y;
                state.spring.velocity = 0.0;
            }
        } else if pressing_h {
            if let (Some([px, _]), Some((track, thumb))) = (pointer_pos, prev_hsb) {
                let grab = state.scrollbar_drag_offset.unwrap_or(thumb.w * 0.5);
                let avail = (track.w - thumb.w).max(1.0);
                let t = ((px - grab - track.x) / avail).clamp(0.0, 1.0);
                state.target_x = t * state.max_x;
                state.spring_x.target = state.target_x;
                state.spring_x.value = state.target_x;
                state.spring_x.velocity = 0.0;
            }
        } else {
            state.scrollbar_drag_offset = None;
            if owns_y && scroll_dy != 0.0 {
                state.target_y = (state.target_y - scroll_dy * 32.0).clamp(0.0, state.max_y);
                state.spring.target = state.target_y;
            }
            if owns_x && scroll_dx != 0.0 {
                state.target_x = (state.target_x - scroll_dx * 32.0).clamp(0.0, state.max_x);
                state.spring_x.target = state.target_x;
            }
        }
        let offset_y = state.spring.value;

        let builder = self.build_container(AxisKind::Col, id_label, Some(id), false, f);
        let node = &mut builder.ui.nodes[builder.node_idx];
        node.role = Role::ScrollArea;
        node.is_scroll = true;
        node.scroll_axis_y = true;
        node.scroll_axis_x = true;
        node.scroll_offset_y = offset_y;
        builder
    }

    /// Returns the previous frame's scrollbar track `Rect` for `id_label`, if visible.
    pub fn scrollbar_rect(&self, id_label: &str) -> Option<Rect> {
        let id = self.resolve_scroll_id(id_label);
        self.prev_scrollbar_rects.get(&id).map(|(track, _)| *track)
    }

    /// Returns the current vertical scroll target offset (in logical pixels) for `id_label`.
    pub fn scroll_offset(&self, id_label: &str) -> f32 {
        let id = self.resolve_scroll_id(id_label);
        self.scroll_states.get(&id).map_or(0.0, |s| s.target_y)
    }

    /// Returns the maximum vertical scroll offset (in logical pixels) for `id_label`.
    pub fn scroll_max_y(&self, id_label: &str) -> f32 {
        let id = self.resolve_scroll_id(id_label);
        self.scroll_states.get(&id).map_or(0.0, |s| s.max_y)
    }

    /// Programmatically scrolls `id_label` to vertical offset `y` (clamped to `[0, max_y]`).
    pub fn scroll_to(&mut self, id_label: &str, y: f32) {
        let id = self.resolve_scroll_id(id_label);
        let sc = self.scroll_states.entry(id).or_default();
        sc.target_y = y.clamp(0.0, sc.max_y.max(y).max(0.0));
        sc.spring.target = sc.target_y;
        sc.spring.value = sc.target_y;
        sc.spring.velocity = 0.0;
        self.dirty = true;
    }

    /// Programmatically scrolls `id_label` to the bottom on this frame (even on first layout).
    pub fn scroll_to_bottom(&mut self, id_label: &str) {
        let id = self.resolve_scroll_id(id_label);
        self.pending_scroll_to_bottom.insert(id);
        let sc = self.scroll_states.entry(id).or_default();
        sc.target_y = sc.max_y;
        sc.spring.target = sc.max_y;
        sc.spring.value = sc.max_y;
        sc.spring.velocity = 0.0;
        self.dirty = true;
    }

    /// Returns the current horizontal scroll target offset (in logical pixels) for `id_label`.
    pub fn scroll_offset_x(&self, id_label: &str) -> f32 {
        let id = self.resolve_scroll_id(id_label);
        self.scroll_states.get(&id).map_or(0.0, |s| s.target_x)
    }

    /// Returns the maximum horizontal scroll offset (in logical pixels) for `id_label`.
    pub fn scroll_max_x(&self, id_label: &str) -> f32 {
        let id = self.resolve_scroll_id(id_label);
        self.scroll_states.get(&id).map_or(0.0, |s| s.max_x)
    }

    /// Returns the pointer cursor icon requested by the currently pressed or hovered node.
    pub fn active_cursor(&self) -> CursorIcon {
        let target = self.pressed_id.or(self.hovered_id);
        let Some(tid) = target else {
            return CursorIcon::Default;
        };
        self.hits
            .iter()
            .rev()
            .find(|h| h.id == tid)
            .and_then(|h| h.cursor)
            .unwrap_or(CursorIcon::Default)
    }

    /// Returns `true` when the viewport logical width is below `640.0` points.
    pub fn is_mobile(&self) -> bool {
        self.viewport_w < 640.0
    }

    /// Selects a responsive value by viewport width (`< 640 => sm`, `< 1024 => md`, else `lg`).
    pub fn bp<T>(&self, sm: T, md: T, lg: T) -> T {
        if self.viewport_w < 640.0 {
            sm
        } else if self.viewport_w < 1024.0 {
            md
        } else {
            lg
        }
    }

    /// Responsive fixed-column CSS-style grid container (`cols >= 1`).
    pub fn grid<F: FnOnce(&mut UiContext)>(&mut self, cols: usize, f: F) -> StyleBuilder<'_> {
        let b = self.build_container(AxisKind::Grid, "grid", None, false, f);
        b.ui.extra_mut(b.node_idx).grid_cols = Some(cols.max(1));
        b
    }

    /// Auto-fit responsive grid container computing column count from `min_col_w`.
    pub fn grid_auto<F: FnOnce(&mut UiContext)>(
        &mut self,
        min_col_w: f32,
        f: F,
    ) -> StyleBuilder<'_> {
        let b = self.build_container(AxisKind::Grid, "grid_auto", None, false, f);
        b.ui.extra_mut(b.node_idx).grid_min_col_w = Some(min_col_w.max(24.0));
        b
    }

    /// Programmatically scrolls `id_label` smoothly using the spring animation to `y`.
    pub fn scroll_to_smooth(&mut self, id_label: &str, y: f32) {
        let id = self.resolve_scroll_id(id_label);
        let sc = self.scroll_states.entry(id).or_default();
        sc.target_y = y.clamp(0.0, sc.max_y.max(y).max(0.0));
        sc.spring.target = sc.target_y;
        self.dirty = true;
    }

    /// Returns `true` if `id_label` was visible inside the viewport and any enclosing scroll/clip rect on the last frame.
    pub fn in_view(&self, id_label: &str) -> bool {
        let id = self.resolve_scroll_id(id_label);
        self.prev_in_view.contains(&id)
    }

    /// Returns `true` if `id` was visible inside the viewport and any enclosing scroll/clip rect on the last frame.
    pub fn in_view_id(&self, id: WidgetId) -> bool {
        self.prev_in_view.contains(&id)
    }

    /// Returns normalized vertical scroll progress (`0.0..=1.0`) for `id_label`.
    pub fn scroll_progress(&self, id_label: &str) -> f32 {
        let id = self.resolve_scroll_id(id_label);
        self.scroll_states.get(&id).map_or(0.0, |s| {
            if s.max_y > 0.5 {
                (s.spring.value / s.max_y).clamp(0.0, 1.0)
            } else {
                0.0
            }
        })
    }

    /// Returns normalized horizontal scroll progress (`0.0..=1.0`) for `id_label`.
    pub fn scroll_progress_x(&self, id_label: &str) -> f32 {
        let id = self.resolve_scroll_id(id_label);
        self.scroll_states.get(&id).map_or(0.0, |s| {
            if s.max_x > 0.5 {
                (s.spring_x.value / s.max_x).clamp(0.0, 1.0)
            } else {
                0.0
            }
        })
    }

    /// Programmatically scrolls `id_label` horizontally to offset `x` (clamped to `[0, max_x]`).
    pub fn scroll_to_x(&mut self, id_label: &str, x: f32) {
        let id = self.resolve_scroll_id(id_label);
        let sc = self.scroll_states.entry(id).or_default();
        sc.target_x = x.clamp(0.0, sc.max_x.max(x).max(0.0));
        sc.spring_x.target = sc.target_x;
        sc.spring_x.value = sc.target_x;
        sc.spring_x.velocity = 0.0;
        self.dirty = true;
    }

    /// Programmatically scrolls `id_label` smoothly horizontally using the spring animation to `x`.
    pub fn scroll_to_x_smooth(&mut self, id_label: &str, x: f32) {
        let id = self.resolve_scroll_id(id_label);
        let sc = self.scroll_states.entry(id).or_default();
        sc.target_x = x.clamp(0.0, sc.max_x.max(x).max(0.0));
        sc.spring_x.target = sc.target_x;
        self.dirty = true;
    }

    #[allow(clippy::too_many_arguments)]
    fn csd_control_btn(
        &mut self,
        id_label: &str,
        semantic_label: &str,
        size: (f32, f32),
        radius: f32,
        bg: Color,
        hover_bg: Color,
        build_segs: impl FnOnce(&mut Vec<StrokeSegment>, bool, f32, f32),
    ) -> bool {
        let id = self.ids.id(id_label);
        let _ = self.ids.register_interactive(id);
        let hovered = self.hovered_id == Some(id);
        let clicked = self.clicked_id == Some(id) || self.activated_id == Some(id);
        let bw = size.0.max(20.0);
        let bh = size.1.max(18.0);
        let mut segments = Vec::with_capacity(4);
        build_segs(&mut segments, hovered, bw, bh);
        let mut node = LayoutNode::new_leaf(id, Role::Button, String::from(semantic_label));
        node.style = Style {
            width: Some(bw),
            height: Some(bh),
            bg: Some(if hovered { hover_bg } else { bg }),
            radius,
            ..Style::default()
        };
        node.payload = NodePayload::Segments {
            segments,
            normalized: false,
        };
        node.focusable = true;
        node.hit_testable = true;
        node.intrinsic_w = bw;
        node.intrinsic_h = bh;
        node.content_w = bw;
        node.content_h = bh;
        self.alloc_node(node, true);
        clicked
    }

    /// Sets the window icon texture rendered in `csd_titlebar`.
    pub fn set_window_icon(&mut self, tex: Option<TextureId>) {
        if self.window_icon_tex != tex {
            self.window_icon_tex = tex;
            self.dirty = true;
        }
    }

    /// Renders a custom SDF client-side titlebar (`CSD`) with drag bar and Minimize/Maximize/Close buttons.
    pub fn csd_titlebar(&mut self, title: &str) -> CsdAction {
        self.csd_titlebar_with(title, 28.0, |_| {})
    }

    /// Renders a customizable client-side titlebar (`CSD`) with configurable drag bar height and custom center slot.
    pub fn csd_titlebar_with(
        &mut self,
        title: &str,
        bar_h: f32,
        custom_center: impl FnOnce(&mut UiContext),
    ) -> CsdAction {
        self.csd_titlebar_styled(title, bar_h, CsdStyle::default(), custom_center)
    }

    /// Renders a styled client-side titlebar (`CSD`) with configurable [`CsdStyle`], drag bar height, and custom center slot.
    pub fn csd_titlebar_styled(
        &mut self,
        title: &str,
        bar_h: f32,
        style: CsdStyle,
        custom_center: impl FnOnce(&mut UiContext),
    ) -> CsdAction {
        let bar_h = bar_h.max(20.0);
        self.has_csd_titlebar = true;
        self.csd_titlebar_height = bar_h + style.padding.1 * 2.0;
        let mut action = CsdAction::None;
        let drag_id = self.ids.id("__csd_drag__");
        let _ = self.ids.register_interactive(drag_id);
        let drag_pressed = self.just_pressed_id == Some(drag_id);
        let drag_double_clicked = self.double_clicked_id == Some(drag_id);
        let surface_col = style.bg.unwrap_or(self.theme.surface);
        let surface_alt = self.theme.surface_alt;
        let text_col = self.theme.text;
        let border_col = self.theme.border;
        let icon_tex = self.window_icon_tex;

        let ctrl_bg = style.control_bg.unwrap_or(if style.ghost_controls {
            Color::TRANSPARENT
        } else {
            surface_alt
        });
        let ctrl_hover_bg = style.control_hover_bg.unwrap_or(if style.ghost_controls {
            Color::rgba(text_col.r, text_col.g, text_col.b, 20)
        } else {
            border_col
        });
        let ctrl_fg = style.control_fg.unwrap_or(text_col);

        let close_bg = style.close_bg.unwrap_or(if style.ghost_controls {
            Color::TRANSPARENT
        } else {
            Color::from_hex(0x9E2A2B)
        });
        let close_hover_bg = style.close_hover_bg.unwrap_or(if style.ghost_controls {
            Color::from_hex(0xC42B1C)
        } else {
            Color::from_hex(0xC63B3C)
        });

        let row_b = self
            .row(|ui| {
                if let Some(tex) = icon_tex {
                    ui.img(tex).w(18.0).h(18.0).fit(ImageFit::Contain);
                }
                if !title.is_empty() {
                    ui.txt(title).sz(13.0).fg(text_col);
                }
                custom_center(ui);

                let mut drag_node =
                    LayoutNode::new_leaf(drag_id, Role::Container, String::from("TitlebarDrag"));
                drag_node.style.grow = 1.0;
                drag_node.style.height = Some(bar_h);
                drag_node.hit_testable = true;
                drag_node.intrinsic_w = 24.0;
                drag_node.intrinsic_h = bar_h;
                drag_node.content_w = 24.0;
                drag_node.content_h = bar_h;
                ui.alloc_node(drag_node, true);
                if drag_double_clicked {
                    action = CsdAction::ToggleMaximize;
                } else if drag_pressed {
                    action = CsdAction::StartDrag;
                }

                if ui.csd_control_btn(
                    "__csd_min__",
                    "Minimize",
                    style.control_size,
                    style.control_radius,
                    ctrl_bg,
                    ctrl_hover_bg,
                    |segs, _, bw, bh| {
                        let cx = bw * 0.5;
                        let cy = bh * 0.5;
                        segs.push(StrokeSegment {
                            p0: [cx - 5.0, cy],
                            p1: [cx + 5.0, cy],
                            width: 1.4,
                            color: ctrl_fg,
                        });
                    },
                ) {
                    action = CsdAction::Minimize;
                }

                if ui.csd_control_btn(
                    "__csd_max__",
                    "Maximize",
                    style.control_size,
                    style.control_radius,
                    ctrl_bg,
                    ctrl_hover_bg,
                    |segs, _, bw, bh| {
                        let cx = bw * 0.5;
                        let cy = bh * 0.5;
                        let pts = [
                            [cx - 4.5, cy - 4.5],
                            [cx + 4.5, cy - 4.5],
                            [cx + 4.5, cy + 4.5],
                            [cx - 4.5, cy + 4.5],
                        ];
                        for i in 0..4 {
                            segs.push(StrokeSegment {
                                p0: pts[i],
                                p1: pts[(i + 1) % 4],
                                width: 1.35,
                                color: ctrl_fg,
                            });
                        }
                    },
                ) {
                    action = CsdAction::ToggleMaximize;
                }

                if ui.csd_control_btn(
                    "__csd_close__",
                    "Close",
                    style.control_size,
                    style.control_radius,
                    close_bg,
                    close_hover_bg,
                    |segs, hovered, bw, bh| {
                        let cx = bw * 0.5;
                        let cy = bh * 0.5;
                        let fg = style
                            .close_fg
                            .unwrap_or(if style.ghost_controls && !hovered {
                                text_col
                            } else {
                                Color::WHITE
                            });
                        segs.push(StrokeSegment {
                            p0: [cx - 4.5, cy - 4.5],
                            p1: [cx + 4.5, cy + 4.5],
                            width: 1.5,
                            color: fg,
                        });
                        segs.push(StrokeSegment {
                            p0: [cx + 4.5, cy - 4.5],
                            p1: [cx - 4.5, cy + 4.5],
                            width: 1.5,
                            color: fg,
                        });
                    },
                ) {
                    action = CsdAction::Close;
                }
            })
            .px(style.padding.0)
            .py(style.padding.1)
            .gap(style.gap)
            .bg(surface_col);

        if let Some((bw, bcol)) = style.border {
            if bw > 0.0 {
                row_b.bd(bw, bcol);
            }
        } else {
            row_b.bd(1.0, border_col);
        }

        action
    }

    /// Renders a static text label.
    ///
    /// # Applicable Modifiers
    /// - Typography: `.sz(pt)`, `.fg(color)`, `.bold()`, `.semibold()`, `.medium()`, `.weight(u16)`, `.mono()`, `.font(family)`, `.tracking(em)`, `.line_height(mult)`, `.align(TextAlign)`
    /// - Wrapping & selection: `.wrap()`, `.ellipsis()`, `.selectable()`, `.selection_bg(color)`
    /// - Box model: `.w()`, `.h()`, `.max_w()`, `.p()`, `.m()`, `.bg()`, `.r()`, `.opacity()`
    pub fn txt(&mut self, text: &str) -> StyleBuilder<'_> {
        let ordinal = self
            .container_stack
            .last()
            .map_or(0, |&p| self.nodes[p].child_count as usize);
        self.ids.push_u64(ordinal as u64);
        let id = self.ids.id(text);
        self.ids.pop_id();

        let mut node = LayoutNode::new_leaf(id, Role::Label, String::from(text));
        node.style.fg = Some(self.theme.text);
        node.style.font_size = Some(self.theme.font_size);
        node.payload = NodePayload::Text(String::from(text));
        let idx = self.alloc_node(node, true);

        StyleBuilder {
            ui: self,
            node_idx: idx,
            changed: false,
        }
    }

    /// Renders inline rich text supporting bold, italic, code pills, `@mention` pills, and clickable links.
    ///
    /// Wrapping is off by default; chain `.wrap()` (and `.max_w(...)` inside unbounded parents)
    /// to wrap within a grid column or container width.
    pub fn rich<'a>(&mut self, spans: &[Span<'a>]) -> RichResponse<'_> {
        let owned: Vec<OwnedSpan> = spans.iter().map(OwnedSpan::from).collect();
        self.rich_owned(owned)
    }

    pub(crate) fn rich_owned(&mut self, owned: Vec<OwnedSpan>) -> RichResponse<'_> {
        let ordinal = self
            .container_stack
            .last()
            .map_or(0, |&p| self.nodes[p].child_count as usize);
        self.ids.push_u64(ordinal as u64);
        let id = self.ids.id("rich");

        let mut links = Vec::new();
        let mut clicked_link: Option<String> = None;
        let mut plain_summary = String::new();

        for os in &owned {
            plain_summary.push_str(&os.text);
            if os.kind == SpanKind::Link {
                if let Some(ref link_id) = os.link_id {
                    let link_wid = self.ids.id(link_id);
                    let _ = self.ids.register_interactive(link_wid);
                    if self.clicked_id == Some(link_wid) || self.activated_id == Some(link_wid) {
                        clicked_link = Some(link_id.clone());
                        self.click_consumed = true;
                    }
                    links.push((link_wid, link_id.clone()));
                }
            }
        }
        self.ids.pop_id();

        let mut node = LayoutNode::new_leaf(id, Role::Label, plain_summary);
        node.style.fg = Some(self.theme.text);
        node.style.font_size = Some(self.theme.font_size);
        node.payload = NodePayload::Rich {
            spans: owned,
            links,
        };
        let idx = self.alloc_node(node, true);

        RichResponse {
            ui: self,
            node_idx: idx,
            clicked_link,
        }
    }

    /// Renders an interactive button with theme defaults and deterministic scoped ID.
    pub fn btn(&mut self, label: &str) -> ButtonResponse<'_> {
        let id = self.ids.id(label);
        let _ = self.ids.register_interactive(id);

        let disabled_prev = !self.is_scope_enabled() || self.prev_disabled_ids.contains(&id);
        let hovered = !disabled_prev && self.hovered_id == Some(id);
        let focused = !disabled_prev && self.focused_id == Some(id);
        let clicked =
            !disabled_prev && (self.clicked_id == Some(id) || self.activated_id == Some(id));
        if clicked {
            self.click_consumed = true;
        }

        let primary = self.theme.primary;
        let hover_primary =
            shift_color_luminance(primary, if self.theme.is_dark { 18 } else { -18 });
        let active_primary =
            shift_color_luminance(primary, if self.theme.is_dark { -18 } else { -32 });
        let style = Style {
            pad_l: 12.0,
            pad_r: 12.0,
            pad_t: 8.0,
            pad_b: 8.0,
            bg: Some(primary),
            fg: Some(self.theme.on_primary),
            radius: self.theme.radius,
            font_size: Some(self.theme.font_size),
            ..Style::default()
        };

        let mut node = LayoutNode::new_leaf(id, Role::Button, String::from(label));
        node.style = style;
        node.payload = NodePayload::Text(String::from(label));
        node.focusable = true;
        node.hit_testable = true;
        let idx = self.alloc_node(node, true);
        {
            let ex = self.extra_mut(idx);
            ex.hover_bg = Some(hover_primary);
            ex.active_bg = Some(active_primary);
        }

        ButtonResponse {
            ui: self,
            node_idx: idx,
            clicked,
            hovered,
            focused,
        }
    }

    /// Interactive custom-content button container (`Role::Button`) composing arbitrary child widgets.
    pub fn btn_with<F: FnOnce(&mut UiContext)>(
        &mut self,
        id_label: &str,
        f: F,
    ) -> ButtonResponse<'_> {
        let id = self.ids.id(id_label);
        let _ = self.ids.register_interactive(id);

        let disabled_prev = !self.is_scope_enabled() || self.prev_disabled_ids.contains(&id);
        let hovered = !disabled_prev && self.hovered_id == Some(id);
        let focused = !disabled_prev && self.focused_id == Some(id);
        let clicked =
            !disabled_prev && (self.clicked_id == Some(id) || self.activated_id == Some(id));
        if clicked {
            self.click_consumed = true;
        }

        let bg = self.theme.surface;
        let hover_bg = self.theme.surface_alt;
        let fg = self.theme.text;
        let radius = self.theme.radius;
        let font_size = self.theme.font_size;

        let builder = self.container_with_id(AxisKind::Row, id_label, id, f);
        let idx = builder.node_idx;
        let node = &mut builder.ui.nodes[idx];
        node.role = Role::Button;
        node.focusable = true;
        node.hit_testable = true;
        node.style.pad_l = 10.0;
        node.style.pad_r = 10.0;
        node.style.pad_t = 6.0;
        node.style.pad_b = 6.0;
        node.style.gap = 8.0;
        node.style.bg = Some(bg);
        node.style.fg = Some(fg);
        node.style.radius = radius;
        node.style.font_size = Some(font_size);
        builder.ui.extra_mut(idx).hover_bg = Some(hover_bg);

        ButtonResponse {
            ui: builder.ui,
            node_idx: idx,
            clicked,
            hovered,
            focused,
        }
    }

    /// Horizontal 1px separator line themed with `theme.border` (stretches across parent column width).
    pub fn divider(&mut self) -> StyleBuilder<'_> {
        let ordinal = self
            .container_stack
            .last()
            .map_or(0, |&p| self.nodes[p].child_count as usize);
        self.ids.push_u64(ordinal as u64);
        let id = self.ids.id("__divider__");
        self.ids.pop_id();

        let mut node = LayoutNode::new_leaf(id, Role::Divider, String::from("Divider"));
        node.style.height = Some(1.0);
        node.style.bg = Some(self.theme.border);
        let idx = self.alloc_node(node, true);
        StyleBuilder {
            ui: self,
            node_idx: idx,
            changed: false,
        }
    }

    /// Vertical 1px separator line themed with `theme.border` (stretches across parent row height).
    pub fn vdivider(&mut self) -> StyleBuilder<'_> {
        let ordinal = self
            .container_stack
            .last()
            .map_or(0, |&p| self.nodes[p].child_count as usize);
        self.ids.push_u64(ordinal as u64);
        let id = self.ids.id("__vdivider__");
        self.ids.pop_id();

        let mut node = LayoutNode::new_leaf(id, Role::Divider, String::from("VDivider"));
        node.style.width = Some(1.0);
        node.style.bg = Some(self.theme.border);
        let idx = self.alloc_node(node, true);
        StyleBuilder {
            ui: self,
            node_idx: idx,
            changed: false,
        }
    }

    /// Inline GPU texture widget participating in flex layout (`Row`, `Col`, `ZStack`).
    ///
    /// Supports `.w()`, `.h()`, `.r()`, `.circle()`, `.squircle()`, `.bd()`, `.bg()`, `.fit()`,
    /// `.filter()`, `.tint()`, and `.tex_size()`.
    pub fn img(&mut self, tex: TextureId) -> StyleBuilder<'_> {
        let ordinal = self
            .container_stack
            .last()
            .map_or(0, |&p| self.nodes[p].child_count as usize);
        self.ids.push_u64(ordinal as u64);
        self.ids.push_u64(tex.0);
        let id = self.ids.id("__img__");
        self.ids.pop_id();
        self.ids.pop_id();

        let mut node = LayoutNode::new_leaf(id, Role::Image, String::from("Image"));
        node.payload = NodePayload::Image(tex);
        let tex_sz = self.texture_sizes.get(&tex).copied();
        let idx = self.alloc_node(node, true);
        if let Some(sz) = tex_sz {
            self.extra_mut(idx).image_size = Some(sz);
        }
        StyleBuilder {
            ui: self,
            node_idx: idx,
            changed: false,
        }
    }

    /// Alias for [`Self::img`].
    pub fn image(&mut self, tex: TextureId) -> StyleBuilder<'_> {
        self.img(tex)
    }
}

pub(crate) fn shift_color_luminance(c: Color, delta: i16) -> Color {
    Color::rgba(
        (i16::from(c.r) + delta).clamp(0, 255) as u8,
        (i16::from(c.g) + delta).clamp(0, 255) as u8,
        (i16::from(c.b) + delta).clamp(0, 255) as u8,
        c.a,
    )
}

fn subtree_contains_id(nodes: &[LayoutNode], root: usize, target: WidgetId) -> bool {
    if nodes[root].id == target {
        return true;
    }
    let mut cid = nodes[root].first_child;
    while cid != NONE_NODE {
        if subtree_contains_id(nodes, cid as usize, target) {
            return true;
        }
        cid = nodes[cid as usize].next_sibling;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::UiContext;
    use crate::sys::id::WidgetId;
    use crate::ui::draw::{DrawCmd, Role};
    use crate::ui::types::{Color, Key, Modifiers, PointerButton, Rect, Span};

    #[test]
    fn two_pass_flex_layout_and_pixel_snapping() {
        let mut ui = UiContext::new();
        ui.begin_frame(400.0, 200.0, 1.0);
        ui.col(|ui| {
            ui.row(|ui| {
                ui.btn("A").grow(1.0).h(40.0);
                ui.btn("B").grow(2.0).h(40.0);
            })
            .w(300.0)
            .h(50.0)
            .p(10.0)
            .gap(10.0);

            ui.zstack(|ui| {
                ui.txt("Back").w(80.0).h(20.0);
                ui.txt("Front").w(120.0).h(30.0);
            })
            .p(5.0);
        })
        .p(10.0)
        .gap(5.0);
        ui.end_frame();

        let buttons: Vec<_> = ui
            .semantics()
            .iter()
            .filter(|n| n.role == Role::Button)
            .collect();
        assert_eq!(buttons.len(), 2);
        assert!((buttons[0].bounds.x - 20.0).abs() < 0.01);
        assert!((buttons[0].bounds.w - 90.0).abs() < 0.01);
        assert!((buttons[1].bounds.x - 120.0).abs() < 0.01);
        assert!((buttons[1].bounds.w - 180.0).abs() < 0.01);

        let labels: Vec<_> = ui
            .semantics()
            .iter()
            .filter(|n| n.role == Role::Label)
            .collect();
        assert_eq!(labels.len(), 2);
        assert!((labels[0].bounds.x - labels[1].bounds.x).abs() < 0.01);
        assert!((labels[0].bounds.y - labels[1].bounds.y).abs() < 0.01);

        for scale in [1.0_f32, 1.25_f32, 1.5_f32, 2.0_f32] {
            let mut dpi_ui = UiContext::new();
            dpi_ui.begin_frame(200.0, 200.0, scale);
            dpi_ui.btn("Snap").px(10.3).py(5.3).w(20.3).h(15.3);
            dpi_ui.end_frame();
            let b = dpi_ui.semantics()[0].bounds;
            for edge in [b.x, b.y, b.x + b.w, b.y + b.h] {
                let phys = edge * scale;
                assert!((phys - phys.round()).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn overlay_draws_last_and_captures_pointer_first() {
        let mut ui = UiContext::new();
        let mut base_clicked = false;
        let mut overlay_clicked = false;

        let run_frame = |ui: &mut UiContext, base_flag: &mut bool, ov_flag: &mut bool| {
            ui.begin_frame(400.0, 300.0, 1.0);
            if ui
                .btn("Base")
                .w(120.0)
                .h(40.0)
                .bg(Color::from_hex(0x112233))
                .clicked()
            {
                *base_flag = true;
            }
            ui.overlay(|ui| {
                if ui
                    .btn("Menu")
                    .w(120.0)
                    .h(40.0)
                    .bg(Color::from_hex(0x445566))
                    .clicked()
                {
                    *ov_flag = true;
                }
            });
            ui.end_frame();
        };

        run_frame(&mut ui, &mut base_clicked, &mut overlay_clicked);
        assert_eq!(ui.draw_list().base_cmds.len(), 2);
        assert_eq!(ui.draw_list().overlay_cmds.len(), 2);

        let last_cmd = ui.draw_list().all_commands().last().expect("has commands");
        match last_cmd {
            DrawCmd::Text { text, .. } => assert_eq!(text, "Menu"),
            other => panic!("expected overlay text last, got {other:?}"),
        }

        ui.on_pointer_move(20.0, 20.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);

        run_frame(&mut ui, &mut base_clicked, &mut overlay_clicked);
        assert!(!base_clicked);
        assert!(overlay_clicked);
    }

    #[test]
    fn keyboard_focus_cycle_activation_and_escape() {
        let mut ui = UiContext::new();
        let mut clicks = [false; 3];

        let run_frame = |ui: &mut UiContext, clicks: &mut [bool; 3]| {
            ui.begin_frame(400.0, 300.0, 1.0);
            ui.col(|ui| {
                if ui.btn("One").clicked() {
                    clicks[0] = true;
                }
                ui.txt("Not Focusable");
                if ui.btn("Two").clicked() {
                    clicks[1] = true;
                }
                if ui.btn("Three").clicked() {
                    clicks[2] = true;
                }
            });
            ui.end_frame();
        };

        run_frame(&mut ui, &mut clicks);

        let none = Modifiers::default();
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };

        ui.on_key_down(Key::Tab, none);
        ui.on_key_down(Key::Tab, none);
        ui.on_key_down(Key::Enter, none);
        run_frame(&mut ui, &mut clicks);
        assert_eq!(clicks, [false, true, false]);

        clicks = [false; 3];
        ui.on_key_down(Key::Tab, shift);
        ui.on_key_down(Key::Space, none);
        run_frame(&mut ui, &mut clicks);
        assert_eq!(clicks, [true, false, false]);

        ui.on_key_down(Key::Escape, none);
        assert!(ui.dismiss_requested());
        run_frame(&mut ui, &mut clicks);
        assert!(!ui.dismiss_requested());
    }

    #[test]
    fn cursor_move_skips_redraw_unless_hover_changes_or_glow_active() {
        let mut ui = UiContext::new();
        ui.begin_frame(400.0, 300.0, 1.0);
        ui.btn("Btn").w(100.0).h(40.0);
        ui.end_frame();
        assert!(ui.take_dirty());

        assert!(!ui.on_pointer_move(300.0, 200.0));
        assert!(!ui.take_dirty());

        assert!(ui.on_pointer_move(20.0, 20.0));
        assert!(ui.take_dirty());

        assert!(!ui.on_pointer_move(25.0, 25.0));
        assert!(!ui.take_dirty());
    }

    #[test]
    fn rich_text_link_can_be_focused_and_clicked() {
        let mut ui = UiContext::new();
        let mut opened: Option<String> = None;

        let run_frame = |ui: &mut UiContext, opened: &mut Option<String>| {
            ui.begin_frame(400.0, 120.0, 1.0);
            let r = ui.rich(&[
                Span::text("Hi "),
                Span::mention("@team"),
                Span::text(" check "),
                Span::code("v1.0"),
                Span::text(" "),
                Span::link("docs", "open_docs"),
            ]);
            if let Some(id) = r.clicked_link() {
                *opened = Some(String::from(id));
            }
            ui.end_frame();
        };

        run_frame(&mut ui, &mut opened);
        ui.on_key_down(Key::Tab, Modifiers::default());
        ui.on_key_down(Key::Enter, Modifiers::default());
        run_frame(&mut ui, &mut opened);
        assert_eq!(opened.as_deref(), Some("open_docs"));
    }

    #[test]
    fn interact_scroll_and_flip_anim_layout() {
        let mut ui = UiContext::new();
        let mut got_double = false;
        let mut got_right = false;
        let mut got_drag_dx = 0.0_f32;
        let gid = WidgetId(42);

        let run = |ui: &mut UiContext, d: &mut bool, r: &mut bool, dx: &mut f32| {
            ui.begin_frame(400.0, 300.0, 1.0);
            let g = ui.interact(gid, Rect::new(10.0, 10.0, 80.0, 40.0));
            if g.double_clicked {
                *d = true;
            }
            if g.right_clicked {
                *r = true;
            }
            if g.dragging {
                *dx += g.delta[0];
            }
            ui.end_frame();
        };

        run(&mut ui, &mut got_double, &mut got_right, &mut got_drag_dx);

        // Two fast left clicks -> double click
        ui.on_pointer_move(20.0, 20.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        run(&mut ui, &mut got_double, &mut got_right, &mut got_drag_dx);
        ui.step_physics(0.05);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        run(&mut ui, &mut got_double, &mut got_right, &mut got_drag_dx);
        assert!(got_double);

        // Right click
        ui.on_pointer_down(PointerButton::Right);
        ui.on_pointer_up(PointerButton::Right);
        run(&mut ui, &mut got_double, &mut got_right, &mut got_drag_dx);
        assert!(got_right);

        // Drag delta
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_move(35.0, 20.0);
        run(&mut ui, &mut got_double, &mut got_right, &mut got_drag_dx);
        assert!((got_drag_dx - 15.0).abs() < 0.01);
        ui.on_pointer_up(PointerButton::Left);

        // FLIP anim_layout smoothly interpolates position change and settles
        for _ in 0..20 {
            ui.step_physics(0.05);
        }
        let flip_id = WidgetId(99);
        ui.begin_frame(400.0, 300.0, 1.0);
        ui.txt("Tab").w(60.0).h(24.0).anim_layout(flip_id);
        ui.end_frame();
        assert!(!ui.has_active_animations());

        ui.begin_frame(400.0, 300.0, 1.0);
        ui.col(|ui| {
            ui.txt("Spacer").h(80.0);
            ui.txt("Tab").w(120.0).h(24.0).anim_layout(flip_id);
        });
        ui.end_frame();
        assert!(ui.has_active_animations());
        for _ in 0..300 {
            ui.step_physics(0.016);
            if !ui.has_active_animations() {
                break;
            }
        }
        assert!(!ui.has_active_animations());
    }

    #[test]
    fn f12_toggles_telemetry_hud_and_updates_perf_stats() {
        let mut ui = UiContext::new();
        assert!(!ui.is_hud_visible());
        ui.on_key_down(Key::F12, Modifiers::default());
        assert!(ui.is_hud_visible());

        ui.step_physics(0.016);
        ui.begin_frame(800.0, 600.0, 1.0);
        ui.txt("Main Body");
        ui.end_frame();

        let stats = ui.perf_stats();
        assert!(stats.draw_calls >= 5);
        assert!(stats.node_count >= 5);
        assert!(stats.pool_used_bytes > 0);
        assert!(stats.pool_high_water_bytes >= stats.pool_used_bytes);
        assert!(ui
            .semantics()
            .iter()
            .any(|n| n.is_overlay && n.label.contains("Telemetry")));

        ui.on_key_down(Key::F12, Modifiers::default());
        assert!(!ui.is_hud_visible());
    }

    #[test]
    fn wrapped_text_in_fixed_col_and_zstack_offset_layout() {
        use crate::ui::types::WindowConfig;

        let mut ui = UiContext::new();
        ui.begin_frame(800.0, 600.0, 1.0);
        ui.col(|ui| {
            ui.row(|ui| {
                ui.col(|ui| {
                    ui.txt("Wrapped paragraph: Lumenic lays out text across multiple lines inside bounded containers without overflowing.")
                        .sz(13.0)
                        .wrap();
                })
                .w(280.0)
                .p(8.0);
            });
            ui.txt("Next line");

            ui.zstack(|ui| {
                ui.col(|ui| {
                    ui.txt("Badge");
                })
                .w(24.0)
                .h(24.0)
                .offset(12.0, 64.0);
            })
            .w(360.0)
            .h(160.0)
            .p(4.0);
        })
        .p(12.0)
        .gap(8.0);
        ui.end_frame();

        let wrapped = ui
            .semantics()
            .iter()
            .find(|n| n.label.starts_with("Wrapped paragraph:"))
            .expect("wrapped label")
            .bounds;
        let next_line = ui
            .semantics()
            .iter()
            .find(|n| n.label == "Next line")
            .expect("next line label")
            .bounds;
        assert!(
            wrapped.h > 30.0,
            "expected wrapped multi-line height, got {wrapped:?}"
        );
        assert!(
            next_line.y >= wrapped.y + wrapped.h + 8.0,
            "next_line={next_line:?} overlapped wrapped={wrapped:?}"
        );

        let zstack_bounds = ui
            .semantics()
            .iter()
            .find(|n| n.label == "zstack")
            .expect("zstack")
            .bounds;
        let badge_bounds = ui
            .semantics()
            .iter()
            .find(|n| n.label == "Badge")
            .expect("Badge")
            .bounds;
        assert!((badge_bounds.x - (zstack_bounds.x + 4.0 + 12.0)).abs() < 0.01);
        assert!((badge_bounds.y - (zstack_bounds.y + 4.0 + 64.0)).abs() < 0.01);

        // Verify F1..F11, PageUp, PageDown, Insert keys and WindowConfig::icon_rgba / icon_png.
        ui.on_key_down(Key::F5, Modifiers::default());
        assert!(ui.shortcut_pressed(Key::F5));
        ui.on_key_down(Key::PageDown, Modifiers::default());
        assert!(ui.shortcut_pressed(Key::PageDown));
        ui.on_key_down(Key::Insert, Modifiers::default());
        assert!(ui.shortcut_pressed(Key::Insert));

        let rgba = vec![255u8; 4 * 4 * 4];
        let cfg = WindowConfig::new("IconApp").icon_rgba(4, 4, rgba.clone());
        assert_eq!(
            cfg.icon_rgba.as_ref().map(|(w, h, _)| (*w, *h)),
            Some((4, 4))
        );
        let png = crate::gfx::image::encode_png(4, 4, &rgba).expect("encode icon png");
        let cfg_png = WindowConfig::new("IconPng").icon_png(&png);
        assert_eq!(
            crate::os::resolve_window_icon(&cfg_png).map(|(w, h, _)| (w, h)),
            Some((4, 4))
        );
    }

    #[test]
    fn img_btn_with_tooltip_divider_and_font_weight() {
        use crate::gfx::sdf::SdfBatch;
        use crate::gfx::text::GlyphAtlas;
        use crate::gfx::viewport::TextureFilter;
        use crate::ui::types::{ImageFit, RectShape, TextureId};

        let mut ui = UiContext::new();
        let mut atlas = GlyphAtlas::new_fallback_only();
        let mut channel_clicks = 0u32;
        let tex = TextureId(77);

        let run = |ui: &mut UiContext, atlas: &mut GlyphAtlas, clicks: &mut u32| {
            ui.begin_frame(500.0, 300.0, 1.0);
            ui.col(|ui| {
                ui.txt("Heading").sz(18.0).bold();
                ui.txt("Subheading").sz(14.0).semibold();
                ui.divider();
                ui.row(|ui| {
                    ui.img(tex)
                        .w(40.0)
                        .h(40.0)
                        .tex_size(80, 40)
                        .fit(ImageFit::Cover)
                        .filter(TextureFilter::Nearest)
                        .circle()
                        .bd(2.0, Color::WHITE);
                    ui.vdivider();
                    if ui
                        .btn_with("chan_general", |ui| {
                            ui.txt("#").bold();
                            ui.txt("general");
                        })
                        .tooltip("Open #general")
                        .clicked()
                    {
                        *clicks += 1;
                    }
                })
                .h(44.0)
                .gap(8.0);
            })
            .w(300.0)
            .p(10.0)
            .gap(8.0);
            ui.end_frame_with(atlas);
        };

        run(&mut ui, &mut atlas, &mut channel_clicks);

        // Font weights recorded on DrawCmd::Text
        assert!(ui.draw_list().base_cmds.iter().any(|c| matches!(
            c,
            DrawCmd::Text { text, weight: 700, .. } if text == "Heading"
        )));
        assert!(ui.draw_list().base_cmds.iter().any(|c| matches!(
            c,
            DrawCmd::Text { text, weight: 600, .. } if text == "Subheading"
        )));

        // Divider stretches horizontally to inner_w (280px), VDivider vertically to row inner_h (44px).
        let hdiv = ui
            .semantics()
            .iter()
            .find(|n| n.label == "Divider")
            .expect("hdivider")
            .bounds;
        assert!((hdiv.w - 280.0).abs() < 0.01 && (hdiv.h - 1.0).abs() < 0.01);
        let vdiv = ui
            .semantics()
            .iter()
            .find(|n| n.label == "VDivider")
            .expect("vdivider")
            .bounds;
        assert!((vdiv.w - 1.0).abs() < 0.01 && (vdiv.h - 44.0).abs() < 0.01);

        // Image DrawCmd::Image with Cover UV (80x40 into 40x40 -> u in 0.25..0.75) and Circle shape.
        let img_cmd = ui
            .draw_list()
            .base_cmds
            .iter()
            .find_map(|c| match c {
                DrawCmd::Image {
                    rect,
                    tex: t,
                    filter,
                    uv,
                    shape,
                    ..
                } => Some((*rect, *t, *filter, *uv, *shape)),
                _ => None,
            })
            .expect("image draw cmd");
        assert_eq!(img_cmd.1, tex);
        assert_eq!(img_cmd.2, TextureFilter::Nearest);
        assert_eq!(img_cmd.4, RectShape::Circle);
        assert!((img_cmd.3[0] - 0.25).abs() < 0.01 && (img_cmd.3[2] - 0.75).abs() < 0.01);

        // SdfBatch emits a custom_tex run for the image.
        let mut batch = SdfBatch::default();
        batch.build(ui.draw_list(), &mut atlas, 1.0, None, 500, 300);
        assert!(batch
            .runs
            .iter()
            .any(|r| r.custom_tex == Some((tex, TextureFilter::Nearest))));

        // btn_with is focusable and activates via Tab + Enter.
        let btn_node = ui
            .semantics()
            .iter()
            .find(|n| n.label == "chan_general" && n.role == Role::Button)
            .expect("btn_with semantic node")
            .clone();
        assert!(btn_node.focusable);
        ui.on_key_down(Key::Tab, Modifiers::default());
        ui.on_key_down(Key::Enter, Modifiers::default());
        run(&mut ui, &mut atlas, &mut channel_clicks);
        assert_eq!(channel_clicks, 1);

        // Hover btn_with: tooltip schedules a one-shot wake timer instead of busy-spinning animations.
        ui.on_pointer_move(btn_node.bounds.x + 8.0, btn_node.bounds.y + 8.0);
        run(&mut ui, &mut atlas, &mut channel_clicks);
        assert!(!ui.has_active_animations());
        assert!(ui.next_wake_delay().is_some());
        assert!(!ui
            .semantics()
            .iter()
            .any(|n| n.is_overlay && n.label == "Open #general"));

        for _ in 0..10 {
            ui.step_physics(0.05);
        }
        run(&mut ui, &mut atlas, &mut channel_clicks);
        assert!(!ui.has_active_animations());
        assert!(ui.next_wake_delay().is_none());
        assert!(ui
            .semantics()
            .iter()
            .any(|n| n.is_overlay && n.label == "Open #general"));

        // Moving pointer away clears the tooltip immediately.
        ui.on_pointer_move(490.0, 290.0);
        run(&mut ui, &mut atlas, &mut channel_clicks);
        assert!(!ui
            .semantics()
            .iter()
            .any(|n| n.is_overlay && n.label == "Open #general"));
    }

    #[test]
    fn interact_discards_idle_pre_press_pointer_delta() {
        let mut ui = UiContext::new();
        let gid = WidgetId(777);
        let mut deltas: Vec<[f32; 2]> = Vec::new();

        let run = |ui: &mut UiContext, deltas: &mut Vec<[f32; 2]>| {
            ui.begin_frame(400.0, 300.0, 1.0);
            let g = ui.interact(gid, Rect::new(10.0, 10.0, 120.0, 80.0));
            if g.dragging {
                deltas.push(g.delta);
            }
            ui.end_frame();
        };

        run(&mut ui, &mut deltas);
        assert!(ui.on_pointer_move(20.0, 20.0));
        run(&mut ui, &mut deltas);

        // Simulate idle pointer moves inside already-hovered region (no redraw/end_frame).
        assert!(!ui.on_pointer_move(60.0, 50.0));
        assert!(!ui.on_pointer_move(90.0, 70.0));

        // Pressing must discard pre-press delta on the press frame.
        ui.on_pointer_down(PointerButton::Left);
        run(&mut ui, &mut deltas);
        assert_eq!(deltas.last().copied(), Some([0.0, 0.0]));

        // Post-press drag movement is reported accurately.
        assert!(ui.on_pointer_move(105.0, 75.0));
        run(&mut ui, &mut deltas);
        assert_eq!(deltas.last().copied(), Some([15.0, 5.0]));
    }

    #[test]
    fn prune_stale_state_evicts_unused_animation_caches_only() {
        let mut ui = UiContext::new();
        ui.begin_frame(800.0, 600.0, 1.0);
        ui.ids.push_id("active");
        let b = ui.col(|_| {});
        let active_id = b.id();
        let _ = b.anim_layout(active_id);
        ui.ids.pop_id();
        ui.ids.push_id("stale");
        let b2 = ui.col(|_| {});
        let stale_id = b2.id();
        let _ = b2.anim_layout(stale_id);
        ui.ids.pop_id();
        ui.end_frame();

        assert!(ui.flips.contains_key(&active_id));
        assert!(ui.flips.contains_key(&stale_id));

        for _ in 0..420 {
            ui.begin_frame(800.0, 600.0, 1.0);
            ui.ids.push_id("active");
            let b = ui.col(|_| {});
            let id = b.id();
            let _ = b.anim_layout(id);
            ui.ids.pop_id();
            ui.end_frame();
        }

        assert!(ui.flips.contains_key(&active_id));
        assert!(!ui.flips.contains_key(&stale_id));
    }

    #[test]
    fn css_box_model_flex_alignment_and_state_modifiers() {
        let mut ui = UiContext::new();
        let custom_bg = Color::from_hex(0x10B981);
        let custom_hover = Color::from_hex(0x059669);
        let custom_track = Color::from_hex(0x334155);
        let mut val = 0.5_f32;

        // 1. Margins, justify_between, align_end, align_self, btn hover preservation, slider track_bg + compact.
        ui.begin_frame(400.0, 200.0, 1.0);
        ui.row(|ui| {
            ui.btn("A")
                .w(60.0)
                .h(30.0)
                .m(10.0)
                .bg(custom_bg)
                .hover_bg(custom_hover)
                .ripple(false);
            ui.txt("B").w(40.0).h(20.0).align_self(crate::Align::End);
        })
        .w(400.0)
        .h(100.0)
        .justify_between()
        .align_start();
        crate::ui::widgets::Slider::new("Vol", &mut val, 0.0..=1.0)
            .track_bg(custom_track)
            .compact()
            .show(&mut ui);
        ui.end_frame();

        let btn_rect = ui
            .semantics()
            .iter()
            .find(|n| n.label == "A")
            .unwrap()
            .bounds;
        assert!((btn_rect.x - 10.0).abs() < 0.5);
        assert!((btn_rect.y - 10.0).abs() < 0.5);

        let b_rect = ui
            .semantics()
            .iter()
            .find(|n| n.label == "B")
            .unwrap()
            .bounds;
        assert!((b_rect.x - 360.0).abs() < 0.5);
        assert!((b_rect.y - 80.0).abs() < 0.5);

        // Compact slider omits header label ("Vol") while keeping Role::Slider accessible.
        assert!(!ui
            .semantics()
            .iter()
            .any(|n| n.role == Role::Label && n.label == "Vol"));

        // Hovering button uses custom_hover while preserving custom_bg when not hovered.
        ui.on_pointer_move(20.0, 20.0);
        ui.on_pointer_down(PointerButton::Left);
        assert!(ui.ripples.is_empty());
        ui.begin_frame(400.0, 200.0, 1.0);
        ui.btn("C").w(60.0).h(30.0).bg(custom_bg);
        ui.end_frame();
    }

    #[test]
    fn focus_ring_customization_and_focus_visible() {
        let mut ui = UiContext::new();
        let ring_col = Color::from_hex(0xFF44AA);
        let mut tab_idx = 0usize;

        let build = |ui: &mut UiContext, tab_idx: &mut usize| {
            ui.begin_frame(400.0, 200.0, 1.0);
            ui.col(|ui| {
                ui.tabs("nav", tab_idx, &["One", "Two"]);
                ui.btn("Custom")
                    .w(100.0)
                    .h(30.0)
                    .focus_ring(3.0, ring_col)
                    .focus_ring_offset(4.0);
                ui.btn("NoRing").w(100.0).h(30.0).no_focus_ring();
            })
            .gap(8.0);
            ui.end_frame();
        };

        // Frame 1: layout widgets.
        build(&mut ui, &mut tab_idx);
        let one_bounds = ui
            .semantics()
            .iter()
            .find(|n| n.label == "One")
            .unwrap()
            .bounds;

        // Pointer click on tab "One" focuses it for input, but does NOT draw a focus ring (`focus_visible == false`).
        ui.on_pointer_move(one_bounds.x + 8.0, one_bounds.y + 8.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        build(&mut ui, &mut tab_idx);
        let has_theme_ring = ui.draw_list().base_cmds.iter().any(|c| {
            matches!(
                c,
                DrawCmd::Rect {
                    bg,
                    border_width,
                    border_color,
                    ..
                } if *bg == Color::TRANSPARENT && (*border_width - 2.0).abs() < 0.01 && *border_color == ui.theme().focus_ring
            )
        });
        assert!(!has_theme_ring);

        // Keyboard Tab moves focus to "Two" (`focus_visible == true`) and draws the focus ring without clobbering tab border.
        ui.on_key_down(Key::Tab, Modifiers::default());
        build(&mut ui, &mut tab_idx);
        let has_theme_ring = ui.draw_list().base_cmds.iter().any(|c| {
            matches!(
                c,
                DrawCmd::Rect {
                    bg,
                    border_width,
                    border_color,
                    ..
                } if *bg == Color::TRANSPARENT && (*border_width - 2.0).abs() < 0.01 && *border_color == ui.theme().focus_ring
            )
        });
        assert!(has_theme_ring);

        // Tab to "Custom": draws 3px `ring_col` expanded by 4px offset.
        ui.on_key_down(Key::Tab, Modifiers::default());
        build(&mut ui, &mut tab_idx);
        let custom_bounds = ui
            .semantics()
            .iter()
            .find(|n| n.label == "Custom")
            .unwrap()
            .bounds;
        let has_custom_ring = ui.draw_list().base_cmds.iter().any(|c| {
            matches!(
                c,
                DrawCmd::Rect {
                    rect,
                    bg,
                    border_width,
                    border_color,
                    ..
                } if *bg == Color::TRANSPARENT
                    && (*border_width - 3.0).abs() < 0.01
                    && *border_color == ring_col
                    && (rect.x - (custom_bounds.x - 4.0)).abs() < 0.5
                    && (rect.w - (custom_bounds.w + 8.0)).abs() < 0.5
            )
        });
        assert!(has_custom_ring);

        // Tab to "NoRing": no focus ring is emitted.
        ui.on_key_down(Key::Tab, Modifiers::default());
        build(&mut ui, &mut tab_idx);
        let has_any_ring = ui.draw_list().base_cmds.iter().any(|c| {
            matches!(
                c,
                DrawCmd::Rect {
                    bg,
                    border_width,
                    ..
                } if *bg == Color::TRANSPARENT && *border_width > 0.0
            )
        });
        assert!(!has_any_ring);
    }

    #[test]
    fn interact_respects_tree_order_inside_hit_testable_container() {
        let mut ui = UiContext::new();
        let gid = ui.id("overlay_gesture");

        // Frame 1: zstack itself is hit_testable (hover_bg), with a hit_testable backdrop child
        // before interact(), and interact() on top of both.
        ui.begin_frame(400.0, 300.0, 1.0);
        ui.zstack(|ui| {
            ui.btn("Backdrop").w(400.0).h(300.0);
            let _ = ui.interact(gid, Rect::new(20.0, 20.0, 100.0, 60.0));
        })
        .w(400.0)
        .h(300.0)
        .hover_bg(Color::rgba(255, 255, 255, 10));
        ui.end_frame();

        // Pointer inside interact rect must hit `gid`, not the enclosing zstack or earlier Backdrop.
        ui.on_pointer_move(50.0, 40.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);

        ui.begin_frame(400.0, 300.0, 1.0);
        let mut clicked = false;
        ui.zstack(|ui| {
            ui.btn("Backdrop").w(400.0).h(300.0);
            let g = ui.interact(gid, Rect::new(20.0, 20.0, 100.0, 60.0));
            clicked = g.clicked;
        })
        .w(400.0)
        .h(300.0)
        .hover_bg(Color::rgba(255, 255, 255, 10));
        ui.end_frame();

        assert!(
            clicked,
            "interact() on top in tree order should receive click"
        );
    }

    #[test]
    fn rich_wrap_respects_max_w_in_unbounded_row_and_grid_col_w() {
        let mut ui = UiContext::new();
        let long_text =
            "This is a long rich text span that must wrap inside its max_w or grid column.";

        ui.begin_frame(600.0, 400.0, 1.0);
        ui.row(|ui| {
            ui.rich(&[Span::text(long_text)]).wrap().max_w(140.0);
        });
        ui.grid(2, |ui| {
            ui.rich(&[Span::text(long_text)]).wrap();
            ui.rich(&[Span::text("Short")]);
        })
        .w(300.0)
        .gap(10.0);
        ui.end_frame();

        let labels: Vec<Rect> = ui
            .semantics()
            .iter()
            .filter(|n| n.role == Role::Label)
            .map(|n| n.bounds)
            .collect();
        assert_eq!(labels.len(), 3);
        assert!(
            labels[0].w <= 140.5,
            "row rich with max_w(140) overflowed: {}",
            labels[0].w
        );
        assert!(
            labels[0].h > 25.0,
            "row rich with max_w(140) did not wrap vertically"
        );
        assert!(
            labels[1].w <= 145.5,
            "grid rich with wrap() overflowed col_w=145: {}",
            labels[1].w
        );
    }

    #[test]
    fn embedded_host_helpers_leave_cancel_focus_hover_and_hud_hotkey() {
        let mut ui = UiContext::new();
        let mut text = crate::ui::text_edit::TextEditState::new();
        let mut clicks = 0usize;

        let render = |ui: &mut UiContext,
                      text: &mut crate::ui::text_edit::TextEditState,
                      clicks: &mut usize| {
            ui.begin_frame(400.0, 300.0, 1.0);
            ui.col(|ui| {
                if ui.btn("Action").w(120.0).h(32.0).clicked() {
                    *clicks += 1;
                }
                ui.input("field", text).w(160.0).h(32.0);
                // Non-interactive opaque panel for is_pointer_over_ui check.
                ui.col(|_| {}).w(120.0).h(40.0).bg(Color::rgb(20, 30, 40));
            })
            .w(180.0)
            .gap(8.0);
            ui.end_frame();
        };

        render(&mut ui, &mut text, &mut clicks);
        let btn_bounds = ui
            .semantics()
            .iter()
            .find(|n| n.label == "Action")
            .unwrap()
            .bounds;
        let input_bounds = ui
            .semantics()
            .iter()
            .find(|n| n.role == Role::TextInput)
            .unwrap()
            .bounds;

        // Hovering button sets hovered_id and is_pointer_over_ui.
        assert!(ui.on_pointer_move(btn_bounds.x + 10.0, btn_bounds.y + 10.0));
        assert!(ui.hovered_id().is_some());
        assert!(ui.is_pointer_over_ui());

        // Pressing then cancelling must NOT fire a click on the next frame.
        ui.on_pointer_down(PointerButton::Left);
        assert!(ui.on_pointer_cancel());
        assert!(!ui.on_pointer_cancel());
        ui.on_pointer_up(PointerButton::Left);
        render(&mut ui, &mut text, &mut clicks);
        assert_eq!(clicks, 0);

        // Moving over the opaque non-interactive panel: hovered_id is None, is_pointer_over_ui is true.
        let panel_y = input_bounds.y + input_bounds.h + 16.0;
        ui.on_pointer_move(20.0, panel_y);
        assert_eq!(ui.hovered_id(), None);
        assert!(ui.is_pointer_over_ui());

        // Moving into transparent empty area outside panels: is_pointer_over_ui is false.
        ui.on_pointer_move(350.0, 250.0);
        assert_eq!(ui.hovered_id(), None);
        assert!(!ui.is_pointer_over_ui());

        // Hovering button again, then leaving clears pointer_pos, hovered_id, and returns true.
        assert!(ui.on_pointer_move(btn_bounds.x + 10.0, btn_bounds.y + 10.0));
        assert!(ui.hovered_id().is_some());
        assert!(ui.on_pointer_leave());
        assert_eq!(ui.pointer_pos(), None);
        assert_eq!(ui.hovered_id(), None);
        assert!(!ui.is_pointer_over_ui());
        assert!(!ui.on_pointer_leave());

        // Focus text input -> is_text_input_focused() == true; clear_focus() clears it.
        ui.on_pointer_move(input_bounds.x + 10.0, input_bounds.y + 10.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        render(&mut ui, &mut text, &mut clicks);
        assert!(ui.is_text_input_focused());
        assert!(ui.focused_id().is_some());
        ui.clear_focus();
        assert!(!ui.is_text_input_focused());
        assert_eq!(ui.focused_id(), None);

        // HUD hotkey defaults to enabled; disabling prevents F12 from toggling HUD.
        assert!(ui.hud_hotkey_enabled());
        assert!(!ui.hud_visible());
        ui.on_key_down(Key::F12, Modifiers::default());
        assert!(ui.hud_visible());
        ui.set_hud_visible(false);
        assert!(!ui.hud_visible());

        ui.set_hud_hotkey_enabled(false);
        assert!(!ui.hud_hotkey_enabled());
        ui.on_key_down(Key::F12, Modifiers::default());
        assert!(!ui.hud_visible());
        assert!(ui.shortcut_pressed(Key::F12));
    }

    #[test]
    fn nested_hscroll_reports_scroll_max_x_and_pans_via_scroll_to_x_and_on_scroll() {
        let mut ui = UiContext::new();

        let render = |ui: &mut UiContext, no_sb: bool| {
            ui.begin_frame(800.0, 800.0, 1.0);
            ui.col(|ui| {
                ui.row(|ui| {
                    let hs = ui
                        .hscroll("qm_uilib_tabs_hscroll", |ui| {
                            for i in 0..14 {
                                ui.btn_with(&format!("qm_tab_{i}"), |ui| {
                                    ui.txt("Tab");
                                })
                                .min_w(88.0)
                                .h(44.0);
                            }
                        })
                        .min_w(0.0)
                        .grow(1.0)
                        .gap(6.0);
                    if no_sb {
                        hs.scrollbar_w(0.0).no_scrollbar();
                    }
                })
                .w(756.0)
                .h(44.0);
            })
            .p(22.0);
            ui.end_frame();
        };

        // Frame 1 & 2: nested hscroll inside col + row computes scroll_max_x > 500.0 (both with and without scrollbar).
        render(&mut ui, false);
        render(&mut ui, true);

        let max_x = ui.scroll_max_x("qm_uilib_tabs_hscroll");
        assert!(
            max_x > 500.0,
            "expected positive horizontal overflow max_x, got {max_x}"
        );

        let hs_rect = ui
            .prev_rect_by_label("qm_uilib_tabs_hscroll")
            .expect("hscroll prev_rect_by_label");
        assert!((hs_rect.x - 22.0).abs() < 0.5 && (hs_rect.w - 756.0).abs() < 0.5);

        let b0_initial = ui
            .semantics()
            .iter()
            .find(|n| n.label == "qm_tab_0")
            .expect("qm_tab_0")
            .bounds;
        assert!((b0_initial.x - 22.0).abs() < 0.5);

        // Programmatic scroll_to_x shifts child positions immediately on the next layout frame.
        ui.scroll_to_x("qm_uilib_tabs_hscroll", 240.0);
        render(&mut ui, true);
        assert!((ui.scroll_offset_x("qm_uilib_tabs_hscroll") - 240.0).abs() < 0.5);
        let b0_after_scroll_to = ui
            .semantics()
            .iter()
            .find(|n| n.label == "qm_tab_0")
            .expect("qm_tab_0")
            .bounds;
        assert!(
            (b0_after_scroll_to.x - (22.0 - 240.0)).abs() < 1.0,
            "expected qm_tab_0 shifted left by 240px, got {:?}",
            b0_after_scroll_to
        );

        // Hover over hscroll rect and send horizontal wheel delta on_scroll(dx, 0.0).
        ui.on_pointer_move(hs_rect.x + 100.0, hs_rect.y + 20.0);
        ui.on_scroll(-3.0, 0.0);
        for _ in 0..40 {
            render(&mut ui, true);
            ui.step_physics(0.016);
        }
        render(&mut ui, true);
        assert!(
            (ui.scroll_offset_x("qm_uilib_tabs_hscroll") - 336.0).abs() < 1.0,
            "expected scroll_offset_x ~ 336.0 after on_scroll(-3.0, 0.0), got {}",
            ui.scroll_offset_x("qm_uilib_tabs_hscroll")
        );
        let b0_after_wheel = ui
            .semantics()
            .iter()
            .find(|n| n.label == "qm_tab_0")
            .expect("qm_tab_0")
            .bounds;
        assert!(
            (b0_after_wheel.x - (22.0 - 336.0)).abs() < 1.5,
            "expected qm_tab_0 at ~ -314.0, got {:?}",
            b0_after_wheel
        );
    }

    #[test]
    fn phase1_overlay_stack_modal_focus_trap_nested_scroll_and_wake_timers() {
        use crate::ui::text_edit::TextEditState;
        use crate::ui::widgets::ToastQueue;

        // 1. Modal focus trap + Escape closes topmost popup (dropdown) without closing modal underneath.
        let mut ui = UiContext::new();
        let mut modal_open = true;
        let mut dd_sel = 0usize;
        let render_modal_dd = |ui: &mut UiContext, open: &mut bool, sel: &mut usize| {
            ui.begin_frame(640.0, 480.0, 1.0);
            ui.btn("OutsideBg").w(120.0).h(32.0);
            ui.modal("settings_modal", open, |ui| {
                ui.btn("ModalFirst").w(120.0).h(32.0);
                ui.dropdown("ModalDD", sel, &["Alpha", "Beta"]);
                ui.btn("ModalLast").w(120.0).h(32.0);
            });
            ui.end_frame();
        };

        render_modal_dd(&mut ui, &mut modal_open, &mut dd_sel);
        // Tab cycling must stay trapped inside modal and never focus "OutsideBg".
        let outside_id = ui
            .semantics()
            .iter()
            .find(|n| n.label == "OutsideBg")
            .unwrap()
            .id;
        for _ in 0..6 {
            ui.on_key_down(Key::Tab, Modifiers::default());
            assert_ne!(ui.focused_id(), Some(outside_id));
        }

        // Open dropdown inside modal, then press Escape: dropdown closes, modal stays open!
        let dd_bounds = ui
            .semantics()
            .iter()
            .find(|n| n.label == "Alpha" && n.role == Role::Button)
            .unwrap()
            .bounds;
        ui.on_pointer_move(dd_bounds.x + 10.0, dd_bounds.y + 10.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        render_modal_dd(&mut ui, &mut modal_open, &mut dd_sel);
        assert!(ui
            .semantics()
            .iter()
            .any(|n| n.label == "Beta" && n.is_overlay));

        ui.on_key_down(Key::Escape, Modifiers::default());
        render_modal_dd(&mut ui, &mut modal_open, &mut dd_sel);
        assert!(modal_open, "Escape must dismiss dropdown before modal");
        assert!(!ui
            .semantics()
            .iter()
            .any(|n| n.label == "Beta" && n.is_overlay));

        // Second Escape closes the modal itself.
        ui.on_key_down(Key::Escape, Modifiers::default());
        render_modal_dd(&mut ui, &mut modal_open, &mut dd_sel);
        assert!(!modal_open);

        // 2. Combobox Escape dismisses popup without re-opening on the next frame while still focused.
        let mut combo_sel = 0usize;
        let mut query = TextEditState::new();
        let render_combo = |ui: &mut UiContext, sel: &mut usize, q: &mut TextEditState| {
            ui.begin_frame(500.0, 360.0, 1.0);
            ui.combobox("fruit_combo", sel, q, &["Apple", "Banana", "Cherry"]);
            ui.end_frame();
        };
        render_combo(&mut ui, &mut combo_sel, &mut query);
        let input_r = ui
            .semantics()
            .iter()
            .find(|n| n.role == Role::TextInput)
            .unwrap()
            .bounds;
        ui.on_pointer_move(input_r.x + 12.0, input_r.y + 12.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        render_combo(&mut ui, &mut combo_sel, &mut query);
        assert!(ui
            .semantics()
            .iter()
            .any(|n| n.label == "Banana" && n.is_overlay));
        ui.on_key_down(Key::Escape, Modifiers::default());
        render_combo(&mut ui, &mut combo_sel, &mut query);
        render_combo(&mut ui, &mut combo_sel, &mut query);
        assert!(
            !ui.semantics()
                .iter()
                .any(|n| n.label == "Banana" && n.is_overlay),
            "combobox must stay closed after Escape even while input remains focused"
        );

        // 3. Dropdown outside click closes popup.
        let mut dd2 = 0usize;
        let render_dd = |ui: &mut UiContext, sel: &mut usize| {
            ui.begin_frame(500.0, 360.0, 1.0);
            ui.dropdown("outside_dd", sel, &["One", "Two"]);
            ui.end_frame();
        };
        render_dd(&mut ui, &mut dd2);
        let trig = ui
            .semantics()
            .iter()
            .find(|n| n.label == "One" && n.role == Role::Button)
            .unwrap()
            .bounds;
        ui.on_pointer_move(trig.x + 10.0, trig.y + 10.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        render_dd(&mut ui, &mut dd2);
        assert!(ui
            .semantics()
            .iter()
            .any(|n| n.label == "Two" && n.is_overlay));
        ui.on_pointer_move(450.0, 320.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        render_dd(&mut ui, &mut dd2);
        assert!(!ui
            .semantics()
            .iter()
            .any(|n| n.label == "Two" && n.is_overlay));

        // 4. Nested scroll containers: innermost scroll consumes wheel without scrolling outer container.
        let mut ui_sc = UiContext::new();
        let render_scrolls = |ui: &mut UiContext| {
            ui.begin_frame(400.0, 300.0, 1.0);
            ui.scroll("outer_sc", |ui| {
                ui.scroll("inner_sc", |ui| {
                    for i in 0..20 {
                        ui.txt(&format!("Inner {i}")).h(24.0);
                    }
                })
                .w(280.0)
                .h(120.0);
                for i in 0..20 {
                    ui.txt(&format!("Outer {i}")).h(24.0);
                }
            })
            .w(360.0)
            .h(260.0);
            ui.end_frame();
        };
        render_scrolls(&mut ui_sc);
        let inner_r = ui_sc.prev_rect_by_label("inner_sc").unwrap();
        ui_sc.on_pointer_move(inner_r.x + 20.0, inner_r.y + 20.0);
        ui_sc.on_scroll(0.0, -2.0);
        render_scrolls(&mut ui_sc);
        assert!(ui_sc.scroll_offset("inner_sc") > 0.0);
        assert_eq!(
            ui_sc.scroll_offset("outer_sc"),
            0.0,
            "inner scroll must consume wheel delta without scrolling outer container"
        );

        // 5. Toasts schedule a one-shot wake timer without spinning has_active_animations().
        let mut ui_t = UiContext::new();
        let mut toasts = ToastQueue::new();
        toasts.info("Saved!");
        ui_t.begin_frame(500.0, 300.0, 1.0);
        ui_t.toasts(&mut toasts);
        ui_t.end_frame();
        assert!(!ui_t.has_active_animations());
        let wake = ui_t.next_wake_delay().expect("toast wake timer scheduled");
        assert!(wake > 3.0 && wake <= 3.6);
    }

    #[test]
    fn phase0_widget_trait_z_index_segment_tint_strikethrough_and_transitions() {
        use crate::gfx::text::GlyphAtlas;
        use crate::ui::widgets::Button;
        use crate::ui::{BoxStyle, Span, TooltipStyle};

        // 1. Widget trait via ui.add(...)
        let mut ui = UiContext::new();
        ui.set_tooltip_style(TooltipStyle {
            delay_s: Some(0.2),
            bg: Some(Color::rgb(12, 18, 30)),
            ..TooltipStyle::default()
        });
        ui.begin_frame(400.0, 300.0, 1.0);
        let clicked = ui.add(Button::new("Save")).w(120.0).clicked();
        assert!(!clicked);

        // 2. ZStack z_index ordering: child with higher z_index paints last.
        let red = Color::rgb(220, 40, 40);
        let blue = Color::rgb(40, 80, 220);
        ui.zstack(|ui| {
            ui.row(|_| {}).w(60.0).h(60.0).bg(red).z_index(10);
            ui.row(|_| {}).w(60.0).h(60.0).bg(blue).z_index(-5);
        })
        .w(80.0)
        .h(80.0);

        // 3. Segment tinting via .fg(color) on spinner.
        let tint = Color::rgb(255, 64, 16);
        ui.spinner().fg(tint);

        // 4. BoxStyle per-side & transition_ms parity.
        let card_style = BoxStyle::new()
            .pt(4.0)
            .pb(6.0)
            .pl(8.0)
            .pr(10.0)
            .bd_left(2.0, Color::rgb(40, 200, 120))
            .transition_ms(120.0)
            .bg(Color::rgb(30, 30, 40))
            .hover_bg(Color::rgb(90, 90, 110));
        ui.row(|ui| {
            ui.txt("Card");
        })
        .apply(&card_style);

        ui.end_frame();

        let rect_colors: Vec<Color> = ui
            .draw_list()
            .base_cmds
            .iter()
            .filter_map(|cmd| match cmd {
                DrawCmd::Rect { bg, .. } if *bg == red || *bg == blue => Some(*bg),
                _ => None,
            })
            .collect();
        assert_eq!(
            rect_colors,
            vec![blue, red],
            "higher z_index must paint after lower z_index"
        );

        let seg_cmd = ui
            .draw_list()
            .base_cmds
            .iter()
            .find_map(|cmd| match cmd {
                DrawCmd::Segments { segments, .. } if !segments.is_empty() => Some(segments),
                _ => None,
            })
            .expect("spinner emits DrawCmd::Segments");
        assert!(
            seg_cmd
                .iter()
                .all(|s| s.color.r == tint.r && s.color.g == tint.g && s.color.b == tint.b),
            "spinner segments must adopt explicit .fg() tint RGB"
        );

        // 5. Span::Strikethrough produces foreground strike-through decoration rect.
        let mut atlas = GlyphAtlas::new_fallback_only();
        let spans = [
            lumenic_core::OwnedSpan::from(&Span::text("Keep ")),
            lumenic_core::OwnedSpan::from(&Span::strikethrough("Old")),
        ];
        let rich = atlas.shape_rich_formatted_to_quads(
            &spans,
            Rect::new(0.0, 0.0, 200.0, 30.0),
            1.0,
            Color::WHITE,
            Color::rgba(40, 40, 40, 255),
            Color::rgba(40, 60, 120, 255),
            Color::rgb(96, 165, 250),
            14.0,
            None,
            false,
            false,
            crate::ui::TextAlign::Left,
            0.0,
            1.35,
        );
        assert!(
            !rich.fg_rects.is_empty(),
            "Span::Strikethrough must emit a foreground strike-through rect"
        );

        // 6. Color::lerp sanity.
        let mid = Color::rgb(0, 100, 200).lerp(Color::rgb(100, 200, 0), 0.5);
        assert_eq!(mid, Color::rgb(50, 150, 100));
    }
}
