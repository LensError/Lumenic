//! Interactive data charts: [`LineChart`] and [`BarChart`] over borrowed [`ChartSeries`],
//! styled via [`ChartStyle`] and reporting pointer hover through [`ChartResponse`].
//!
//! Charts draw only with SDF rect nodes, non-normalized `DrawCmd::Segments` stroke batches, and
//! text, so they render identically on the GPU backends and the `--inspect` CPU rasterizer.
//! Hover uses one invisible hit-testable strip per data point (or bar), so the frame only redraws
//! when the hovered point changes and `ControlFlow::Wait` is preserved while the pointer rests.

use super::*;
use crate::sys::id::WidgetId;
use crate::ui::context::{shift_color_luminance, Widget};

/// Fallback categorical colors used after `theme.primary` when no explicit palette is set.
const DEFAULT_PALETTE: [u32; 7] = [
    0x22C55E, 0xF59E0B, 0xEF4444, 0xA855F7, 0x14B8A6, 0xEC4899, 0x84CC16,
];
/// Upper bound on emitted tick marks per axis.
const MAX_TICKS: usize = 64;
// Public data and style types
/// One named data series plotted by [`LineChart`] or [`BarChart`].
///
/// Non-finite values (`NaN`, `inf`) are treated as gaps: lines break around them and bars are skipped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartSeries<'a> {
    /// Series name shown in the legend and tooltip.
    pub name: &'a str,
    /// Sample values; index `i` maps to x position / category `i`.
    pub values: &'a [f32],
    /// Optional explicit color (defaults to the [`ChartStyle`] palette entry for this series index).
    pub color: Option<Color>,
}

impl<'a> ChartSeries<'a> {
    /// Creates a series named `name` over `values` with a palette-derived color.
    pub const fn new(name: &'a str, values: &'a [f32]) -> Self {
        Self {
            name,
            values,
            color: None,
        }
    }

    /// Overrides the series color.
    pub const fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// Visual overrides shared by [`LineChart`] and [`BarChart`]. `None` fields inherit from the active [`Theme`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartStyle {
    /// Chart background (defaults to `theme.surface`).
    pub bg: Option<Color>,
    /// Outer border `(width, color)` (defaults to `(1.0, theme.border)`).
    pub border: Option<(f32, Color)>,
    /// Outer corner radius (defaults to `theme.radius`).
    pub radius: Option<f32>,
    /// Inner padding around the plot, labels, and legend (defaults to `12.0`).
    pub padding: Option<f32>,
    /// Gridline color (defaults to `theme.border`).
    pub grid_color: Option<Color>,
    /// Baseline / zero axis color (defaults to `theme.text_muted`).
    pub axis_color: Option<Color>,
    /// Tick and category label color (defaults to `theme.text_muted`).
    pub label_fg: Option<Color>,
    /// Label, legend, and tooltip font size (defaults to `theme.font_size - 2.0`).
    pub font_size: Option<f32>,
    /// Line series stroke width (defaults to `2.0`).
    pub line_width: Option<f32>,
    /// Line point marker radius; `0.0` hides markers except isolated points (defaults to `3.0`).
    pub point_radius: Option<f32>,
    /// Gap between bars within a category group (defaults to `2.0`).
    pub bar_gap: Option<f32>,
    /// Gap between category groups (defaults to 25% of the category slot).
    pub group_gap: Option<f32>,
    /// Bar corner radius (defaults to `3.0`).
    pub bar_radius: Option<f32>,
    /// Forces the legend on or off (defaults to shown when there is more than one series).
    pub show_legend: Option<bool>,
    /// Legend text color (defaults to `theme.text`).
    pub legend_fg: Option<Color>,
    /// Line chart hover crosshair color (defaults to `theme.text_muted`).
    pub crosshair_color: Option<Color>,
    /// Hovered category band background (defaults to `theme.text` at low alpha).
    pub hover_bg: Option<Color>,
    /// Tooltip background (defaults to `theme.surface`).
    pub tooltip_bg: Option<Color>,
    /// Tooltip text color (defaults to `theme.text`).
    pub tooltip_fg: Option<Color>,
    /// Tooltip border `(width, color)` (defaults to `(1.0, theme.border)`).
    pub tooltip_border: Option<(f32, Color)>,
    /// Series color palette cycled by series index (defaults to `theme.primary` plus a fixed set).
    pub palette: Option<Vec<Color>>,
}

impl ChartStyle {
    /// Creates an empty style inheriting every value from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the chart background.
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Overrides the outer border (`width = 0.0` removes it).
    pub fn border(mut self, width: f32, color: Color) -> Self {
        self.border = Some((width.max(0.0), color));
        self
    }

    /// Overrides the outer corner radius.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.0));
        self
    }

    /// Overrides the inner padding.
    pub fn padding(mut self, pad: f32) -> Self {
        self.padding = Some(pad.max(0.0));
        self
    }

    /// Overrides the gridline color.
    pub fn grid_color(mut self, color: Color) -> Self {
        self.grid_color = Some(color);
        self
    }

    /// Overrides the baseline / zero axis color.
    pub fn axis_color(mut self, color: Color) -> Self {
        self.axis_color = Some(color);
        self
    }

    /// Overrides the tick and category label color.
    pub fn label_fg(mut self, color: Color) -> Self {
        self.label_fg = Some(color);
        self
    }

    /// Overrides the label, legend, and tooltip font size.
    pub fn font_size(mut self, pt: f32) -> Self {
        self.font_size = Some(pt.max(1.0));
        self
    }

    /// Overrides the line series stroke width.
    pub fn line_width(mut self, width: f32) -> Self {
        self.line_width = Some(width.max(0.5));
        self
    }

    /// Overrides the point marker radius (`0.0` hides markers except isolated points).
    pub fn point_radius(mut self, radius: f32) -> Self {
        self.point_radius = Some(radius.max(0.0));
        self
    }

    /// Overrides the gap between bars within a category group.
    pub fn bar_gap(mut self, gap: f32) -> Self {
        self.bar_gap = Some(gap.max(0.0));
        self
    }

    /// Overrides the gap between category groups.
    pub fn group_gap(mut self, gap: f32) -> Self {
        self.group_gap = Some(gap.max(0.0));
        self
    }

    /// Overrides the bar corner radius.
    pub fn bar_radius(mut self, radius: f32) -> Self {
        self.bar_radius = Some(radius.max(0.0));
        self
    }

    /// Forces the legend on or off.
    pub fn show_legend(mut self, show: bool) -> Self {
        self.show_legend = Some(show);
        self
    }

    /// Overrides the legend text color.
    pub fn legend_fg(mut self, color: Color) -> Self {
        self.legend_fg = Some(color);
        self
    }

    /// Overrides the line chart crosshair color.
    pub fn crosshair_color(mut self, color: Color) -> Self {
        self.crosshair_color = Some(color);
        self
    }

    /// Overrides the hovered category band background.
    pub fn hover_bg(mut self, color: Color) -> Self {
        self.hover_bg = Some(color);
        self
    }

    /// Overrides tooltip background and text colors.
    pub fn tooltip(mut self, bg: Color, fg: Color) -> Self {
        self.tooltip_bg = Some(bg);
        self.tooltip_fg = Some(fg);
        self
    }

    /// Overrides the tooltip border (`width = 0.0` removes it).
    pub fn tooltip_border(mut self, width: f32, color: Color) -> Self {
        self.tooltip_border = Some((width.max(0.0), color));
        self
    }

    /// Overrides the series color palette (an empty palette falls back to the default).
    pub fn palette(mut self, colors: &[Color]) -> Self {
        self.palette = Some(colors.to_vec());
        self
    }
}

/// Hover and click state returned by [`LineChart::show`] and [`BarChart::show`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChartResponse {
    /// Hovered `(series, index)`. For line charts the series is the one nearest the pointer.
    pub hovered: Option<(usize, usize)>,
    /// Finite value of the hovered point or bar.
    pub hovered_value: Option<f32>,
    /// `(series, index)` clicked this frame.
    pub clicked: Option<(usize, usize)>,
}
// Scale math
/// Resolved value axis: `lo < hi` are always finite, `ticks` lie inside `[lo, hi]`.
#[derive(Clone, Debug, PartialEq)]
struct AxisScale {
    lo: f64,
    hi: f64,
    step: f64,
    decimals: usize,
    ticks: Vec<f64>,
}

/// Rounds `span / target` up to a `1 / 2 / 2.5 / 5 x 10^k` step.
fn nice_step(span: f64, target: usize) -> f64 {
    let raw = span / target.max(1) as f64;
    if !(raw.is_finite() && raw > 0.0) {
        return 1.0;
    }
    let mag = 10f64.powf(raw.log10().floor());
    if !(mag.is_finite() && mag > 0.0) {
        return 1.0;
    }
    let norm = raw / mag;
    let nice = if norm <= 1.0 {
        1.0
    } else if norm <= 2.0 {
        2.0
    } else if norm <= 2.5 {
        2.5
    } else if norm <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice * mag
}

/// Smallest decimal count (`0..=6`) that prints `step` exactly.
fn step_decimals(step: f64) -> usize {
    let mut d = 0usize;
    while d < 6 {
        let scaled = step * 10f64.powi(d as i32);
        if (scaled - scaled.round()).abs() <= 1e-6 * scaled.abs().max(1.0) {
            break;
        }
        d += 1;
    }
    d
}

/// Finite `(min, max)` over all series values, or `None` when no finite value exists.
fn finite_bounds(series: &[ChartSeries<'_>]) -> Option<(f64, f64)> {
    series
        .iter()
        .flat_map(|s| s.values.iter())
        .filter(|v| v.is_finite())
        .fold(None, |acc, &v| {
            let v = f64::from(v);
            Some(acc.map_or((v, v), |(lo, hi): (f64, f64)| (lo.min(v), hi.max(v))))
        })
}

impl AxisScale {
    /// Builds a scale from data `bounds`, or from a valid `explicit` range (used verbatim).
    ///
    /// Auto ranges snap outward to the nice step; flat or empty data expands to a non-zero span.
    fn new(
        bounds: Option<(f64, f64)>,
        explicit: Option<(f32, f32)>,
        include_zero: bool,
        target: usize,
    ) -> Self {
        let explicit = explicit
            .map(|(a, b)| (f64::from(a.min(b)), f64::from(a.max(b))))
            .filter(|(a, b)| a.is_finite() && b.is_finite() && b - a > 0.0);
        let (mut lo, mut hi, auto) = match explicit {
            Some((a, b)) => (a, b, false),
            None => {
                let (mut a, mut b) = bounds.unwrap_or((0.0, 1.0));
                if include_zero {
                    a = a.min(0.0);
                    b = b.max(0.0);
                }
                (a, b, true)
            }
        };
        if !(lo.is_finite() && hi.is_finite() && hi - lo > 0.0) {
            let v = if lo.is_finite() { lo } else { 0.0 };
            if v == 0.0 {
                (lo, hi) = if include_zero {
                    (0.0, 1.0)
                } else {
                    (-1.0, 1.0)
                };
            } else {
                let d = v.abs() * 0.1;
                (lo, hi) = (v - d, v + d);
                if include_zero {
                    lo = lo.min(0.0);
                    hi = hi.max(0.0);
                }
            }
        }
        let mut step = nice_step(hi - lo, target);
        if auto {
            let (a, b) = ((lo / step).floor() * step, (hi / step).ceil() * step);
            if a.is_finite() && b.is_finite() && b > a {
                (lo, hi) = (a, b);
            }
        }
        if (hi - lo) / step > MAX_TICKS as f64 {
            step = nice_step(hi - lo, MAX_TICKS / 2);
        }
        let first = (lo / step - 1e-9).ceil();
        let ticks: Vec<f64> = (0..MAX_TICKS)
            .map(|k| (first + k as f64) * step)
            .take_while(|&t| t <= hi + step * 1e-9)
            .map(|t| if t.abs() < step * 1e-9 { 0.0 } else { t })
            .collect();
        Self {
            lo,
            hi,
            step,
            decimals: step_decimals(step),
            ticks,
        }
    }

    /// Maps `v` to `0.0..=1.0` across `[lo, hi]` (bounded to `[-1e4, 1e4]` for far outliers).
    fn norm(&self, v: f64) -> f32 {
        let span = self.hi - self.lo;
        if span > 0.0 && v.is_finite() {
            ((v - self.lo) / span).clamp(-1e4, 1e4) as f32
        } else {
            0.0
        }
    }
}

fn trim_num(v: f64, max_dec: usize) -> String {
    let s = format!("{v:.max_dec$}");
    let s = if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    };
    if s == "-0" {
        String::from("0")
    } else {
        s
    }
}

/// Formats an axis tick with fixed `decimals`, using `k`/`M`/`B`/`T` suffixes for large integers.
fn format_tick(v: f64, decimals: usize) -> String {
    if !v.is_finite() {
        return String::from("?");
    }
    let a = v.abs();
    if a >= 1e15 {
        return format!("{v:.1e}");
    }
    if decimals == 0 && a >= 10_000.0 {
        let (div, suffix) = if a >= 1e12 {
            (1e12, "T")
        } else if a >= 1e9 {
            (1e9, "B")
        } else if a >= 1e6 {
            (1e6, "M")
        } else {
            (1e3, "k")
        };
        return format!("{}{suffix}", trim_num(v / div, 2));
    }
    let s = format!("{v:.decimals$}");
    if s.starts_with('-') && s[1..].bytes().all(|b| b == b'0' || b == b'.') {
        s[1..].to_string()
    } else {
        s
    }
}

/// Formats a tooltip value with up to three trimmed decimals.
fn format_value(v: f64) -> String {
    if !v.is_finite() {
        String::from("?")
    } else if v.abs() >= 1e15 {
        format!("{v:.3e}")
    } else {
        trim_num(v, 3)
    }
}

/// Clips segment `p0 -> p1` to the horizontal band `[top, bottom]`.
fn clip_seg_y(p0: [f32; 2], p1: [f32; 2], top: f32, bottom: f32) -> Option<([f32; 2], [f32; 2])> {
    if (p0[1] < top && p1[1] < top) || (p0[1] > bottom && p1[1] > bottom) {
        return None;
    }
    let dy = p1[1] - p0[1];
    if dy.abs() <= f32::EPSILON {
        return Some((p0, p1));
    }
    let at = |y: f32| [p0[0] + (p1[0] - p0[0]) * ((y - p0[1]) / dy), y];
    let clamp_pt = |p: [f32; 2]| {
        if p[1] < top {
            at(top)
        } else if p[1] > bottom {
            at(bottom)
        } else {
            p
        }
    };
    Some((clamp_pt(p0), clamp_pt(p1)))
}

/// X coordinate of point `i` of `n` across `[x0, x0 + w]` (a single point is centered).
fn point_x(i: usize, n: usize, x0: f32, w: f32) -> f32 {
    if n <= 1 {
        x0 + w * 0.5
    } else {
        x0 + w * (i as f32 / (n - 1) as f32)
    }
}

/// Index of the point nearest local x `lx` (inverse of [`point_x`]), clamped to `0..n`.
fn point_index(lx: f32, n: usize, x0: f32, w: f32) -> usize {
    if n <= 1 || w.is_nan() || w <= 0.0 {
        return 0;
    }
    let t = ((lx - x0) / w * (n - 1) as f32).round();
    if t.is_finite() {
        (t.max(0.0) as usize).min(n - 1)
    } else {
        0
    }
}

/// Pointer position relative to the chart's previous-frame rect, if both are known.
fn local_pointer(ui: &UiContext, id: WidgetId) -> Option<[f32; 2]> {
    let [px, py] = ui.pointer_pos?;
    let r = ui.prev_rects.get(&id)?;
    Some([px - r.x, py - r.y])
}

/// Label stride so labels of `label_w` never overlap at `spacing` per slot.
fn label_stride(label_w: f32, spacing: f32) -> usize {
    if !(spacing.is_finite() && spacing > 0.0) {
        return 1;
    }
    let k = ((label_w + 8.0) / spacing).ceil();
    if k.is_finite() && k >= 1.0 {
        (k as usize).max(1)
    } else {
        1
    }
}

fn est_text_w(text: &str, font_size: f32) -> f32 {
    text.chars().count() as f32 * font_size * 0.58
}
// Shared rendering helpers
/// Concrete style values after theme inheritance and sanitizing.
struct Resolved {
    bg: Color,
    border: (f32, Color),
    radius: f32,
    pad: f32,
    grid: Color,
    axis: Color,
    label: Color,
    fs: f32,
    line_w: f32,
    point_r: f32,
    bar_gap: f32,
    group_gap: Option<f32>,
    bar_radius: f32,
    legend: Option<bool>,
    legend_fg: Color,
    crosshair: Color,
    hover_bg: Color,
    tip_bg: Color,
    tip_fg: Color,
    tip_border: (f32, Color),
    palette: Vec<Color>,
    is_dark: bool,
}

fn fin(v: Option<f32>, default: f32, min: f32) -> f32 {
    v.filter(|x| x.is_finite()).unwrap_or(default).max(min)
}

impl Resolved {
    fn new(st: &ChartStyle, theme: &Theme) -> Self {
        let palette = match &st.palette {
            Some(p) if !p.is_empty() => p.clone(),
            _ => core::iter::once(theme.primary)
                .chain(DEFAULT_PALETTE.iter().map(|&h| Color::from_hex(h)))
                .collect(),
        };
        let t = theme.text;
        let (bw, bc) = st.border.unwrap_or((1.0, theme.border));
        let (tw, tc) = st.tooltip_border.unwrap_or((1.0, theme.border));
        Self {
            bg: st.bg.unwrap_or(theme.surface),
            border: (fin(Some(bw), 0.0, 0.0), bc),
            radius: fin(st.radius, theme.radius, 0.0),
            pad: fin(st.padding, 12.0, 0.0),
            grid: st.grid_color.unwrap_or(theme.border),
            axis: st.axis_color.unwrap_or(theme.text_muted),
            label: st.label_fg.unwrap_or(theme.text_muted),
            fs: fin(st.font_size, (theme.font_size - 2.0).max(8.0), 1.0),
            line_w: fin(st.line_width, 2.0, 0.5),
            point_r: fin(st.point_radius, 3.0, 0.0),
            bar_gap: fin(st.bar_gap, 2.0, 0.0),
            group_gap: st.group_gap.filter(|g| g.is_finite()).map(|g| g.max(0.0)),
            bar_radius: fin(st.bar_radius, 3.0, 0.0),
            legend: st.show_legend,
            legend_fg: st.legend_fg.unwrap_or(theme.text),
            crosshair: st.crosshair_color.unwrap_or(theme.text_muted),
            hover_bg: st.hover_bg.unwrap_or(Color::rgba(t.r, t.g, t.b, 18)),
            tip_bg: st.tooltip_bg.unwrap_or(theme.surface),
            tip_fg: st.tooltip_fg.unwrap_or(theme.text),
            tip_border: (fin(Some(tw), 0.0, 0.0), tc),
            palette,
            is_dark: theme.is_dark,
        }
    }

    fn series_color(&self, s: &ChartSeries<'_>, idx: usize) -> Color {
        s.color.unwrap_or_else(|| {
            self.palette
                .get(idx % self.palette.len().max(1))
                .copied()
                .unwrap_or(Color::WHITE)
        })
    }

    fn highlight(&self, c: Color) -> Color {
        shift_color_luminance(c, if self.is_dark { 36 } else { -36 })
    }

    fn line_h(&self) -> f32 {
        self.fs * 1.4
    }

    fn legend_h(&self, series: &[ChartSeries<'_>]) -> f32 {
        if !series.is_empty() && self.legend.unwrap_or(series.len() > 1) {
            self.line_h() + 8.0
        } else {
            0.0
        }
    }
}

/// Derives a stable child id `parent / index / tag` from the current id scope.
fn derive_id(ui: &mut UiContext, parent: WidgetId, index: u64, tag: &str) -> WidgetId {
    ui.ids.push_u64(parent.0);
    ui.ids.push_u64(index);
    let id = ui.ids.id(tag);
    ui.ids.pop_id();
    ui.ids.pop_id();
    id
}

fn seg(p0: [f32; 2], p1: [f32; 2], width: f32, color: Color) -> StrokeSegment {
    StrokeSegment {
        p0,
        p1,
        width,
        color,
    }
}

/// Sequential child-id allocator scoped to the current container.
struct ChildIds(u64);

impl ChildIds {
    fn next(&mut self, ui: &mut UiContext, tag: &str) -> WidgetId {
        ui.ids.push_u64(self.0);
        let id = ui.ids.id(tag);
        ui.ids.pop_id();
        self.0 = self.0.wrapping_add(1);
        id
    }
}

/// Emits a fixed-size SDF rect leaf (no offset applied).
fn rect_leaf(ui: &mut UiContext, id: WidgetId, w: f32, h: f32, color: Color) -> StyleBuilder<'_> {
    let (w, h) = (w.max(0.0), h.max(0.0));
    let mut node = LayoutNode::new_leaf(id, Role::Container, String::new());
    node.style.width = Some(w);
    node.style.height = Some(h);
    node.style.bg = Some(color);
    node.intrinsic_w = w;
    node.intrinsic_h = h;
    node.content_w = w;
    node.content_h = h;
    let idx = ui.alloc_node(node, true);
    StyleBuilder {
        ui,
        node_idx: idx,
        changed: false,
    }
}

/// Emits an SDF rect at local `r` inside the chart; skipped when degenerate.
fn place_rect(ui: &mut UiContext, ids: &mut ChildIds, r: Rect, color: Color, radius: f32) {
    if !(r.w > 0.0 && r.h > 0.0 && r.x.is_finite() && r.y.is_finite()) {
        return;
    }
    let id = ids.next(ui, "__chart_rect__");
    let radius = radius.min(r.w.min(r.h) * 0.5).max(0.0);
    let _ = rect_leaf(ui, id, r.w, r.h, color)
        .r(radius)
        .offset(r.x, r.y);
}

/// Emits an SDF circle marker centered at local `c` with an optional ring.
fn place_dot(
    ui: &mut UiContext,
    ids: &mut ChildIds,
    c: [f32; 2],
    r: f32,
    fill: Color,
    ring: Option<(f32, Color)>,
) {
    if !(r > 0.0 && c[0].is_finite() && c[1].is_finite()) {
        return;
    }
    let id = ids.next(ui, "__chart_dot__");
    let mut b = rect_leaf(ui, id, r * 2.0, r * 2.0, fill)
        .circle()
        .offset(c[0] - r, c[1] - r);
    if let Some((w, col)) = ring {
        b = b.bd(w, col);
    }
    let _ = b;
}

/// Emits a non-normalized stroke batch covering the whole chart; skipped when empty.
fn place_segments(
    ui: &mut UiContext,
    ids: &mut ChildIds,
    w: f32,
    h: f32,
    segments: Vec<StrokeSegment>,
) {
    if segments.is_empty() {
        return;
    }
    let id = ids.next(ui, "__chart_segs__");
    let mut node = LayoutNode::new_leaf(id, Role::Container, String::new());
    node.style.width = Some(w);
    node.style.height = Some(h);
    node.payload = NodePayload::Segments {
        segments,
        normalized: false,
    };
    node.intrinsic_w = w;
    node.intrinsic_h = h;
    node.content_w = w;
    node.content_h = h;
    let idx = ui.alloc_node(node, true);
    let _ = StyleBuilder {
        ui,
        node_idx: idx,
        changed: false,
    }
    .offset(0.0, 0.0);
}

/// Emits a single-line label in local box `r` with `align`.
fn place_label(ui: &mut UiContext, text: &str, r: Rect, align: TextAlign, rs: &Resolved) {
    if text.is_empty() || !(r.w > 0.0 && r.x.is_finite() && r.y.is_finite()) {
        return;
    }
    let _ = ui
        .txt(text)
        .offset(r.x, r.y)
        .w(r.w)
        .h(r.h)
        .sz(rs.fs)
        .fg(rs.label)
        .align(align)
        .ellipsis();
}

/// Emits an invisible hit-testable hover strip at local `r` with semantic label/value.
fn place_hit(
    ui: &mut UiContext,
    id: WidgetId,
    r: Rect,
    label: String,
    value: String,
    enabled: bool,
) {
    if !(r.w > 0.0 && r.h > 0.0) {
        return;
    }
    let mut node = LayoutNode::new_leaf(id, Role::Container, label);
    node.semantic_value = Some(value);
    node.style.width = Some(r.w);
    node.style.height = Some(r.h);
    node.intrinsic_w = r.w;
    node.intrinsic_h = r.h;
    node.hit_testable = enabled;
    node.enabled = enabled;
    let idx = ui.alloc_node(node, true);
    let _ = StyleBuilder {
        ui,
        node_idx: idx,
        changed: false,
    }
    .offset(r.x, r.y);
}

/// Emits the series legend row at local `(x, y)`.
fn place_legend(
    ui: &mut UiContext,
    series: &[ChartSeries<'_>],
    rs: &Resolved,
    x: f32,
    y: f32,
    w: f32,
) {
    let sw = (rs.fs * 0.75).max(6.0);
    let h = rs.line_h();
    let _ = ui
        .row(|ui| {
            for (i, s) in series.iter().enumerate() {
                let color = rs.series_color(s, i);
                ui.ids.push_u64(i as u64);
                ui.row(|ui| {
                    let id = ui.ids.id("__chart_swatch__");
                    let _ = rect_leaf(ui, id, sw, sw, color).r(2.0);
                    let _ = ui.txt(s.name).sz(rs.fs).fg(rs.legend_fg);
                })
                .gap(5.0)
                .align_center();
                ui.ids.pop_id();
            }
        })
        .gap(12.0)
        .align_center()
        .offset(x, y)
        .w(w.max(0.0))
        .h(h)
        .clip();
}

/// Tooltip line: swatch color, text, emphasized.
type TipRow = (Color, String, bool);

/// Emits the floating value tooltip near the pointer in the overlay pass.
fn emit_tooltip(ui: &mut UiContext, tip_id: WidgetId, rs: &Resolved, title: &str, rows: &[TipRow]) {
    let Some([px, py]) = ui.pointer_pos else {
        return;
    };
    let fs = rs.fs;
    let est_w = rows
        .iter()
        .map(|(_, t, _)| est_text_w(t, fs) + fs + 6.0)
        .fold(est_text_w(title, fs), f32::max)
        + 16.0;
    let x = if px + 14.0 + est_w > ui.viewport_w {
        (px - 14.0 - est_w).max(4.0)
    } else {
        px + 14.0
    };
    let sw = (fs * 0.75).max(6.0);
    let fg = rs.tip_fg;
    let mut b = ui.build_container_overlay_with_id("__chart_tooltip__", tip_id, |ui| {
        if !title.is_empty() {
            let _ = ui.txt(title).fg(fg).sz(fs).semibold();
        }
        for (i, (color, text, strong)) in rows.iter().enumerate() {
            ui.ids.push_u64(i as u64);
            ui.row(|ui| {
                let id = ui.ids.id("__chart_tip_swatch__");
                let _ = rect_leaf(ui, id, sw, sw, *color).r(2.0);
                let mut t = ui.txt(text).fg(fg).sz(fs);
                if *strong {
                    t = t.semibold();
                }
                let _ = t;
            })
            .gap(6.0)
            .align_center();
            ui.ids.pop_id();
        }
    });
    let idx = b.node_idx;
    b.ui.nodes[idx].role = Role::Tooltip;
    b = b
        .pos(x, py + 14.0)
        .clamp_viewport()
        .p(8.0)
        .gap(4.0)
        .bg(rs.tip_bg)
        .r(6.0)
        .shadow(10.0, Color::rgba(0, 0, 0, 110));
    if rs.tip_border.0 > 0.0 {
        b = b.bd(rs.tip_border.0, rs.tip_border.1);
    }
    let _ = b;
}

/// Resolves the chart's logical size; `fill_width` reads last frame's laid-out width.
fn chart_size(ui: &mut UiContext, id: WidgetId, w: f32, h: f32, fill_width: bool) -> (f32, f32) {
    let w = if fill_width {
        let w = ui
            .prev_rects
            .get(&id)
            .map(|r| r.w)
            .filter(|&pw| pw.is_finite() && pw > 1.0)
            .unwrap_or(w);
        // Geometry is built for the previous width; request a follow-up frame if layout disagrees.
        ui.probe_width(id, w);
        w
    } else {
        w
    };
    (fin(Some(w), 0.0, 0.0), fin(Some(h), 0.0, 0.0))
}

/// Applies frame styling, size, clip, and semantics to the chart container.
fn finish_frame<'u>(
    mut b: StyleBuilder<'u>,
    rs: &Resolved,
    size: (f32, f32),
    fill_width: bool,
    summary: String,
) -> &'u mut UiContext {
    let idx = b.node_idx;
    b.ui.nodes[idx].role = Role::Image;
    b.ui.nodes[idx].semantic_value = Some(summary);
    b = if fill_width {
        b.w_frac(1.0)
    } else {
        b.w(size.0)
    };
    b = b.h(size.1).bg(rs.bg).r(rs.radius).clip();
    if rs.border.0 > 0.0 {
        b = b.bd(rs.border.0, rs.border.1);
    }
    b.ui
}

fn values_summary(series: &[ChartSeries<'_>], i: usize, fmt: &dyn Fn(f64) -> String) -> String {
    let mut out = String::new();
    for s in series {
        if let Some(v) = s.values.get(i).filter(|v| v.is_finite()) {
            if !out.is_empty() {
                out.push_str(", ");
            }
            if !s.name.is_empty() {
                out.push_str(s.name);
                out.push_str(": ");
            }
            out.push_str(&fmt(f64::from(*v)));
        }
    }
    out
}

fn series_line(name: &str, value: String) -> String {
    if name.is_empty() {
        value
    } else {
        format!("{name}: {value}")
    }
}
// LineChart
/// Configure-before-build multi-series line chart with auto or explicit Y bounds, nice ticks,
/// gridlines, optional X labels, a legend, and a hover crosshair with a floating value tooltip.
pub struct LineChart<'a> {
    id_label: &'a str,
    series: &'a [ChartSeries<'a>],
    x_labels: &'a [&'a str],
    y_range: Option<(f32, f32)>,
    include_zero: bool,
    ticks: usize,
    size: (f32, f32),
    fill_width: bool,
    grid: (bool, bool),
    crosshair: bool,
    tooltip: bool,
    formatter: Option<fn(f64) -> String>,
    style: ChartStyle,
    enabled: bool,
}

impl<'a> LineChart<'a> {
    /// Creates a `400 x 240` line chart over `series`.
    pub fn new(id_label: &'a str, series: &'a [ChartSeries<'a>]) -> Self {
        Self {
            id_label,
            series,
            x_labels: &[],
            y_range: None,
            include_zero: false,
            ticks: 5,
            size: (400.0, 240.0),
            fill_width: false,
            grid: (true, false),
            crosshair: true,
            tooltip: true,
            formatter: None,
            style: ChartStyle::default(),
            enabled: true,
        }
    }

    /// Sets X axis labels by point index (thinned automatically when crowded).
    pub fn x_labels(mut self, labels: &'a [&'a str]) -> Self {
        self.x_labels = labels;
        self
    }

    /// Fixes the Y range to `[min, max]`; invalid or empty ranges fall back to auto.
    pub fn y_range(mut self, min: f32, max: f32) -> Self {
        self.y_range = Some((min, max));
        self
    }

    /// Forces the auto Y range to include zero (`false` by default).
    pub fn include_zero(mut self, include: bool) -> Self {
        self.include_zero = include;
        self
    }

    /// Sets the target Y tick count (`2..=20`, default `5`).
    pub fn ticks(mut self, count: usize) -> Self {
        self.ticks = count.clamp(2, 20);
        self
    }

    /// Sets the logical chart size (default `400 x 240`).
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    /// Stretches to the parent width (geometry uses last frame's width, falling back to [`LineChart::size`]).
    pub fn fill_width(mut self, fill: bool) -> Self {
        self.fill_width = fill;
        self
    }

    /// Toggles horizontal (Y tick) and vertical (X point) gridlines (default `true`, `false`).
    pub fn grid(mut self, horizontal: bool, vertical: bool) -> Self {
        self.grid = (horizontal, vertical);
        self
    }

    /// Toggles the hover crosshair (`true` by default).
    pub fn crosshair(mut self, show: bool) -> Self {
        self.crosshair = show;
        self
    }

    /// Toggles the hover tooltip (`true` by default).
    pub fn tooltip(mut self, show: bool) -> Self {
        self.tooltip = show;
        self
    }

    /// Sets a custom formatter for Y tick labels and tooltip values.
    pub fn format(mut self, f: fn(f64) -> String) -> Self {
        self.formatter = Some(f);
        self
    }

    /// Sets visual overrides.
    pub fn style(mut self, style: ChartStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets whether hover and click are tracked.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits the chart and returns its hover / click [`ChartResponse`].
    pub fn show(self, ui: &mut UiContext) -> ChartResponse {
        let id = ui.ids.id(self.id_label);
        let rs = Resolved::new(&self.style, &ui.theme);
        let (w, h) = chart_size(ui, id, self.size.0, self.size.1, self.fill_width);
        if self.enabled {
            if let Some(r) = ui.prev_rects.get(&id).copied() {
                ui.track_pointer_in(r);
            }
        }
        let series = self.series;
        let x_labels = self.x_labels;
        let n = series
            .iter()
            .map(|s| s.values.len())
            .max()
            .unwrap_or(0)
            .max(x_labels.len());
        let scale = AxisScale::new(
            finite_bounds(series),
            self.y_range,
            self.include_zero,
            self.ticks,
        );
        let formatter = self.formatter;
        let tick_fmt = |t: f64| formatter.map_or_else(|| format_tick(t, scale.decimals), |f| f(t));
        let value_fmt = |v: f64| formatter.map_or_else(|| format_value(v), |f| f(v));
        let tick_text: Vec<String> = scale.ticks.iter().map(|&t| tick_fmt(t)).collect();

        let lh = rs.line_h();
        let legend_h = rs.legend_h(series);
        let gutter = tick_text
            .iter()
            .map(|t| est_text_w(t, rs.fs))
            .fold(0.0, f32::max)
            + 8.0;
        let xlab_h = if x_labels.is_empty() {
            lh * 0.5
        } else {
            lh + 4.0
        };
        let right_room = x_labels
            .last()
            .map_or(4.0, |l| (est_text_w(l, rs.fs) * 0.5).min(w * 0.15).max(4.0));
        let top_room = lh * 0.5;
        let plot = Rect::new(
            rs.pad + gutter,
            rs.pad + legend_h + top_room,
            (w - rs.pad * 2.0 - gutter - right_room).max(1.0),
            (h - rs.pad * 2.0 - legend_h - xlab_h - top_room).max(1.0),
        );
        let x_at = |i: usize| point_x(i, n, plot.x, plot.w);
        let y_at = |v: f64| plot.y + plot.h * (1.0 - scale.norm(v));
        let bottom = plot.y + plot.h;

        let enabled = self.enabled && ui.is_scope_enabled();
        // One hit node covers the plot; the point index comes from the pointer, so cost stays
        // independent of the sample count.
        let plot_hit = derive_id(ui, id, 0, "__chart_plot__");
        let local = local_pointer(ui, id);
        let index_of = |target: Option<WidgetId>| {
            let [lx, _] = local?;
            (enabled && n > 0 && target == Some(plot_hit))
                .then(|| point_index(lx, n, plot.x, plot.w))
        };
        let hovered_idx = index_of(ui.hovered_id);
        let clicked_idx = index_of(ui.clicked_id);
        let local_py = ui
            .pointer_pos
            .zip(ui.prev_rects.get(&id).copied())
            .map(|([_, py], r)| py - r.y);
        let nearest = |i: usize| -> Option<usize> {
            series
                .iter()
                .enumerate()
                .filter_map(|(s, ser)| {
                    let v = *ser.values.get(i)?;
                    v.is_finite().then(|| {
                        (
                            s,
                            local_py.map_or(0.0, |py| (y_at(f64::from(v)) - py).abs()),
                        )
                    })
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(s, _)| s)
        };
        let hovered = hovered_idx.and_then(|i| nearest(i).map(|s| (s, i)));
        let clicked = clicked_idx.and_then(|i| nearest(i).map(|s| (s, i)));
        let hovered_value = hovered.and_then(|(s, i)| series[s].values.get(i).copied());

        let mut grid = Vec::new();
        if self.grid.0 {
            for &t in &scale.ticks {
                let y = y_at(t);
                grid.push(seg([plot.x, y], [plot.x + plot.w, y], 1.0, rs.grid));
            }
        }
        let spacing = if n > 1 {
            plot.w / (n - 1) as f32
        } else {
            plot.w
        };
        let max_label_w = x_labels
            .iter()
            .map(|l| est_text_w(l, rs.fs))
            .fold(0.0, f32::max);
        let stride = label_stride(max_label_w, spacing);
        if self.grid.1 && n > 1 {
            for i in (0..n).step_by(label_stride(0.0, spacing).max(stride)) {
                let x = x_at(i);
                grid.push(seg([x, plot.y], [x, bottom], 1.0, rs.grid));
            }
        }
        grid.push(seg(
            [plot.x, bottom],
            [plot.x + plot.w, bottom],
            1.0,
            rs.axis,
        ));

        let mut lines = Vec::new();
        for (s_idx, s) in series.iter().enumerate() {
            let color = rs.series_color(s, s_idx);
            for (i, pair) in s.values.windows(2).enumerate() {
                let (a, b) = (pair[0], pair[1]);
                if !(a.is_finite() && b.is_finite()) {
                    continue;
                }
                let p0 = [x_at(i), y_at(f64::from(a))];
                let p1 = [x_at(i + 1), y_at(f64::from(b))];
                if let Some((q0, q1)) = clip_seg_y(p0, p1, plot.y, bottom) {
                    lines.push(seg(q0, q1, rs.line_w, color));
                }
            }
        }
        if let Some(i) = hovered_idx.filter(|_| self.crosshair) {
            let x = x_at(i);
            lines.push(seg([x, plot.y], [x, bottom], 1.0, rs.crosshair));
        }

        let all_markers = rs.point_r > 0.0 && spacing >= rs.point_r * 4.0;
        let iso_r = if rs.point_r > 0.0 {
            rs.point_r
        } else {
            rs.line_w * 1.5
        };
        let in_plot = |y: f32| y >= plot.y - 0.5 && y <= bottom + 0.5;
        let fin_at = |vals: &[f32], i: usize| vals.get(i).is_some_and(|v| v.is_finite());

        let summary = format!("Line chart, {} series, {} points", series.len(), n);
        let label = self.id_label;
        let b = ui.container_with_id(AxisKind::ZStack, label, id, |ui| {
            let mut ids = ChildIds(0);
            place_segments(ui, &mut ids, w, h, grid);
            place_segments(ui, &mut ids, w, h, lines);
            for (s_idx, s) in series.iter().enumerate() {
                let color = rs.series_color(s, s_idx);
                for (i, &v) in s.values.iter().enumerate() {
                    if !v.is_finite() {
                        continue;
                    }
                    let isolated = !(i > 0 && fin_at(s.values, i - 1)) && !fin_at(s.values, i + 1);
                    let c = [x_at(i), y_at(f64::from(v))];
                    if hovered_idx == Some(i) {
                        if in_plot(c[1]) {
                            let r = (rs.point_r + 2.0).max(4.0);
                            place_dot(ui, &mut ids, c, r, color, Some((2.0, rs.bg)));
                        }
                    } else if (all_markers || isolated) && in_plot(c[1]) {
                        place_dot(
                            ui,
                            &mut ids,
                            c,
                            if isolated { iso_r } else { rs.point_r },
                            color,
                            None,
                        );
                    }
                }
            }
            for (t, text) in scale.ticks.iter().zip(&tick_text) {
                let r = Rect::new(rs.pad, y_at(*t) - lh * 0.5, (gutter - 6.0).max(1.0), lh);
                place_label(ui, text, r, TextAlign::Right, &rs);
            }
            let slot_w = (spacing * stride as f32)
                .max(max_label_w)
                .min(plot.w.max(1.0));
            for i in (0..n).step_by(stride) {
                if let Some(text) = x_labels.get(i) {
                    let r = Rect::new(x_at(i) - slot_w * 0.5, bottom + 4.0, slot_w, lh);
                    place_label(ui, text, r, TextAlign::Center, &rs);
                }
            }
            if legend_h > 0.0 {
                place_legend(ui, series, &rs, rs.pad, rs.pad, w - rs.pad * 2.0);
            }
            let value =
                hovered_idx.map_or_else(String::new, |i| values_summary(series, i, &value_fmt));
            place_hit(ui, plot_hit, plot, String::from("plot"), value, enabled);
        });
        let ui = finish_frame(b, &rs, (w, h), self.fill_width, summary);

        if let Some(i) = hovered_idx.filter(|_| self.tooltip && hovered.is_some()) {
            let title = x_labels
                .get(i)
                .map_or_else(|| i.to_string(), |l| String::from(*l));
            let rows: Vec<TipRow> = series
                .iter()
                .enumerate()
                .filter_map(|(s, ser)| {
                    let v = ser.values.get(i).copied().filter(|v| v.is_finite())?;
                    Some((
                        rs.series_color(ser, s),
                        series_line(ser.name, value_fmt(f64::from(v))),
                        hovered.is_some_and(|(hs, _)| hs == s) && series.len() > 1,
                    ))
                })
                .collect();
            let tip_id = derive_id(ui, id, 0, "__chart_tip__");
            emit_tooltip(ui, tip_id, &rs, &title, &rows);
        }

        ChartResponse {
            hovered,
            hovered_value,
            clicked,
        }
    }
}
// BarChart
/// Configure-before-build grouped bar chart (vertical or horizontal) with category labels,
/// a zero-including value axis with nice ticks, a legend, and hover highlight with a tooltip.
pub struct BarChart<'a> {
    id_label: &'a str,
    categories: &'a [&'a str],
    series: &'a [ChartSeries<'a>],
    horizontal: bool,
    value_range: Option<(f32, f32)>,
    ticks: usize,
    size: (f32, f32),
    fill_width: bool,
    grid: bool,
    tooltip: bool,
    formatter: Option<fn(f64) -> String>,
    style: ChartStyle,
    enabled: bool,
}

/// Bar geometry along the category axis for group `i`, series `j`: `(start, width)`.
struct BarSlots {
    start: f32,
    slot: f32,
    group_gap: f32,
    bar: f32,
    gap: f32,
    count: usize,
}

impl BarSlots {
    fn new(start: f32, len: f32, categories: usize, series: usize, rs: &Resolved) -> Self {
        let count = series.max(1);
        let slot = len / categories.max(1) as f32;
        let group_gap = rs.group_gap.unwrap_or(slot * 0.25).clamp(0.0, slot * 0.9);
        let inner = (slot - group_gap).max(0.0);
        let gap = if count > 1 {
            rs.bar_gap.min(inner / count as f32 * 0.5)
        } else {
            0.0
        };
        let bar = ((inner - gap * (count - 1) as f32) / count as f32).max(0.5);
        Self {
            start,
            slot,
            group_gap,
            bar,
            gap,
            count,
        }
    }

    fn bar(&self, i: usize, j: usize) -> (f32, f32) {
        let x = self.start
            + self.slot * i as f32
            + self.group_gap * 0.5
            + (self.bar + self.gap) * j as f32;
        (x, self.bar)
    }

    fn hit(&self, i: usize, j: usize) -> (f32, f32) {
        let w = self.slot / self.count as f32;
        (self.start + self.slot * i as f32 + w * j as f32, w)
    }
}

impl<'a> BarChart<'a> {
    /// Creates a `400 x 240` vertical bar chart; `series[j].values[i]` is bar `j` of category `i`.
    pub fn new(
        id_label: &'a str,
        categories: &'a [&'a str],
        series: &'a [ChartSeries<'a>],
    ) -> Self {
        Self {
            id_label,
            categories,
            series,
            horizontal: false,
            value_range: None,
            ticks: 5,
            size: (400.0, 240.0),
            fill_width: false,
            grid: true,
            tooltip: true,
            formatter: None,
            style: ChartStyle::default(),
            enabled: true,
        }
    }

    /// Lays bars out horizontally with categories down the left edge (`false` by default).
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    /// Fixes the value range to `[min, max]`; invalid ranges fall back to auto (which includes zero).
    pub fn value_range(mut self, min: f32, max: f32) -> Self {
        self.value_range = Some((min, max));
        self
    }

    /// Sets the target value tick count (`2..=20`, default `5`).
    pub fn ticks(mut self, count: usize) -> Self {
        self.ticks = count.clamp(2, 20);
        self
    }

    /// Sets the logical chart size (default `400 x 240`).
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = (width, height);
        self
    }

    /// Stretches to the parent width (geometry uses last frame's width, falling back to [`BarChart::size`]).
    pub fn fill_width(mut self, fill: bool) -> Self {
        self.fill_width = fill;
        self
    }

    /// Toggles value-axis gridlines (`true` by default).
    pub fn grid(mut self, show: bool) -> Self {
        self.grid = show;
        self
    }

    /// Toggles the hover tooltip (`true` by default).
    pub fn tooltip(mut self, show: bool) -> Self {
        self.tooltip = show;
        self
    }

    /// Sets a custom formatter for value tick labels and tooltip values.
    pub fn format(mut self, f: fn(f64) -> String) -> Self {
        self.formatter = Some(f);
        self
    }

    /// Sets visual overrides.
    pub fn style(mut self, style: ChartStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets whether hover and click are tracked.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits the chart and returns its hover / click [`ChartResponse`].
    pub fn show(self, ui: &mut UiContext) -> ChartResponse {
        let id = ui.ids.id(self.id_label);
        let rs = Resolved::new(&self.style, &ui.theme);
        let (w, h) = chart_size(ui, id, self.size.0, self.size.1, self.fill_width);
        if self.enabled {
            if let Some(r) = ui.prev_rects.get(&id).copied() {
                ui.track_pointer_in(r);
            }
        }
        let series = self.series;
        let categories = self.categories;
        let horizontal = self.horizontal;
        let n = series
            .iter()
            .map(|s| s.values.len())
            .max()
            .unwrap_or(0)
            .max(categories.len());
        let s_count = series.len();
        let scale = AxisScale::new(finite_bounds(series), self.value_range, true, self.ticks);
        let formatter = self.formatter;
        let tick_fmt = |t: f64| formatter.map_or_else(|| format_tick(t, scale.decimals), |f| f(t));
        let value_fmt = |v: f64| formatter.map_or_else(|| format_value(v), |f| f(v));
        let tick_text: Vec<String> = scale.ticks.iter().map(|&t| tick_fmt(t)).collect();

        let lh = rs.line_h();
        let legend_h = rs.legend_h(series);
        let max_tick_w = tick_text
            .iter()
            .map(|t| est_text_w(t, rs.fs))
            .fold(0.0, f32::max);
        let max_cat_w = categories
            .iter()
            .map(|c| est_text_w(c, rs.fs))
            .fold(0.0, f32::max);
        let plot = if horizontal {
            let gutter = if categories.is_empty() {
                4.0
            } else {
                (max_cat_w + 8.0).min(w * 0.4)
            };
            let right_room = tick_text
                .last()
                .map_or(4.0, |t| (est_text_w(t, rs.fs) * 0.5).max(4.0));
            Rect::new(
                rs.pad + gutter,
                rs.pad + legend_h,
                (w - rs.pad * 2.0 - gutter - right_room).max(1.0),
                (h - rs.pad * 2.0 - legend_h - lh - 4.0).max(1.0),
            )
        } else {
            let gutter = max_tick_w + 8.0;
            let cat_h = if categories.is_empty() {
                lh * 0.5
            } else {
                lh + 4.0
            };
            let top_room = lh * 0.5;
            Rect::new(
                rs.pad + gutter,
                rs.pad + legend_h + top_room,
                (w - rs.pad * 2.0 - gutter).max(1.0),
                (h - rs.pad * 2.0 - legend_h - cat_h - top_room).max(1.0),
            )
        };
        // Value axis maps to Y (top = hi) when vertical, X (left = lo) when horizontal.
        let va = |v: f64| {
            if horizontal {
                plot.x + plot.w * scale.norm(v)
            } else {
                plot.y + plot.h * (1.0 - scale.norm(v))
            }
        };
        let (va_min, va_max) = if horizontal {
            (plot.x, plot.x + plot.w)
        } else {
            (plot.y, plot.y + plot.h)
        };
        let slots = if horizontal {
            BarSlots::new(plot.y, plot.h, n, s_count, &rs)
        } else {
            BarSlots::new(plot.x, plot.w, n, s_count, &rs)
        };
        // Builds a local rect from category-axis `(start, len)` and value-axis `(a, b)` extents.
        let orient = |c0: f32, cl: f32, a: f32, b: f32| {
            let (lo, hi) = (a.min(b).max(va_min), a.max(b).min(va_max));
            if horizontal {
                Rect::new(lo, c0, (hi - lo).max(0.0), cl)
            } else {
                Rect::new(c0, lo, cl, (hi - lo).max(0.0))
            }
        };
        let base = va(0.0f64.clamp(scale.lo, scale.hi));

        let enabled = self.enabled && ui.is_scope_enabled();
        let plot_hit = derive_id(ui, id, 0, "__chart_plot__");
        let local = local_pointer(ui, id);
        let pick = |target: Option<WidgetId>| -> Option<(usize, usize)> {
            let [lx, ly] = local?;
            if !(enabled && s_count > 0 && target == Some(plot_hit)) {
                return None;
            }
            let c = if horizontal { ly } else { lx };
            let i = ((c - slots.start) / slots.slot).floor();
            if !(i.is_finite() && i >= 0.0 && (i as usize) < n) {
                return None;
            }
            let i = i as usize;
            (0..s_count)
                .find(|&j| {
                    let (c0, cl) = slots.hit(i, j);
                    c >= c0 && c < c0 + cl
                })
                .map(|j| (j, i))
        };
        let hovered = pick(ui.hovered_id);
        let clicked = pick(ui.clicked_id);
        let hovered_value = hovered
            .and_then(|(s, i)| series[s].values.get(i).copied())
            .filter(|v| v.is_finite());

        let mut grid = Vec::new();
        if self.grid {
            for &t in &scale.ticks {
                let p = va(t);
                grid.push(if horizontal {
                    seg([p, plot.y], [p, plot.y + plot.h], 1.0, rs.grid)
                } else {
                    seg([plot.x, p], [plot.x + plot.w, p], 1.0, rs.grid)
                });
            }
        }
        grid.push(if horizontal {
            seg([base, plot.y], [base, plot.y + plot.h], 1.0, rs.axis)
        } else {
            seg([plot.x, base], [plot.x + plot.w, base], 1.0, rs.axis)
        });

        let summary = format!("Bar chart, {} series, {} categories", s_count, n);
        let label = self.id_label;
        let b = ui.container_with_id(AxisKind::ZStack, label, id, |ui| {
            let mut ids = ChildIds(0);
            if let Some((_, hi)) = hovered {
                let r = orient(
                    slots.start + slots.slot * hi as f32,
                    slots.slot,
                    va_min,
                    va_max,
                );
                place_rect(ui, &mut ids, r, rs.hover_bg, 0.0);
            }
            place_segments(ui, &mut ids, w, h, grid);
            for (j, s) in series.iter().enumerate() {
                let color = rs.series_color(s, j);
                for (i, &v) in s.values.iter().enumerate() {
                    if !v.is_finite() || v == 0.0 {
                        continue;
                    }
                    let (c0, cl) = slots.bar(i, j);
                    let mut end = va(f64::from(v));
                    if (end - base).abs() < 1.0 {
                        // Keep tiny non-zero bars visible: 1px away from the baseline toward the value.
                        end = base + if (v > 0.0) == horizontal { 1.0 } else { -1.0 };
                    }
                    let fill = if hovered == Some((j, i)) {
                        rs.highlight(color)
                    } else {
                        color
                    };
                    place_rect(ui, &mut ids, orient(c0, cl, base, end), fill, rs.bar_radius);
                }
            }
            for (t, text) in scale.ticks.iter().zip(&tick_text) {
                let p = va(*t);
                let r = if horizontal {
                    let lw = est_text_w(text, rs.fs) + 8.0;
                    Rect::new(p - lw * 0.5, plot.y + plot.h + 4.0, lw, lh)
                } else {
                    Rect::new(rs.pad, p - lh * 0.5, (max_tick_w + 2.0).max(1.0), lh)
                };
                let align = if horizontal {
                    TextAlign::Center
                } else {
                    TextAlign::Right
                };
                place_label(ui, text, r, align, &rs);
            }
            let stride = if horizontal {
                label_stride(lh - 8.0, slots.slot)
            } else {
                label_stride(max_cat_w, slots.slot)
            };
            for (i, text) in categories.iter().enumerate().step_by(stride) {
                let c0 = slots.start + slots.slot * i as f32;
                let r = if horizontal {
                    Rect::new(
                        rs.pad,
                        c0 + (slots.slot - lh) * 0.5,
                        (plot.x - rs.pad - 6.0).max(1.0),
                        lh,
                    )
                } else {
                    let sw = (slots.slot * stride as f32).min(plot.w);
                    Rect::new(c0 + (slots.slot - sw) * 0.5, plot.y + plot.h + 4.0, sw, lh)
                };
                let align = if horizontal {
                    TextAlign::Right
                } else {
                    TextAlign::Center
                };
                place_label(ui, text, r, align, &rs);
            }
            if legend_h > 0.0 {
                place_legend(ui, series, &rs, rs.pad, rs.pad, w - rs.pad * 2.0);
            }
            let value = hovered
                .and_then(|(j, i)| {
                    let v = series[j].values.get(i).filter(|v| v.is_finite())?;
                    Some(series_line(series[j].name, value_fmt(f64::from(*v))))
                })
                .unwrap_or_default();
            place_hit(ui, plot_hit, plot, String::from("plot"), value, enabled);
        });
        let ui = finish_frame(b, &rs, (w, h), self.fill_width, summary);

        if let Some((hs, hi)) = hovered.filter(|_| self.tooltip && hovered_value.is_some()) {
            let title = categories
                .get(hi)
                .map_or_else(|| hi.to_string(), |c| String::from(*c));
            let rows: Vec<TipRow> = series
                .iter()
                .enumerate()
                .filter_map(|(s, ser)| {
                    let v = ser.values.get(hi).copied().filter(|v| v.is_finite())?;
                    Some((
                        rs.series_color(ser, s),
                        series_line(ser.name, value_fmt(f64::from(v))),
                        s == hs && s_count > 1,
                    ))
                })
                .collect();
            let tip_id = derive_id(ui, id, 0, "__chart_tip__");
            emit_tooltip(ui, tip_id, &rs, &title, &rows);
        }

        ChartResponse {
            hovered,
            hovered_value,
            clicked,
        }
    }
}

impl Widget for LineChart<'_> {
    type Response<'u> = ChartResponse;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        LineChart::show(self, ui)
    }
}

impl Widget for BarChart<'_> {
    type Response<'u> = ChartResponse;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        BarChart::show(self, ui)
    }
}

impl UiContext {
    /// Shorthand for [`LineChart::new`] with default options.
    pub fn line_chart(&mut self, id_label: &str, series: &[ChartSeries<'_>]) -> ChartResponse {
        LineChart::new(id_label, series).show(self)
    }

    /// Shorthand for [`BarChart::new`] with default options.
    pub fn bar_chart(
        &mut self,
        id_label: &str,
        categories: &[&str],
        series: &[ChartSeries<'_>],
    ) -> ChartResponse {
        BarChart::new(id_label, categories, series).show(self)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        clip_seg_y, format_tick, format_value, point_index, AxisScale, BarChart, ChartSeries,
        ChartStyle, LineChart, Resolved,
    };
    use crate::ui::context::UiContext;
    use crate::ui::draw::{DrawCmd, Role};
    use crate::ui::types::{Color, Rect, Theme};

    const RED: Color = Color::from_hex(0xFF0000);
    const BLUE: Color = Color::from_hex(0x0000FF);

    fn assert_finite_cmds(ui: &UiContext) {
        let ok =
            |r: &Rect| r.x.is_finite() && r.y.is_finite() && r.w.is_finite() && r.h.is_finite();
        for cmd in ui.draw_list().all_commands() {
            match cmd {
                DrawCmd::Rect { rect, radius, .. } => {
                    assert!(ok(rect) && radius.is_finite(), "non-finite rect {rect:?}");
                }
                DrawCmd::Text { rect, .. } => assert!(ok(rect), "non-finite text {rect:?}"),
                DrawCmd::Segments { rect, segments, .. } => {
                    assert!(ok(rect));
                    for s in segments {
                        assert!(
                            s.p0.iter().chain(&s.p1).all(|v| v.is_finite()) && s.width.is_finite(),
                            "non-finite segment {s:?}"
                        );
                    }
                }
                _ => {}
            }
        }
    }

    fn plot_rect(ui: &UiContext) -> Rect {
        ui.semantics()
            .iter()
            .find(|n| n.role == Role::Container && n.label == "plot")
            .expect("plot hit node")
            .bounds
    }

    fn rects_of(ui: &UiContext, c: Color) -> Vec<Rect> {
        ui.draw_list()
            .base_cmds
            .iter()
            .filter_map(|cmd| match cmd {
                DrawCmd::Rect { rect, bg, .. } if *bg == c => Some(*rect),
                _ => None,
            })
            .collect()
    }

    fn tooltip_texts(ui: &UiContext) -> Vec<String> {
        ui.draw_list()
            .overlay_cmds
            .iter()
            .filter_map(|c| match c {
                DrawCmd::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn auto_range_nice_ticks() {
        let s = AxisScale::new(Some((0.3, 9.7)), None, false, 5);
        assert_eq!((s.lo, s.hi, s.step), (0.0, 10.0, 2.0));
        assert_eq!(s.ticks, vec![0.0, 2.0, 4.0, 6.0, 8.0, 10.0]);
        assert_eq!(s.decimals, 0);

        let s = AxisScale::new(Some((-3.2, 7.1)), None, false, 5);
        assert_eq!((s.lo, s.hi, s.step), (-5.0, 7.5, 2.5));
        assert_eq!(s.decimals, 1);
        assert_eq!(format_tick(s.ticks[1], s.decimals), "-2.5");
        assert_eq!(format_tick(-0.0, 1), "0.0");

        let s = AxisScale::new(Some((5.0, 9.0)), None, true, 5);
        assert_eq!(s.lo, 0.0, "include_zero extends the auto range");

        let s = AxisScale::new(Some((0.0, 1.0)), Some((100.0, 0.0)), false, 4);
        assert_eq!(
            (s.lo, s.hi),
            (0.0, 100.0),
            "explicit range is sorted and kept verbatim"
        );
        assert_eq!(s.ticks, vec![0.0, 25.0, 50.0, 75.0, 100.0]);
        let s = AxisScale::new(Some((2.0, 4.0)), Some((5.0, 5.0)), false, 4);
        assert!(
            s.lo <= 2.0 && s.hi >= 4.0,
            "empty explicit range falls back to auto"
        );

        let s = AxisScale::new(Some((0.001, 0.0093)), None, false, 5);
        assert!((s.step - 0.002).abs() < 1e-12);
        assert_eq!(format_tick(s.ticks[1], s.decimals), "0.002");

        assert_eq!(format_tick(25_000.0, 0), "25k");
        assert_eq!(format_tick(1_500_000.0, 0), "1.5M");
        assert_eq!(format_value(1.23456), "1.235");
        assert_eq!(format_value(-0.0001), "0");
        assert_eq!(format_value(f64::from(0.1f32)), "0.1");
    }

    #[test]
    fn degenerate_ranges_are_safe() {
        for (bounds, zero) in [
            (None, false),
            (None, true),
            (Some((3.0, 3.0)), false),
            (Some((0.0, 0.0)), false),
            (Some((0.0, 0.0)), true),
            (Some((-2.0, -2.0)), true),
            (Some((f64::from(f32::MIN), f64::from(f32::MAX))), false),
            (Some((1e-30, 1e-30)), false),
        ] {
            let s = AxisScale::new(bounds, None, zero, 5);
            assert!(
                s.lo.is_finite() && s.hi.is_finite() && s.hi > s.lo,
                "{bounds:?}"
            );
            assert!(s.step.is_finite() && s.step > 0.0, "{bounds:?}");
            assert!(
                !s.ticks.is_empty() && s.ticks.len() <= super::MAX_TICKS,
                "{bounds:?}"
            );
            assert!(s
                .ticks
                .iter()
                .all(|t| *t >= s.lo - s.step && *t <= s.hi + s.step));
            if let Some((v, _)) = bounds {
                assert!(s.lo <= v && s.hi >= v, "{bounds:?} covers data");
            }
            assert!(s.norm(f64::NAN) == 0.0 && s.norm(1e300).is_finite());
        }
        let s = AxisScale::new(None, Some((f32::NAN, 1.0)), false, 5);
        assert_eq!((s.lo, s.hi), (0.0, 1.0));

        assert_eq!(
            clip_seg_y([0.0, -10.0], [10.0, 10.0], 0.0, 20.0),
            Some(([5.0, 0.0], [10.0, 10.0]))
        );
        assert_eq!(clip_seg_y([0.0, -10.0], [10.0, -5.0], 0.0, 20.0), None);
        assert_eq!(point_index(70.0, 1, 10.0, 100.0), 0);
        assert_eq!(point_index(24.0, 3, 0.0, 100.0), 0);
        assert_eq!(point_index(26.0, 3, 0.0, 100.0), 1);
        assert_eq!(point_index(500.0, 3, 0.0, 100.0), 2);
        assert_eq!(point_index(-5.0, 3, 0.0, 100.0), 0);
    }

    #[test]
    fn empty_single_point_and_nan_charts_render_finite() {
        let nan = [
            f32::NAN,
            f32::INFINITY,
            1.0,
            f32::NAN,
            f32::NEG_INFINITY,
            2.0,
            3.0,
        ];
        let single = [42.0f32];
        let flat = [5.0f32, 5.0, 5.0];
        let empty: [f32; 0] = [];
        let all_nan = [f32::NAN, f32::NAN];
        let sets: [&[ChartSeries<'_>]; 5] = [
            &[],
            &[ChartSeries::new("one", &single)],
            &[
                ChartSeries::new("gaps", &nan),
                ChartSeries::new("flat", &flat),
            ],
            &[ChartSeries::new("empty", &empty)],
            &[ChartSeries::new("nan", &all_nan)],
        ];
        let mut ui = UiContext::new();
        for series in sets {
            for size in [(400.0, 240.0), (0.0, 0.0), (f32::NAN, 30.0)] {
                ui.begin_frame(800.0, 600.0, 1.0);
                let r = ui.add(LineChart::new("line", series).size(size.0, size.1));
                ui.add(BarChart::new("bar", &["a", "b"], series).size(size.0, size.1));
                ui.add(
                    BarChart::new("hbar", &[], series)
                        .horizontal(true)
                        .size(size.0, size.1),
                );
                ui.end_frame();
                assert_eq!(r.hovered, None);
                assert_finite_cmds(&ui);
            }
        }
        // A single finite point (and an isolated point between gaps) still gets a visible marker.
        ui.begin_frame(800.0, 600.0, 1.0);
        ui.add(LineChart::new(
            "solo",
            &[ChartSeries::new("s", &single).color(RED)],
        ));
        ui.end_frame();
        assert!(ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Rect { bg, .. } if *bg == RED)));
    }

    #[test]
    fn line_chart_emits_polylines_grid_and_labels() {
        let a = [1.0f32, 4.0, 2.0, 8.0];
        let b = [0.0f32, f32::NAN, 3.0, 5.0];
        let series = [
            ChartSeries::new("A", &a).color(RED),
            ChartSeries::new("B", &b).color(BLUE),
        ];
        let mut ui = UiContext::new();
        ui.begin_frame(800.0, 600.0, 1.0);
        ui.add(LineChart::new("lc", &series).x_labels(&["Q1", "Q2", "Q3", "Q4"]));
        ui.end_frame();
        let segs: Vec<_> = ui
            .draw_list()
            .base_cmds
            .iter()
            .filter_map(|c| match c {
                DrawCmd::Segments {
                    segments,
                    normalized: false,
                    ..
                } => Some(segments.clone()),
                _ => None,
            })
            .flatten()
            .collect();
        assert_eq!(segs.iter().filter(|s| s.color == RED).count(), 3);
        assert_eq!(
            segs.iter().filter(|s| s.color == BLUE).count(),
            1,
            "NaN breaks the line"
        );
        let theme = Theme::default();
        assert!(
            segs.iter().filter(|s| s.color == theme.border).count() >= 3,
            "gridlines"
        );
        let texts: Vec<&str> = ui
            .draw_list()
            .base_cmds
            .iter()
            .filter_map(|c| match c {
                DrawCmd::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        for t in ["0", "8", "Q1", "Q4", "A", "B"] {
            assert!(texts.contains(&t), "missing label {t:?} in {texts:?}");
        }
    }

    #[test]
    fn line_chart_hover_detects_index_and_nearest_series() {
        let hi = [10.0f32, 10.0, 10.0, 10.0, 10.0];
        let lo = [0.0f32, 0.0, 0.0, 0.0, 0.0];
        let series = [ChartSeries::new("Hi", &hi), ChartSeries::new("Lo", &lo)];
        let labels = ["Mon", "Tue", "Wed", "Thu", "Fri"];
        let mut ui = UiContext::new();
        let run = |ui: &mut UiContext| {
            ui.begin_frame(800.0, 600.0, 1.0);
            let r = ui.add(
                LineChart::new("week", &series)
                    .x_labels(&labels)
                    .y_range(0.0, 10.0),
            );
            ui.end_frame();
            r
        };
        assert_eq!(run(&mut ui).hovered, None);
        let plot = plot_rect(&ui);
        assert!(plot.w > 0.0);
        // "Wed" is point 2 of 5: the middle of the plot; a narrow strip around it.
        let wed = Rect::new(plot.x + plot.w * 0.45, plot.y, plot.w * 0.1, plot.h);
        ui.on_pointer_move(wed.x + wed.w * 0.5, wed.y + wed.h * 0.9);
        let r = run(&mut ui);
        assert_eq!(r.hovered, Some((1, 2)));
        assert_eq!(r.hovered_value, Some(0.0));
        let r = run(&mut ui);
        assert_eq!(r.hovered, Some((1, 2)));
        let tips = tooltip_texts(&ui);
        assert!(
            tips.iter().any(|t| t == "Wed") && tips.iter().any(|t| t == "Lo: 0"),
            "{tips:?}"
        );
        assert!(ui.semantics().iter().any(|n| n.role == Role::Tooltip));

        ui.on_pointer_move(wed.x + wed.w * 0.5, wed.y + wed.h * 0.1);
        assert_eq!(
            run(&mut ui).hovered,
            Some((0, 2)),
            "nearest series follows pointer y"
        );

        ui.on_pointer_move(799.0, 599.0);
        assert_eq!(run(&mut ui).hovered, None);
        run(&mut ui);
        assert!(!ui.semantics().iter().any(|n| n.role == Role::Tooltip));
    }

    #[test]
    fn bar_chart_emits_bars_and_hover_highlights() {
        let a = [3.0f32, 0.0, -2.0];
        let b = [5.0f32, f32::NAN, 7.0];
        let series = [
            ChartSeries::new("A", &a).color(RED),
            ChartSeries::new("B", &b).color(BLUE),
        ];
        let cats = ["x", "y", "z"];
        for horizontal in [false, true] {
            let mut ui = UiContext::new();
            let run = |ui: &mut UiContext| {
                ui.begin_frame(800.0, 600.0, 1.0);
                let r = ui.add(
                    BarChart::new("bars", &cats, &series)
                        .horizontal(horizontal)
                        .style(ChartStyle::new().show_legend(false)),
                );
                ui.end_frame();
                r
            };
            run(&mut ui);
            let count = |ui: &UiContext, c: Color| {
                ui.draw_list()
                    .base_cmds
                    .iter()
                    .filter(|cmd| matches!(cmd, DrawCmd::Rect { bg, .. } if *bg == c))
                    .count()
            };
            assert_eq!(count(&ui, RED), 2, "zero values are skipped");
            assert_eq!(count(&ui, BLUE), 2, "NaN values are skipped");
            // Negative bars extend away from the zero baseline.
            let red_rects: Vec<Rect> = ui
                .draw_list()
                .base_cmds
                .iter()
                .filter_map(|c| match c {
                    DrawCmd::Rect { rect, bg, .. } if *bg == RED => Some(*rect),
                    _ => None,
                })
                .collect();
            if horizontal {
                assert!(red_rects[1].x < red_rects[0].x);
            } else {
                assert!(red_rects[1].y > red_rects[0].y);
            }

            let target = *rects_of(&ui, BLUE).last().expect("B: 7 bar");
            ui.on_pointer_move(target.x + target.w * 0.5, target.y + target.h * 0.5);
            let r = run(&mut ui);
            assert_eq!(r.hovered, Some((1, 2)), "horizontal={horizontal}");
            assert_eq!(r.hovered_value, Some(7.0));
            let rs = Resolved::new(&ChartStyle::default(), &Theme::default());
            assert_eq!(count(&ui, BLUE), 1);
            assert_eq!(
                count(&ui, rs.highlight(BLUE)),
                1,
                "hovered bar is highlighted"
            );
            let tips = tooltip_texts(&ui);
            assert!(
                tips.iter().any(|t| t == "z") && tips.iter().any(|t| t == "B: 7"),
                "{tips:?}"
            );

            let nan_slot = rects_of(&ui, RED)[0];
            ui.on_pointer_move(nan_slot.x + 1.0, nan_slot.y + 1.0);
            assert_eq!(run(&mut ui).hovered, Some((0, 0)));
        }
    }

    #[test]
    fn style_overrides_apply() {
        let v = [1.0f32, 2.0];
        let series = [ChartSeries::new("v", &v)];
        let bg = Color::from_hex(0x101010);
        let mut ui = UiContext::new();
        ui.begin_frame(800.0, 600.0, 1.0);
        ui.add(
            BarChart::new("styled", &["a", "b"], &series)
                .style(ChartStyle::new().bg(bg).palette(&[RED]).border(0.0, BLUE)),
        );
        ui.end_frame();
        let cmds = &ui.draw_list().base_cmds;
        assert!(cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Rect { bg: b, border_width, .. } if *b == bg && *border_width == 0.0)));
        assert_eq!(
            cmds.iter()
                .filter(|c| matches!(c, DrawCmd::Rect { bg, .. } if *bg == RED))
                .count(),
            2
        );
    }

    #[test]
    fn line_chart_tooltip_redraws_on_moves_within_one_strip() {
        let mut ui = UiContext::new();
        let data = [1.0_f32, 4.0];
        let series = [ChartSeries::new("A", &data)];
        let frame = |ui: &mut UiContext| {
            ui.begin_frame(400.0, 300.0, 1.0);
            let _ = LineChart::new("tip_chart", &series)
                .size(300.0, 200.0)
                .show(ui);
            ui.end_frame();
        };
        frame(&mut ui);
        frame(&mut ui);
        let chart = ui
            .semantics()
            .iter()
            .find(|n| n.label == "tip_chart")
            .map(|n| n.bounds)
            .or_else(|| {
                ui.prev_rects
                    .values()
                    .copied()
                    .find(|r| r.w >= 299.0 && r.h >= 199.0)
            })
            .expect("chart rect");
        let (x, y) = (chart.x + 20.0, chart.y + chart.h * 0.5);
        ui.on_pointer_move(x, y);
        frame(&mut ui);
        assert!(
            ui.on_pointer_move(x, y + 10.0),
            "a pointer move inside a tooltip chart must request a redraw"
        );
    }

    #[test]
    fn fill_width_chart_requests_followup_frame_after_resize() {
        let v = [1.0f32, 2.0, 3.0];
        let series = [ChartSeries::new("v", &v)];
        let mut ui = UiContext::new();
        let run = |ui: &mut UiContext, w: f32| {
            ui.begin_frame(800.0, 600.0, 1.0);
            ui.col(|ui| {
                let _ = LineChart::new("fw", &series).fill_width(true).show(ui);
            })
            .w(w);
            ui.end_frame();
        };
        run(&mut ui, 300.0);
        run(&mut ui, 300.0);
        let _ = ui.take_dirty();
        run(&mut ui, 300.0);
        assert!(!ui.take_dirty(), "stable width must not keep redrawing");
        run(&mut ui, 500.0);
        assert!(
            ui.take_dirty(),
            "a width change must schedule a follow-up frame"
        );
        run(&mut ui, 500.0);
        assert!(!ui.take_dirty());
    }
}
