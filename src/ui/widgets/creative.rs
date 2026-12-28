//! Creative and audio-style controls: the rotary [`Knob`] and the 2D [`XyPad`].
//!
//! Both are configure-before-build widgets that inherit colors from the active [`Theme`] and accept
//! per-field overrides through [`KnobStyle`] / [`XyPadStyle`].

use super::*;
use crate::sys::id::WidgetId;
use crate::ui::context::Widget;

/// Start angle of the knob sweep in degrees (screen space, `y` down: bottom-left).
const KNOB_START_DEG: f32 = 135.0;
/// Total knob sweep in degrees (`135` -> `405`, passing through the top at `270`).
const KNOB_SWEEP_DEG: f32 = 270.0;
/// Pointer-drag multiplier applied while `Shift` is held.
const FINE_FACTOR: f32 = 0.2;
/// Maximum arc angle covered by a single stroke segment.
const ARC_SEG_DEG: f32 = 7.5;

fn ordered(range: &RangeInclusive<f32>) -> (f32, f32) {
    let (a, b) = (*range.start(), *range.end());
    let (a, b) = (
        if a.is_finite() { a } else { 0.0 },
        if b.is_finite() { b } else { 1.0 },
    );
    (a.min(b), a.max(b))
}

fn snap(val: f32, min_v: f32, max_v: f32, step: Option<f32>) -> f32 {
    let clamped = if val.is_finite() {
        val.clamp(min_v, max_v)
    } else {
        min_v
    };
    match step {
        Some(s) if s.is_finite() && s > 0.0 => {
            let k = ((clamped - min_v) / s).round();
            (min_v + k * s).clamp(min_v, max_v)
        }
        _ => clamped,
    }
}

/// Writes `next` into `slot` and returns `true` when it differs from the current value.
fn assign(slot: &mut f32, next: f32) -> bool {
    if (next - *slot).abs() > f32::EPSILON || !slot.is_finite() {
        *slot = next;
        true
    } else {
        false
    }
}

/// Value change for a vertical knob drag of `dy_px` (up is negative and increases the value).
fn knob_drag_delta(dy_px: f32, span: f32, drag_px: f32, fine: bool) -> f32 {
    let scale = if fine { FINE_FACTOR } else { 1.0 };
    -dy_px / drag_px.max(1.0) * span * scale
}

/// Returns the `(start, end)` value-arc angles in degrees for normalized value `norm`.
///
/// Unipolar arcs grow from the sweep start; bipolar arcs grow from the top center (`270` deg).
fn knob_arc_range(norm: f32, bipolar: bool) -> (f32, f32) {
    let v = KNOB_START_DEG + norm.clamp(0.0, 1.0) * KNOB_SWEEP_DEG;
    if bipolar {
        let c = KNOB_START_DEG + KNOB_SWEEP_DEG * 0.5;
        (c.min(v), c.max(v))
    } else {
        (KNOB_START_DEG, v)
    }
}

fn polar(c: [f32; 2], r: f32, deg: f32) -> [f32; 2] {
    let a = deg.to_radians();
    [c[0] + r * a.cos(), c[1] + r * a.sin()]
}

fn push_arc(
    out: &mut Vec<StrokeSegment>,
    c: [f32; 2],
    r: f32,
    (a0, a1): (f32, f32),
    width: f32,
    color: Color,
) {
    let sweep = a1 - a0;
    if sweep.is_nan() || sweep <= 0.01 {
        return;
    }
    let n = ((sweep / ARC_SEG_DEG).ceil() as u32).clamp(1, 64);
    let n_f = n as f32;
    for i in 0..n {
        let t0 = a0 + sweep * (i as f32) / n_f;
        let t1 = a0 + sweep * ((i + 1) as f32) / n_f;
        out.push(StrokeSegment {
            p0: polar(c, r, t0),
            p1: polar(c, r, t1),
            width,
            color,
        });
    }
}

/// Emits a non-interactive local-coordinate segment leaf of `w x h` at `(x, y)` inside a ZStack.
fn segments_leaf(
    ui: &mut UiContext,
    tag: &str,
    segments: Vec<StrokeSegment>,
    w: f32,
    h: f32,
) -> usize {
    let nid = ui.ids.id(tag);
    let mut node = LayoutNode::new_leaf(nid, Role::Container, String::new());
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
    ui.extra_mut(idx).offset = Some([0.0, 0.0]);
    idx
}

/// Emits a non-interactive filled circle leaf of diameter `d` offset to `(x, y)` inside a ZStack.
fn circle_leaf(
    ui: &mut UiContext,
    tag: &str,
    d: f32,
    (x, y): (f32, f32),
    bg: Color,
    border: (f32, Color),
) {
    let nid = ui.ids.id(tag);
    let mut node = LayoutNode::new_leaf(nid, Role::Container, String::new());
    node.style.width = Some(d);
    node.style.height = Some(d);
    node.style.bg = Some(bg);
    node.style.border_width = border.0;
    node.style.border_color = border.1;
    node.style.radius = d * 0.5;
    node.intrinsic_w = d;
    node.intrinsic_h = d;
    let idx = ui.alloc_node(node, true);
    ui.extra_mut(idx).offset = Some([x, y]);
}

/// Derives a hidden child id `parent / tag` used for per-widget scratch state.
fn scratch_id(ui: &mut UiContext, parent: WidgetId, tag: &str) -> WidgetId {
    ui.ids.push_u64(parent.0);
    let id = ui.ids.id(tag);
    ui.ids.pop_id();
    id
}
// Knob
/// Visual overrides for [`Knob`]. `None` fields inherit from the active [`Theme`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KnobStyle {
    /// Outer dial diameter in logical points (defaults to `48.0`).
    pub diameter: Option<f32>,
    /// Background arc color (defaults to `theme.surface_alt`).
    pub track_color: Option<Color>,
    /// Active value arc color (defaults to `theme.primary`).
    pub fill: Option<Color>,
    /// Arc stroke width in logical points (defaults to `4.0`).
    pub arc_width: Option<f32>,
    /// Gap between the arc and the body circle (defaults to `3.0`).
    pub body_inset: Option<f32>,
    /// Body circle fill (defaults to `theme.surface`).
    pub body_bg: Option<Color>,
    /// Body circle border `(width, color)` (defaults to `(1.0, theme.border)`).
    pub body_border: Option<(f32, Color)>,
    /// Pointer needle color (defaults to `theme.text`).
    pub needle_color: Option<Color>,
    /// Pointer needle stroke width (defaults to `2.0`).
    pub needle_width: Option<f32>,
    /// Label text color (defaults to `theme.text`).
    pub label_fg: Option<Color>,
    /// Readout text color (defaults to `theme.text_muted`).
    pub readout_fg: Option<Color>,
    /// Label font size (defaults to `theme.font_size`).
    pub font_size: Option<f32>,
    /// Readout font size (defaults to `12.0`).
    pub readout_size: Option<f32>,
    /// Vertical spacing between label, dial, and readout (defaults to `4.0`).
    pub gap: Option<f32>,
}

impl KnobStyle {
    /// Creates an empty style inheriting every value from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the outer dial diameter.
    pub fn diameter(mut self, d: f32) -> Self {
        self.diameter = Some(d.max(16.0));
        self
    }

    /// Overrides the background arc color.
    pub fn track_color(mut self, color: Color) -> Self {
        self.track_color = Some(color);
        self
    }

    /// Overrides the active value arc color.
    pub fn fill(mut self, color: Color) -> Self {
        self.fill = Some(color);
        self
    }

    /// Overrides the arc stroke width.
    pub fn arc_width(mut self, width: f32) -> Self {
        self.arc_width = Some(width.max(1.0));
        self
    }

    /// Overrides the gap between the arc and the body circle.
    pub fn body_inset(mut self, inset: f32) -> Self {
        self.body_inset = Some(inset.max(0.0));
        self
    }

    /// Overrides the body circle fill.
    pub fn body_bg(mut self, color: Color) -> Self {
        self.body_bg = Some(color);
        self
    }

    /// Overrides the body circle border.
    pub fn body_border(mut self, width: f32, color: Color) -> Self {
        self.body_border = Some((width.max(0.0), color));
        self
    }

    /// Overrides the pointer needle color.
    pub fn needle_color(mut self, color: Color) -> Self {
        self.needle_color = Some(color);
        self
    }

    /// Overrides the pointer needle stroke width.
    pub fn needle_width(mut self, width: f32) -> Self {
        self.needle_width = Some(width.max(0.5));
        self
    }

    /// Overrides the label text color.
    pub fn label_fg(mut self, color: Color) -> Self {
        self.label_fg = Some(color);
        self
    }

    /// Overrides the readout text color.
    pub fn readout_fg(mut self, color: Color) -> Self {
        self.readout_fg = Some(color);
        self
    }

    /// Overrides the label font size.
    pub fn font_size(mut self, pt: f32) -> Self {
        self.font_size = Some(pt.max(1.0));
        self
    }

    /// Overrides the readout font size.
    pub fn readout_size(mut self, pt: f32) -> Self {
        self.readout_size = Some(pt.max(1.0));
        self
    }

    /// Overrides the spacing between label, dial, and readout.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap.max(0.0));
        self
    }
}

/// Configure-before-build rotary knob over `value` in `range` with a 270 degree sweep.
///
/// Drag vertically to adjust (up increases), hold `Shift` for 0.2x fine control, double-click to
/// restore [`Knob::default_value`], and use `Up`/`Right`, `Down`/`Left`, `Home`, `End` when focused.
pub struct Knob<'a> {
    label: &'a str,
    id_label: Option<&'a str>,
    value: &'a mut f32,
    range: RangeInclusive<f32>,
    step: Option<f32>,
    default_value: Option<f32>,
    formatter: Option<fn(f32) -> String>,
    bipolar: bool,
    show_label: bool,
    show_readout: bool,
    drag_px: f32,
    style: KnobStyle,
    enabled: bool,
}

impl<'a> Knob<'a> {
    /// Creates a knob over `range`; `label` is the visible caption and default id.
    pub fn new(label: &'a str, value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        Self {
            label,
            id_label: None,
            value,
            range,
            step: None,
            default_value: None,
            formatter: None,
            bipolar: false,
            show_label: true,
            show_readout: true,
            drag_px: 200.0,
            style: KnobStyle::default(),
            enabled: true,
        }
    }

    /// Overrides the widget id (defaults to the caption) so several instances can share a caption.
    pub fn id(mut self, id_label: &'a str) -> Self {
        self.id_label = Some(id_label);
        self
    }

    /// Snaps values to multiples of `step` from the range start.
    pub fn step(mut self, step: f32) -> Self {
        self.step = (step.is_finite() && step > 0.0).then_some(step);
        self
    }

    /// Sets the value restored on double-click.
    pub fn default_value(mut self, default: f32) -> Self {
        self.default_value = default.is_finite().then_some(default);
        self
    }

    /// Sets a custom readout formatter (default formats with 2 decimals).
    pub fn format(mut self, f: fn(f32) -> String) -> Self {
        self.formatter = Some(f);
        self
    }

    /// Draws the value arc from the range center instead of the range start (`false` by default).
    pub fn bipolar(mut self, bipolar: bool) -> Self {
        self.bipolar = bipolar;
        self
    }

    /// Shows or hides the caption above the dial (`true` by default).
    pub fn show_label(mut self, show: bool) -> Self {
        self.show_label = show;
        self
    }

    /// Shows or hides the formatted readout below the dial (`true` by default).
    pub fn show_readout(mut self, show: bool) -> Self {
        self.show_readout = show;
        self
    }

    /// Sets the vertical drag distance in logical points that spans the full range (default `200.0`).
    pub fn drag_sensitivity(mut self, px_per_range: f32) -> Self {
        if px_per_range.is_finite() {
            self.drag_px = px_per_range.max(8.0);
        }
        self
    }

    /// Sets visual overrides.
    pub fn style(mut self, style: KnobStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets whether this knob is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this knob into `ui` and returns its [`StyleBuilder`] (with `.changed()`).
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let (min_v, max_v) = ordered(&self.range);
        let span = (max_v - min_v).max(1e-6);

        let id = ui.ids.id(self.id_label.unwrap_or(self.label));
        let _ = ui.ids.register_interactive(id);
        let acc_id = scratch_id(ui, id, "__knob_drag_acc__");
        let effective_enabled = self.enabled && ui.is_scope_enabled();
        let live = effective_enabled && !ui.prev_disabled_ids.contains(&id);

        let mut changed = false;
        let clamped = snap(*self.value, min_v, max_v, None);
        changed |= assign(self.value, clamped);

        if live && ui.double_clicked_id == Some(id) {
            ui.drag_accum.remove(&acc_id);
            if let Some(def) = self.default_value {
                changed |= assign(self.value, snap(def, min_v, max_v, self.step));
            }
        } else if live && ui.pressed_id == Some(id) {
            // Keeps the unsnapped drag position so sub-step pointer deltas accumulate instead of
            // snapping back every frame.
            let acc = if ui.just_pressed_id == Some(id) {
                None
            } else {
                ui.drag_accum.get(&acc_id).copied()
            }
            .unwrap_or(*self.value);
            let delta = knob_drag_delta(
                ui.frame_pointer_delta[1],
                span,
                self.drag_px,
                ui.last_modifiers.shift,
            );
            let acc = (acc + delta).clamp(min_v, max_v);
            ui.drag_accum.insert(acc_id, acc);
            ui.touch_state(acc_id);
            changed |= assign(self.value, snap(acc, min_v, max_v, self.step));
        } else {
            ui.drag_accum.remove(&acc_id);
            if live && ui.focused_id == Some(id) {
                let key_step = match self.step {
                    Some(s) => s,
                    None if ui.last_modifiers.shift => span * 0.01 * FINE_FACTOR,
                    None => span * 0.01,
                };
                let next = match ui.last_key_pressed {
                    Some(Key::Up | Key::Right) => Some(*self.value + key_step),
                    Some(Key::Down | Key::Left) => Some(*self.value - key_step),
                    Some(Key::Home) => Some(min_v),
                    Some(Key::End) => Some(max_v),
                    _ => None,
                };
                if let Some(n) = next {
                    changed |= assign(self.value, snap(n, min_v, max_v, self.step));
                }
            }
        }

        let norm = ((*self.value - min_v) / span).clamp(0.0, 1.0);
        let theme = ui.theme;
        let st = &self.style;
        let muted = theme.text_muted;
        let d = st.diameter.unwrap_or(48.0).max(16.0);
        let arc_w = st.arc_width.unwrap_or(4.0).clamp(1.0, d * 0.25);
        let r_arc = (d * 0.5 - arc_w * 0.5 - 1.0).max(1.0);
        let body_r = (r_arc - arc_w * 0.5 - st.body_inset.unwrap_or(3.0)).max(3.0);
        let fill = if effective_enabled {
            st.fill.unwrap_or(theme.primary)
        } else {
            muted
        };
        let needle_col = if effective_enabled {
            st.needle_color.unwrap_or(theme.text)
        } else {
            muted
        };
        let track_col = st.track_color.unwrap_or(theme.surface_alt);
        let body_bg = st.body_bg.unwrap_or(theme.surface);
        let focused = live && ui.focused_id == Some(id);
        let (bw, bcol) = st.body_border.unwrap_or((1.0, theme.border));
        let body_border = if focused {
            (bw.max(2.0), theme.focus_ring)
        } else {
            (bw, bcol)
        };
        let needle_w = st.needle_width.unwrap_or(2.0);
        let label_fg = if effective_enabled {
            st.label_fg.unwrap_or(theme.text)
        } else {
            muted
        };
        let readout_fg = st.readout_fg.unwrap_or(muted);
        let font_size = st.font_size.unwrap_or(theme.font_size);
        let readout_size = st.readout_size.unwrap_or(12.0);
        let gap = st.gap.unwrap_or(4.0);
        let readout = match self.formatter {
            Some(f) => f(*self.value),
            None => format!("{:.2}", *self.value),
        };

        let c = [d * 0.5, d * 0.5];
        let mut arc = Vec::with_capacity(80);
        push_arc(
            &mut arc,
            c,
            r_arc,
            (KNOB_START_DEG, KNOB_START_DEG + KNOB_SWEEP_DEG),
            arc_w,
            track_col,
        );
        push_arc(
            &mut arc,
            c,
            r_arc,
            knob_arc_range(norm, self.bipolar),
            arc_w,
            fill,
        );
        let angle = KNOB_START_DEG + norm * KNOB_SWEEP_DEG;
        let needle = vec![StrokeSegment {
            p0: polar(c, body_r * 0.3, angle),
            p1: polar(c, body_r * 0.85, angle),
            width: needle_w,
            color: needle_col,
        }];

        let label = self.label;
        let show_label = self.show_label;
        let show_readout = self.show_readout;
        let mut builder = ui
            .col(|ui| {
                if show_label {
                    ui.txt(label).fg(label_fg).sz(font_size);
                }
                let dial = ui.container_with_id(AxisKind::ZStack, label, id, |ui| {
                    segments_leaf(ui, "__knob_arc__", arc, d, d);
                    circle_leaf(
                        ui,
                        "__knob_body__",
                        body_r * 2.0,
                        (c[0] - body_r, c[1] - body_r),
                        body_bg,
                        body_border,
                    );
                    segments_leaf(ui, "__knob_needle__", needle, d, d);
                });
                let idx = dial.node_idx;
                let node = &mut dial.ui.nodes[idx];
                node.role = Role::Slider;
                node.semantic_value = Some(readout.clone());
                node.enabled = effective_enabled;
                node.focusable = effective_enabled;
                node.hit_testable = true;
                node.style.width = Some(d);
                node.style.height = Some(d);
                node.style.radius = d * 0.5;
                if show_readout {
                    ui.txt(&readout).fg(readout_fg).sz(readout_size);
                }
            })
            .gap(gap)
            .align_center();
        builder.changed = changed;
        builder
    }
}
// XyPad
/// Visual overrides for [`XyPad`]. `None` fields inherit from the active [`Theme`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XyPadStyle {
    /// Pad width in logical points (defaults to `160.0`).
    pub width: Option<f32>,
    /// Pad height in logical points (defaults to `160.0`).
    pub height: Option<f32>,
    /// Pad background (defaults to `theme.surface_alt`).
    pub bg: Option<Color>,
    /// Pad border `(width, color)` (defaults to `(1.0, theme.border)`).
    pub border: Option<(f32, Color)>,
    /// Pad corner radius (defaults to `theme.radius`).
    pub radius: Option<f32>,
    /// Number of grid cells per axis; `0` hides the grid (defaults to `4`).
    pub grid_divisions: Option<u32>,
    /// Grid line color (defaults to `theme.border`).
    pub grid_color: Option<Color>,
    /// Grid line width (defaults to `1.0`).
    pub grid_width: Option<f32>,
    /// Crosshair line color (defaults to `theme.primary` at 60% alpha).
    pub crosshair_color: Option<Color>,
    /// Crosshair line width (defaults to `1.0`).
    pub crosshair_width: Option<f32>,
    /// Puck diameter (defaults to `14.0`).
    pub puck_size: Option<f32>,
    /// Puck fill (defaults to `theme.primary`).
    pub puck_bg: Option<Color>,
    /// Puck border `(width, color)` (defaults to `(2.0, theme.on_primary)`).
    pub puck_border: Option<(f32, Color)>,
    /// Label text color (defaults to `theme.text`).
    pub label_fg: Option<Color>,
    /// Readout text color (defaults to `theme.text_muted`).
    pub readout_fg: Option<Color>,
    /// Label font size (defaults to `theme.font_size`).
    pub font_size: Option<f32>,
    /// Readout font size (defaults to `12.0`).
    pub readout_size: Option<f32>,
    /// Vertical spacing between label, pad, and readout (defaults to `4.0`).
    pub gap: Option<f32>,
}

impl XyPadStyle {
    /// Creates an empty style inheriting every value from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the pad size.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = Some(width.max(24.0));
        self.height = Some(height.max(24.0));
        self
    }

    /// Overrides the pad background.
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Overrides the pad border.
    pub fn border(mut self, width: f32, color: Color) -> Self {
        self.border = Some((width.max(0.0), color));
        self
    }

    /// Overrides the pad corner radius.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.0));
        self
    }

    /// Overrides the grid cell count per axis (`0` hides the grid).
    pub fn grid_divisions(mut self, n: u32) -> Self {
        self.grid_divisions = Some(n.min(64));
        self
    }

    /// Overrides the grid line color.
    pub fn grid_color(mut self, color: Color) -> Self {
        self.grid_color = Some(color);
        self
    }

    /// Overrides the grid line width.
    pub fn grid_width(mut self, width: f32) -> Self {
        self.grid_width = Some(width.max(0.5));
        self
    }

    /// Overrides the crosshair line color.
    pub fn crosshair_color(mut self, color: Color) -> Self {
        self.crosshair_color = Some(color);
        self
    }

    /// Overrides the crosshair line width.
    pub fn crosshair_width(mut self, width: f32) -> Self {
        self.crosshair_width = Some(width.max(0.5));
        self
    }

    /// Overrides the puck diameter.
    pub fn puck_size(mut self, d: f32) -> Self {
        self.puck_size = Some(d.max(4.0));
        self
    }

    /// Overrides the puck fill.
    pub fn puck_bg(mut self, color: Color) -> Self {
        self.puck_bg = Some(color);
        self
    }

    /// Overrides the puck border.
    pub fn puck_border(mut self, width: f32, color: Color) -> Self {
        self.puck_border = Some((width.max(0.0), color));
        self
    }

    /// Overrides the label text color.
    pub fn label_fg(mut self, color: Color) -> Self {
        self.label_fg = Some(color);
        self
    }

    /// Overrides the readout text color.
    pub fn readout_fg(mut self, color: Color) -> Self {
        self.readout_fg = Some(color);
        self
    }

    /// Overrides the label font size.
    pub fn font_size(mut self, pt: f32) -> Self {
        self.font_size = Some(pt.max(1.0));
        self
    }

    /// Overrides the readout font size.
    pub fn readout_size(mut self, pt: f32) -> Self {
        self.readout_size = Some(pt.max(1.0));
        self
    }

    /// Overrides the spacing between label, pad, and readout.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap.max(0.0));
        self
    }
}

/// Maps pointer `p` inside pad `rect` (puck radius `puck_r` inset) to clamped `(x, y)` values.
///
/// The left edge maps to `x_min` and the top edge maps to `y_max`.
fn xy_from_pointer(
    rect: Rect,
    puck_r: f32,
    p: [f32; 2],
    (x_min, x_max): (f32, f32),
    (y_min, y_max): (f32, f32),
) -> (f32, f32) {
    let iw = (rect.w - puck_r * 2.0).max(1.0);
    let ih = (rect.h - puck_r * 2.0).max(1.0);
    let tx = ((p[0] - rect.x - puck_r) / iw).clamp(0.0, 1.0);
    let ty = (1.0 - (p[1] - rect.y - puck_r) / ih).clamp(0.0, 1.0);
    (x_min + tx * (x_max - x_min), y_min + ty * (y_max - y_min))
}

/// Configure-before-build 2D pad controlling `x` and `y` with a draggable puck.
///
/// Click or drag to place the puck (top edge is `y` max), hold `Shift` for 0.2x relative fine drag,
/// double-click to restore [`XyPad::default_xy`], and nudge with arrow keys when focused.
pub struct XyPad<'a> {
    label: &'a str,
    id_label: Option<&'a str>,
    x: &'a mut f32,
    y: &'a mut f32,
    x_range: RangeInclusive<f32>,
    y_range: RangeInclusive<f32>,
    default_xy: Option<(f32, f32)>,
    formatter: Option<fn(f32, f32) -> String>,
    grid: bool,
    crosshair: bool,
    show_label: bool,
    show_readout: bool,
    nudge: f32,
    style: XyPadStyle,
    enabled: bool,
}

impl<'a> XyPad<'a> {
    /// Creates a pad over `x_range` x `y_range`; `label` is the visible caption and default id.
    pub fn new(
        label: &'a str,
        x: &'a mut f32,
        y: &'a mut f32,
        x_range: RangeInclusive<f32>,
        y_range: RangeInclusive<f32>,
    ) -> Self {
        Self {
            label,
            id_label: None,
            x,
            y,
            x_range,
            y_range,
            default_xy: None,
            formatter: None,
            grid: true,
            crosshair: true,
            show_label: true,
            show_readout: false,
            nudge: 0.01,
            style: XyPadStyle::default(),
            enabled: true,
        }
    }

    /// Sets the `(x, y)` restored on double-click.
    pub fn default_xy(mut self, x: f32, y: f32) -> Self {
        self.default_xy = (x.is_finite() && y.is_finite()).then_some((x, y));
        self
    }

    /// Sets a custom readout formatter and shows the readout below the pad.
    pub fn format(mut self, f: fn(f32, f32) -> String) -> Self {
        self.formatter = Some(f);
        self.show_readout = true;
        self
    }

    /// Shows or hides the grid lines (`true` by default).
    pub fn grid(mut self, show: bool) -> Self {
        self.grid = show;
        self
    }

    /// Shows or hides the crosshair lines through the puck (`true` by default).
    pub fn crosshair(mut self, show: bool) -> Self {
        self.crosshair = show;
        self
    }

    /// Overrides the widget id (defaults to the caption) so several instances can share a caption.
    pub fn id(mut self, id_label: &'a str) -> Self {
        self.id_label = Some(id_label);
        self
    }

    /// Shows or hides the caption above the pad (`true` by default).
    pub fn show_label(mut self, show: bool) -> Self {
        self.show_label = show;
        self
    }

    /// Shows or hides the `x, y` readout below the pad (`false` by default).
    pub fn show_readout(mut self, show: bool) -> Self {
        self.show_readout = show;
        self
    }

    /// Sets the arrow-key nudge as a fraction of each axis span (default `0.01`; `Shift` = 0.2x).
    pub fn nudge(mut self, fraction: f32) -> Self {
        if fraction.is_finite() {
            self.nudge = fraction.clamp(1e-4, 1.0);
        }
        self
    }

    /// Sets visual overrides.
    pub fn style(mut self, style: XyPadStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets whether this pad is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this pad into `ui` and returns its [`StyleBuilder`] (with `.changed()`).
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let xr = ordered(&self.x_range);
        let yr = ordered(&self.y_range);
        let span_x = (xr.1 - xr.0).max(1e-6);
        let span_y = (yr.1 - yr.0).max(1e-6);

        let id = ui.ids.id(self.id_label.unwrap_or(self.label));
        let _ = ui.ids.register_interactive(id);
        let effective_enabled = self.enabled && ui.is_scope_enabled();
        let live = effective_enabled && !ui.prev_disabled_ids.contains(&id);

        let theme = ui.theme;
        let st = &self.style;
        let w = st.width.unwrap_or(160.0).max(24.0);
        let h = st.height.unwrap_or(160.0).max(24.0);
        let puck_d = st.puck_size.unwrap_or(14.0).clamp(4.0, w.min(h));
        let puck_r = puck_d * 0.5;

        let mut changed = false;
        changed |= assign(self.x, snap(*self.x, xr.0, xr.1, None));
        changed |= assign(self.y, snap(*self.y, yr.0, yr.1, None));

        if live && ui.double_clicked_id == Some(id) {
            if let Some((dx, dy)) = self.default_xy {
                changed |= assign(self.x, snap(dx, xr.0, xr.1, None));
                changed |= assign(self.y, snap(dy, yr.0, yr.1, None));
            }
        } else if live && (ui.pressed_id == Some(id) || ui.clicked_id == Some(id)) {
            let prev = ui.prev_rects.get(&id).copied();
            let fine = ui.last_modifiers.shift
                && ui.pressed_id == Some(id)
                && ui.just_pressed_id != Some(id);
            let next = if fine {
                let iw = (w - puck_d).max(1.0);
                let ih = (h - puck_d).max(1.0);
                let [ddx, ddy] = ui.frame_pointer_delta;
                Some((
                    *self.x + ddx / iw * span_x * FINE_FACTOR,
                    *self.y - ddy / ih * span_y * FINE_FACTOR,
                ))
            } else {
                match (ui.pointer_pos, prev) {
                    (Some(p), Some(r)) => Some(xy_from_pointer(r, puck_r, p, xr, yr)),
                    _ => None,
                }
            };
            if let Some((nx, ny)) = next {
                changed |= assign(self.x, snap(nx, xr.0, xr.1, None));
                changed |= assign(self.y, snap(ny, yr.0, yr.1, None));
            }
        } else if live && ui.focused_id == Some(id) {
            let f = if ui.last_modifiers.shift {
                self.nudge * FINE_FACTOR
            } else {
                self.nudge
            };
            let (dx, dy) = match ui.last_key_pressed {
                Some(Key::Left) => (-f * span_x, 0.0),
                Some(Key::Right) => (f * span_x, 0.0),
                Some(Key::Up) => (0.0, f * span_y),
                Some(Key::Down) => (0.0, -f * span_y),
                _ => (0.0, 0.0),
            };
            if dx != 0.0 || dy != 0.0 {
                changed |= assign(self.x, snap(*self.x + dx, xr.0, xr.1, None));
                changed |= assign(self.y, snap(*self.y + dy, yr.0, yr.1, None));
            }
        }

        let tx = ((*self.x - xr.0) / span_x).clamp(0.0, 1.0);
        let ty = ((*self.y - yr.0) / span_y).clamp(0.0, 1.0);
        let cx = puck_r + tx * (w - puck_d);
        let cy = puck_r + (1.0 - ty) * (h - puck_d);

        let muted = theme.text_muted;
        let focused = live && ui.focused_id == Some(id);
        let bg = st.bg.unwrap_or(theme.surface_alt);
        let (bw, bcol) = st.border.unwrap_or((1.0, theme.border));
        let (bw, bcol) = if focused {
            (bw.max(2.0), theme.focus_ring)
        } else {
            (bw, bcol)
        };
        let radius = st.radius.unwrap_or(theme.radius);
        let primary = if effective_enabled {
            theme.primary
        } else {
            muted
        };
        let cross_col = if effective_enabled {
            st.crosshair_color
                .unwrap_or(Color::rgba(primary.r, primary.g, primary.b, 0x99))
        } else {
            muted
        };
        let puck_bg = if effective_enabled {
            st.puck_bg.unwrap_or(theme.primary)
        } else {
            muted
        };
        let puck_border = st.puck_border.unwrap_or((2.0, theme.on_primary));
        let label_fg = if effective_enabled {
            st.label_fg.unwrap_or(theme.text)
        } else {
            muted
        };
        let readout_fg = st.readout_fg.unwrap_or(muted);
        let font_size = st.font_size.unwrap_or(theme.font_size);
        let readout_size = st.readout_size.unwrap_or(12.0);
        let gap = st.gap.unwrap_or(4.0);
        let readout = match self.formatter {
            Some(f) => f(*self.x, *self.y),
            None => format!("{:.2}, {:.2}", *self.x, *self.y),
        };

        let mut segs = Vec::new();
        let divs = if self.grid {
            st.grid_divisions.unwrap_or(4).min(64)
        } else {
            0
        };
        if divs > 1 {
            let gcol = st.grid_color.unwrap_or(theme.border);
            let gw = st.grid_width.unwrap_or(1.0);
            let n = divs as f32;
            for i in 1..divs {
                let fx = w * (i as f32) / n;
                let fy = h * (i as f32) / n;
                segs.push(StrokeSegment {
                    p0: [fx, 0.0],
                    p1: [fx, h],
                    width: gw,
                    color: gcol,
                });
                segs.push(StrokeSegment {
                    p0: [0.0, fy],
                    p1: [w, fy],
                    width: gw,
                    color: gcol,
                });
            }
        }
        if self.crosshair {
            let cw = st.crosshair_width.unwrap_or(1.0);
            segs.push(StrokeSegment {
                p0: [cx, 0.0],
                p1: [cx, h],
                width: cw,
                color: cross_col,
            });
            segs.push(StrokeSegment {
                p0: [0.0, cy],
                p1: [w, cy],
                width: cw,
                color: cross_col,
            });
        }

        let label = self.label;
        let show_label = self.show_label;
        let show_readout = self.show_readout;
        let mut builder = ui
            .col(|ui| {
                if show_label {
                    ui.txt(label).fg(label_fg).sz(font_size);
                }
                let pad = ui.container_with_id(AxisKind::ZStack, label, id, |ui| {
                    if !segs.is_empty() {
                        segments_leaf(ui, "__xy_lines__", segs, w, h);
                    }
                    circle_leaf(
                        ui,
                        "__xy_puck__",
                        puck_d,
                        (cx - puck_r, cy - puck_r),
                        puck_bg,
                        puck_border,
                    );
                });
                let idx = pad.node_idx;
                let node = &mut pad.ui.nodes[idx];
                node.role = Role::Slider;
                node.semantic_value = Some(readout.clone());
                node.enabled = effective_enabled;
                node.focusable = effective_enabled;
                node.hit_testable = true;
                node.style.width = Some(w);
                node.style.height = Some(h);
                node.style.bg = Some(bg);
                node.style.border_width = bw;
                node.style.border_color = bcol;
                node.style.radius = radius;
                node.style.clip = true;
                if show_readout {
                    ui.txt(&readout).fg(readout_fg).sz(readout_size);
                }
            })
            .gap(gap);
        builder.changed = changed;
        builder
    }
}

impl Widget for Knob<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Knob::show(self, ui)
    }
}

impl Widget for XyPad<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        XyPad::show(self, ui)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        knob_arc_range, knob_drag_delta, xy_from_pointer, Knob, KnobStyle, XyPad, XyPadStyle,
    };
    use crate::ui::context::UiContext;
    use crate::ui::draw::DrawCmd;
    use crate::ui::types::{Color, Key, Modifiers, PointerButton, Rect};

    fn center(r: Rect) -> (f32, f32) {
        (r.x + r.w * 0.5, r.y + r.h * 0.5)
    }

    fn knob_frame(ui: &mut UiContext, v: &mut f32, step: Option<f32>) -> bool {
        ui.begin_frame(400.0, 400.0, 1.0);
        let mut k = Knob::new("gain", v, 0.0..=100.0).default_value(25.0);
        if let Some(s) = step {
            k = k.step(s);
        }
        let c = ui.add(k).changed();
        ui.end_frame();
        c
    }

    fn press_knob(ui: &mut UiContext, v: &mut f32, step: Option<f32>) -> (f32, f32) {
        knob_frame(ui, v, step);
        let (cx, cy) = center(ui.prev_rect_by_label("gain").expect("knob rect"));
        ui.on_pointer_move(cx, cy);
        ui.on_pointer_down(PointerButton::Left);
        knob_frame(ui, v, step);
        (cx, cy)
    }

    #[test]
    fn knob_vertical_drag_scales_with_sensitivity() {
        assert!((knob_drag_delta(-50.0, 100.0, 200.0, false) - 25.0).abs() < 1e-4);
        assert!((knob_drag_delta(40.0, 10.0, 200.0, false) + 2.0).abs() < 1e-4);

        let mut ui = UiContext::new();
        let mut v = 50.0;
        let (cx, cy) = press_knob(&mut ui, &mut v, None);
        assert!((v - 50.0).abs() < 1e-4, "press alone must not jump");
        ui.on_pointer_move(cx, cy - 50.0);
        assert!(knob_frame(&mut ui, &mut v, None));
        assert!((v - 75.0).abs() < 1e-3, "v = {v}");
        ui.on_pointer_move(cx, cy + 1000.0);
        knob_frame(&mut ui, &mut v, None);
        assert_eq!(v, 0.0, "drag clamps at range start");
        ui.on_pointer_up(PointerButton::Left);
        knob_frame(&mut ui, &mut v, None);
    }

    #[test]
    fn knob_shift_fine_drag_and_step_accumulation() {
        let mut ui = UiContext::new();
        let mut v = 50.0;
        let (cx, cy) = press_knob(&mut ui, &mut v, None);
        ui.last_modifiers = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        ui.on_pointer_move(cx, cy - 50.0);
        knob_frame(&mut ui, &mut v, None);
        assert!((v - 55.0).abs() < 1e-3, "0.2x fine drag, v = {v}");
        ui.on_pointer_up(PointerButton::Left);
        ui.last_modifiers = Modifiers::default();
        knob_frame(&mut ui, &mut v, None);

        // Sub-step deltas (4px = 2 units each, step 10) must accumulate instead of snapping back.
        let mut ui = UiContext::new();
        let mut v = 50.0;
        let (cx, cy) = press_knob(&mut ui, &mut v, Some(10.0));
        for i in 1..=5 {
            ui.on_pointer_move(cx, cy - 4.0 * i as f32);
            knob_frame(&mut ui, &mut v, Some(10.0));
        }
        assert!((v - 60.0).abs() < 1e-3, "stepped accumulation, v = {v}");
    }

    #[test]
    fn knob_bipolar_arc_geometry() {
        assert_eq!(knob_arc_range(0.0, false), (135.0, 135.0));
        assert_eq!(knob_arc_range(1.0, false), (135.0, 405.0));
        assert_eq!(knob_arc_range(0.5, true), (270.0, 270.0));
        assert_eq!(knob_arc_range(0.75, true), (270.0, 337.5));
        assert_eq!(knob_arc_range(0.25, true), (202.5, 270.0));

        let fill = Color::from_hex(0x12_34_56);
        let arc_fill_segments = |v: f32, bipolar: bool| {
            let mut ui = UiContext::new();
            let mut v = v;
            ui.begin_frame(400.0, 400.0, 1.0);
            ui.add(
                Knob::new("pan", &mut v, -1.0..=1.0)
                    .bipolar(bipolar)
                    .style(KnobStyle::new().fill(fill).diameter(60.0)),
            );
            ui.end_frame();
            let rect = ui.prev_rect_by_label("pan").expect("dial");
            ui.draw_list()
                .base_cmds
                .iter()
                .filter_map(|c| match c {
                    DrawCmd::Segments { segments, .. } => Some(segments.clone()),
                    _ => None,
                })
                .flatten()
                .filter(|s| s.color == fill)
                .map(|s| (s, rect))
                .collect::<Vec<_>>()
        };
        assert!(
            arc_fill_segments(0.0, true).is_empty(),
            "center value draws no bipolar arc"
        );
        assert!(!arc_fill_segments(0.0, false).is_empty());
        let right = arc_fill_segments(0.5, true);
        assert!(!right.is_empty());
        // Bipolar positive arc starts at the top center (local `(30, y_top)`) and stays right of it.
        let first = right[0].0;
        assert!((first.p0[0] - 30.0).abs() < 0.01 && first.p0[1] < 30.0);
        assert!(right
            .iter()
            .all(|(s, _)| s.p0[0] >= 29.99 && s.p1[0] >= 29.99));
    }

    #[test]
    fn knob_double_click_reset_and_keyboard() {
        let mut ui = UiContext::new();
        let mut v = 80.0;
        knob_frame(&mut ui, &mut v, None);
        let (cx, cy) = center(ui.prev_rect_by_label("gain").expect("knob rect"));
        ui.on_pointer_move(cx, cy);
        for _ in 0..2 {
            ui.on_pointer_down(PointerButton::Left);
            ui.on_pointer_up(PointerButton::Left);
        }
        assert!(knob_frame(&mut ui, &mut v, None));
        assert!((v - 25.0).abs() < 1e-4, "double-click resets, v = {v}");

        ui.on_key_down(Key::Up, Modifiers::default());
        assert!(knob_frame(&mut ui, &mut v, Some(5.0)));
        assert!((v - 30.0).abs() < 1e-4);
        ui.on_key_down(Key::Left, Modifiers::default());
        knob_frame(&mut ui, &mut v, Some(5.0));
        assert!((v - 25.0).abs() < 1e-4);
        ui.on_key_down(Key::End, Modifiers::default());
        knob_frame(&mut ui, &mut v, None);
        assert_eq!(v, 100.0);
        ui.on_key_down(Key::Home, Modifiers::default());
        knob_frame(&mut ui, &mut v, None);
        assert_eq!(v, 0.0);
        ui.on_key_down(Key::Right, Modifiers::default());
        knob_frame(&mut ui, &mut v, None);
        assert!((v - 1.0).abs() < 1e-4, "default key step is 1% of span");
    }

    fn pad_frame(ui: &mut UiContext, x: &mut f32, y: &mut f32) -> bool {
        ui.begin_frame(400.0, 400.0, 1.0);
        let c = ui
            .add(
                XyPad::new("xy", x, y, 0.0..=1.0, -1.0..=1.0)
                    .default_xy(0.25, 0.5)
                    .style(XyPadStyle::new().size(110.0, 110.0).puck_size(10.0)),
            )
            .changed();
        ui.end_frame();
        c
    }

    #[test]
    fn xy_pad_clamps_and_maps_pointer() {
        let r = Rect::new(10.0, 10.0, 110.0, 110.0);
        let (x, y) = xy_from_pointer(r, 5.0, [65.0, 65.0], (0.0, 1.0), (-1.0, 1.0));
        assert!((x - 0.5).abs() < 1e-4 && y.abs() < 1e-4);
        assert_eq!(
            xy_from_pointer(r, 5.0, [-500.0, -500.0], (0.0, 1.0), (-1.0, 1.0)),
            (0.0, 1.0)
        );
        assert_eq!(
            xy_from_pointer(r, 5.0, [900.0, 900.0], (0.0, 1.0), (-1.0, 1.0)),
            (1.0, -1.0)
        );

        let mut ui = UiContext::new();
        let (mut x, mut y) = (5.0, -9.0);
        assert!(
            pad_frame(&mut ui, &mut x, &mut y),
            "out-of-range input clamps"
        );
        assert_eq!((x, y), (1.0, -1.0));

        let (cx, cy) = center(ui.prev_rect_by_label("xy").expect("pad rect"));
        ui.on_pointer_move(cx, cy);
        ui.on_pointer_down(PointerButton::Left);
        pad_frame(&mut ui, &mut x, &mut y);
        assert!((x - 0.5).abs() < 1e-3 && y.abs() < 1e-3, "({x}, {y})");
        ui.on_pointer_move(-500.0, -500.0);
        pad_frame(&mut ui, &mut x, &mut y);
        assert_eq!((x, y), (0.0, 1.0));
        ui.on_pointer_up(PointerButton::Left);
        pad_frame(&mut ui, &mut x, &mut y);
    }

    #[test]
    fn xy_pad_fine_drag_reset_and_keyboard() {
        let mut ui = UiContext::new();
        let (mut x, mut y) = (0.5, 0.0);
        pad_frame(&mut ui, &mut x, &mut y);
        let (cx, cy) = center(ui.prev_rect_by_label("xy").expect("pad rect"));
        ui.on_pointer_move(cx, cy);
        ui.on_pointer_down(PointerButton::Left);
        pad_frame(&mut ui, &mut x, &mut y);
        ui.last_modifiers = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        // Inner travel is 110 - 10 = 100px: +50px x -> +0.1, -50px y -> +0.2 (span 2).
        ui.on_pointer_move(cx + 50.0, cy - 50.0);
        pad_frame(&mut ui, &mut x, &mut y);
        assert!(
            (x - 0.6).abs() < 1e-3 && (y - 0.2).abs() < 1e-3,
            "({x}, {y})"
        );
        ui.on_pointer_up(PointerButton::Left);
        ui.last_modifiers = Modifiers::default();
        pad_frame(&mut ui, &mut x, &mut y);

        ui.on_pointer_move(cx, cy);
        for _ in 0..2 {
            ui.on_pointer_down(PointerButton::Left);
            ui.on_pointer_up(PointerButton::Left);
        }
        pad_frame(&mut ui, &mut x, &mut y);
        assert_eq!((x, y), (0.25, 0.5), "double-click resets to default_xy");

        ui.on_key_down(Key::Right, Modifiers::default());
        pad_frame(&mut ui, &mut x, &mut y);
        ui.on_key_down(Key::Down, Modifiers::default());
        pad_frame(&mut ui, &mut x, &mut y);
        assert!(
            (x - 0.26).abs() < 1e-4 && (y - 0.48).abs() < 1e-4,
            "({x}, {y})"
        );
    }

    #[test]
    fn knobs_sharing_a_caption_get_distinct_ids() {
        let mut ui = UiContext::new();
        let (mut a, mut b) = (0.2_f32, 0.8_f32);
        ui.begin_frame(400.0, 200.0, 1.0);
        ui.row(|ui| {
            let _ = Knob::new("Gain", &mut a, 0.0..=1.0).id("gain_l").show(ui);
            let _ = Knob::new("Gain", &mut b, 0.0..=1.0).id("gain_r").show(ui);
        });
        ui.end_frame();
        let ids: Vec<_> = ui
            .semantics()
            .iter()
            .filter(|n| n.label == "Gain" && n.focusable)
            .map(|n| n.id)
            .collect();
        assert_eq!(ids.len(), 2);
        assert_ne!(ids[0], ids[1]);
    }
}
