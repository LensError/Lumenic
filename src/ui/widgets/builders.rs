use super::*;
use crate::ui::context::BoxStyle;

/// Sealed-style numeric conversion trait implemented for built-in integer and floating-point types
/// supported by [`NumberInput`].
pub trait Numeric: Copy + PartialOrd {
    /// Converts this value to `f64` for drag/step arithmetic.
    fn to_f64(self) -> f64;
    /// Converts `f64` back to `Self` (rounding for integer types).
    fn from_f64(v: f64) -> Self;
    /// Returns `true` for integer types (`i32`, `u32`, etc.).
    fn is_integer() -> bool;
    /// Default step increment when `.step()` is not specified.
    fn default_step() -> Self;
    /// Formats this value cleanly with optional decimal precision.
    fn format_clean(self, precision: Option<usize>) -> String;
    /// Parses a trimmed numeric string into `Self`.
    fn parse_str(s: &str) -> Option<Self>;
}

macro_rules! impl_numeric_float {
    ($ty:ty) => {
        impl Numeric for $ty {
            fn to_f64(self) -> f64 {
                self as f64
            }
            fn from_f64(v: f64) -> Self {
                v as $ty
            }
            fn is_integer() -> bool {
                false
            }
            fn default_step() -> Self {
                1.0
            }
            fn format_clean(self, precision: Option<usize>) -> String {
                if let Some(p) = precision {
                    format!("{self:.p$}")
                } else if self.fract().abs() < 1e-4 {
                    format!("{self:.0}")
                } else {
                    let s = format!("{self:.3}");
                    s.trim_end_matches('0').trim_end_matches('.').to_owned()
                }
            }
            fn parse_str(s: &str) -> Option<Self> {
                let v = s.parse::<$ty>().ok()?;
                v.is_finite().then_some(v)
            }
        }
    };
}

macro_rules! impl_numeric_int {
    ($ty:ty) => {
        impl Numeric for $ty {
            fn to_f64(self) -> f64 {
                self as f64
            }
            fn from_f64(v: f64) -> Self {
                v.round().clamp(<$ty>::MIN as f64, <$ty>::MAX as f64) as $ty
            }
            fn is_integer() -> bool {
                true
            }
            fn default_step() -> Self {
                1
            }
            fn format_clean(self, _precision: Option<usize>) -> String {
                format!("{self}")
            }
            fn parse_str(s: &str) -> Option<Self> {
                s.parse::<$ty>().ok()
            }
        }
    };
}

impl_numeric_float!(f32);
impl_numeric_float!(f64);
impl_numeric_int!(i32);
impl_numeric_int!(i64);
impl_numeric_int!(u32);
impl_numeric_int!(u64);
impl_numeric_int!(isize);
impl_numeric_int!(usize);

/// Configure-before-build push button widget.
pub struct Button<'a> {
    label: &'a str,
    enabled: bool,
    style: Option<&'a BoxStyle>,
}

impl<'a> Button<'a> {
    /// Creates a button displaying `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            enabled: true,
            style: None,
        }
    }

    /// Sets whether this button is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Applies a reusable [`BoxStyle`] token when shown.
    pub fn style(mut self, style: &'a BoxStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Emits this button into `ui` and returns its [`ButtonResponse`].
    pub fn show(self, ui: &mut UiContext) -> ButtonResponse<'_> {
        let mut resp = ui.btn(self.label);
        if let Some(st) = self.style {
            resp = resp.apply(st);
        }
        if !self.enabled {
            resp = resp.enabled(false);
        }
        resp
    }
}

/// Configure-before-build themed toggle switch with spring-animated thumb.
pub struct Toggle<'a> {
    label: &'a str,
    on: &'a mut bool,
    switch_size: [f32; 2],
    track_bg: Option<Color>,
    thumb_bg: Option<Color>,
    track_bd: Option<(f32, Color)>,
    fg: Option<Color>,
    font_size: Option<f32>,
    enabled: bool,
}

impl<'a> Toggle<'a> {
    /// Creates a toggle switch bound to `on`.
    pub fn new(label: &'a str, on: &'a mut bool) -> Self {
        Self {
            label,
            on,
            switch_size: [42.0, 24.0],
            track_bg: None,
            thumb_bg: None,
            track_bd: None,
            fg: None,
            font_size: None,
            enabled: true,
        }
    }

    /// Sets the switch track dimensions `(width, height)` in logical points.
    pub fn switch_size(mut self, width: f32, height: f32) -> Self {
        self.switch_size = [width.max(12.0), height.max(8.0)];
        self
    }

    /// Overrides the switch track background color.
    pub fn track_bg(mut self, color: Color) -> Self {
        self.track_bg = Some(color);
        self
    }

    /// Overrides the circular thumb color.
    pub fn thumb_bg(mut self, color: Color) -> Self {
        self.thumb_bg = Some(color);
        self
    }

    /// Overrides the switch track border width and color.
    pub fn track_bd(mut self, width: f32, color: Color) -> Self {
        self.track_bd = Some((width.max(0.0), color));
        self
    }

    /// Overrides the label text color.
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Overrides the label font size in logical points.
    pub fn font_size(mut self, pt: f32) -> Self {
        self.font_size = Some(pt);
        self
    }

    /// Sets whether this toggle is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this toggle switch into `ui` and returns its [`StyleBuilder`] (with `.changed()`).
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let id = ui.ids.id(self.label);
        let _ = ui.ids.register_interactive(id);
        let effective_enabled = self.enabled && ui.is_scope_enabled();
        let disabled_prev = !effective_enabled || ui.prev_disabled_ids.contains(&id);
        let toggled = !disabled_prev && (ui.clicked_id == Some(id) || ui.activated_id == Some(id));
        if toggled {
            *self.on = !*self.on;
        }
        let focused = !disabled_prev && ui.focused_id == Some(id);
        let hovered = !disabled_prev && ui.hovered_id == Some(id);

        let target = if *self.on { 1.0 } else { 0.0 };
        ui.ids.push_u64(id.0);
        let thumb_t = ui.spring("toggle_thumb", target, 360.0, 28.0);
        ui.ids.pop_id();

        let theme = ui.theme;
        let track_bg = if !effective_enabled {
            theme.surface_alt
        } else {
            self.track_bg.unwrap_or(if *self.on {
                theme.primary
            } else {
                theme.surface_alt
            })
        };
        let thumb_col = if !effective_enabled {
            theme.text_muted
        } else {
            self.thumb_bg.unwrap_or(if *self.on {
                theme.on_primary
            } else {
                theme.text
            })
        };
        let text_col = if !effective_enabled {
            theme.text_muted
        } else {
            self.fg.unwrap_or(theme.text)
        };
        let (track_bd_w, track_bd_col) = if !effective_enabled {
            (1.0, theme.border)
        } else if let Some((w, c)) = self.track_bd {
            (
                if focused { w.max(2.0) } else { w },
                if focused { theme.focus_ring } else { c },
            )
        } else {
            let bw = if focused { 2.0 } else { 1.0 };
            let bc = if focused {
                theme.focus_ring
            } else if hovered {
                theme.text_muted
            } else {
                theme.border
            };
            (bw, bc)
        };

        let [sw, sh] = self.switch_size;
        let pad = (sh * 0.125).clamp(2.0, 4.0);
        let thumb_d = (sh - pad * 2.0).max(4.0);
        let travel = (sw - thumb_d - pad * 2.0).max(0.0);
        let label = self.label;
        let font_size = self.font_size;

        let mut builder = ui.container_with_id(AxisKind::Row, label, id, |ui| {
            ui.row(|ui| {
                ui.txt("").w(pad + thumb_t * travel).h(thumb_d);
                ui.txt("").w(thumb_d).h(thumb_d).bg(thumb_col).circle();
            })
            .w(sw)
            .h(sh)
            .py(pad)
            .bg(track_bg)
            .bd(track_bd_w, track_bd_col)
            .r(sh * 0.5);

            if !label.is_empty() {
                let mut t = ui.txt(label).fg(text_col);
                if let Some(sz) = font_size {
                    t = t.sz(sz);
                }
                let _ = t;
            }
        });
        let node = &mut builder.ui.nodes[builder.node_idx];
        node.role = Role::Toggle;
        node.semantic_value = Some(String::from(if *self.on { "true" } else { "false" }));
        node.enabled = effective_enabled;
        node.focusable = effective_enabled;
        node.hit_testable = true;
        node.style.gap = 8.0;
        node.style.pad_l = 4.0;
        node.style.pad_r = 4.0;
        node.style.pad_t = 2.0;
        node.style.pad_b = 2.0;
        node.style.radius = 8.0;
        builder.changed = toggled;
        builder
    }
}

pub(crate) fn checkbox_indeterminate_segments(color: Color) -> Vec<StrokeSegment> {
    vec![StrokeSegment {
        p0: [0.24, 0.5],
        p1: [0.76, 0.5],
        width: 2.2 / 18.0,
        color,
    }]
}

/// Configure-before-build checkbox supporting checked, unchecked, and indeterminate (tri-state) visuals.
pub struct Checkbox<'a> {
    label: &'a str,
    checked: &'a mut bool,
    indeterminate: bool,
    box_size: f32,
    track_bg: Option<Color>,
    mark_color: Option<Color>,
    track_bd: Option<(f32, Color)>,
    fg: Option<Color>,
    font_size: Option<f32>,
    enabled: bool,
}

impl<'a> Checkbox<'a> {
    /// Creates a checkbox bound to `checked`.
    pub fn new(label: &'a str, checked: &'a mut bool) -> Self {
        Self {
            label,
            checked,
            indeterminate: false,
            box_size: 18.0,
            track_bg: None,
            mark_color: None,
            track_bd: None,
            fg: None,
            font_size: None,
            enabled: true,
        }
    }

    /// Displays an indeterminate dash state (used for partially-selected parent groups) when `true`.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Sets the square checkbox indicator size in logical points (default `18.0`).
    pub fn box_size(mut self, size: f32) -> Self {
        self.box_size = size.max(8.0);
        self
    }

    /// Overrides the checkbox box background color.
    pub fn track_bg(mut self, color: Color) -> Self {
        self.track_bg = Some(color);
        self
    }

    /// Overrides the checkmark or indeterminate dash color.
    pub fn mark_color(mut self, color: Color) -> Self {
        self.mark_color = Some(color);
        self
    }

    /// Overrides the checkbox box border width and color.
    pub fn track_bd(mut self, width: f32, color: Color) -> Self {
        self.track_bd = Some((width.max(0.0), color));
        self
    }

    /// Overrides the label text color.
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Overrides the label font size in logical points.
    pub fn font_size(mut self, pt: f32) -> Self {
        self.font_size = Some(pt);
        self
    }

    /// Sets whether this checkbox is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this checkbox into `ui` and returns its [`StyleBuilder`] (with `.changed()`).
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let id = ui.ids.id(self.label);
        let _ = ui.ids.register_interactive(id);
        let effective_enabled = self.enabled && ui.is_scope_enabled();
        let disabled_prev = !effective_enabled || ui.prev_disabled_ids.contains(&id);
        let toggled = !disabled_prev && (ui.clicked_id == Some(id) || ui.activated_id == Some(id));
        if toggled {
            *self.checked = !*self.checked;
        }
        let focused = !disabled_prev && ui.focused_id == Some(id);
        let hovered = !disabled_prev && ui.hovered_id == Some(id);
        let active = *self.checked || self.indeterminate;

        let theme = ui.theme;
        let box_bg = if !effective_enabled {
            theme.surface_alt
        } else {
            self.track_bg.unwrap_or(if active {
                theme.primary
            } else {
                theme.surface_alt
            })
        };
        let mark_col = if !effective_enabled {
            theme.text_muted
        } else {
            self.mark_color.unwrap_or(theme.on_primary)
        };
        let text_col = if !effective_enabled {
            theme.text_muted
        } else {
            self.fg.unwrap_or(theme.text)
        };
        let (bd_w, bd_col) = if !effective_enabled {
            (1.0, theme.border)
        } else if let Some((w, c)) = self.track_bd {
            (
                if focused { w.max(2.0) } else { w },
                if focused { theme.focus_ring } else { c },
            )
        } else {
            let bw = if focused { 2.0 } else { 1.0 };
            let bc = if focused {
                theme.focus_ring
            } else if hovered {
                theme.text_muted
            } else if active {
                theme.primary
            } else {
                theme.border
            };
            (bw, bc)
        };

        let sz = self.box_size;
        let radius = (sz * (4.0 / 18.0)).clamp(3.0, 8.0);
        let is_checked = *self.checked;
        let is_indet = self.indeterminate;
        let label = self.label;
        let font_size = self.font_size;

        let mut builder = ui.container_with_id(AxisKind::Row, label, id, |ui| {
            let mark_segs = if is_indet {
                checkbox_indeterminate_segments(mark_col)
            } else if is_checked {
                checkbox_mark_segments(mark_col)
            } else {
                Vec::new()
            };
            let mut cb_node = LayoutNode::new_leaf(
                ui.ids.id("__checkbox_box__"),
                Role::Container,
                String::from("CheckboxBox"),
            );
            cb_node.style = Style {
                width: Some(sz),
                height: Some(sz),
                bg: Some(box_bg),
                border_width: bd_w,
                border_color: bd_col,
                radius,
                ..Style::default()
            };
            if !mark_segs.is_empty() {
                cb_node.payload = NodePayload::Segments {
                    segments: mark_segs,
                    normalized: true,
                };
            }
            cb_node.intrinsic_w = sz;
            cb_node.intrinsic_h = sz;
            cb_node.content_w = sz;
            cb_node.content_h = sz;
            ui.alloc_node(cb_node, true);

            if !label.is_empty() {
                let mut t = ui.txt(label).fg(text_col);
                if let Some(pt) = font_size {
                    t = t.sz(pt);
                }
                let _ = t;
            }
        });
        let node = &mut builder.ui.nodes[builder.node_idx];
        node.role = Role::Checkbox;
        node.semantic_value = Some(String::from(if is_indet {
            "mixed"
        } else if is_checked {
            "true"
        } else {
            "false"
        }));
        node.enabled = effective_enabled;
        node.focusable = effective_enabled;
        node.hit_testable = true;
        node.style.gap = 8.0;
        node.style.pad_l = 4.0;
        node.style.pad_r = 4.0;
        node.style.pad_t = 2.0;
        node.style.pad_b = 2.0;
        node.style.radius = 6.0;
        builder.changed = toggled;
        builder
    }
}

/// Configure-before-build single radio option.
pub struct Radio<'a> {
    label: &'a str,
    selected: bool,
    ring_size: f32,
    dot_size: Option<f32>,
    ring_bg: Option<Color>,
    ring_border: Option<Color>,
    active_color: Option<Color>,
    fg: Option<Color>,
    font_size: Option<f32>,
    enabled: bool,
}

impl<'a> Radio<'a> {
    /// Creates a radio button option with `label` and `selected` state.
    pub fn new(label: &'a str, selected: bool) -> Self {
        Self {
            label,
            selected,
            ring_size: 18.0,
            dot_size: None,
            ring_bg: None,
            ring_border: None,
            active_color: None,
            fg: None,
            font_size: None,
            enabled: true,
        }
    }

    /// Sets the outer ring diameter in logical points (default `18.0`).
    pub fn ring_size(mut self, diameter: f32) -> Self {
        self.ring_size = diameter.max(10.0);
        self
    }

    /// Sets the selected inner dot diameter in logical points (defaults to proportional ring size).
    pub fn dot_size(mut self, diameter: f32) -> Self {
        self.dot_size = Some(diameter.max(2.0));
        self
    }

    /// Overrides the outer ring background color.
    pub fn ring_bg(mut self, color: Color) -> Self {
        self.ring_bg = Some(color);
        self
    }

    /// Overrides the unselected outer ring border color.
    pub fn ring_border(mut self, color: Color) -> Self {
        self.ring_border = Some(color);
        self
    }

    /// Overrides the active selected ring border and inner dot accent color.
    pub fn active_color(mut self, color: Color) -> Self {
        self.active_color = Some(color);
        self
    }

    /// Overrides the label text color.
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Overrides the label font size in logical points.
    pub fn font_size(mut self, pt: f32) -> Self {
        self.font_size = Some(pt);
        self
    }

    /// Sets whether this radio option is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this radio option into `ui` and returns its [`StyleBuilder`] (with `.changed()`).
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let id = ui.ids.id(self.label);
        let _ = ui.ids.register_interactive(id);
        let effective_enabled = self.enabled && ui.is_scope_enabled();
        let disabled_prev = !effective_enabled || ui.prev_disabled_ids.contains(&id);
        let clicked = !disabled_prev && (ui.clicked_id == Some(id) || ui.activated_id == Some(id));
        let focused = !disabled_prev && ui.focused_id == Some(id);
        let hovered = !disabled_prev && ui.hovered_id == Some(id);

        let theme = ui.theme;
        let primary = if effective_enabled {
            self.active_color.unwrap_or(theme.primary)
        } else {
            theme.text_muted
        };
        let ring_bg = if effective_enabled {
            self.ring_bg.unwrap_or(theme.surface_alt)
        } else {
            theme.surface_alt
        };
        let text_col = if effective_enabled {
            self.fg.unwrap_or(theme.text)
        } else {
            theme.text_muted
        };
        let ring_bd_w = if focused || self.selected { 2.0 } else { 1.0 };
        let ring_bd_col = if !effective_enabled {
            theme.border
        } else if focused {
            theme.focus_ring
        } else if self.selected {
            primary
        } else if let Some(rb) = self.ring_border {
            rb
        } else if hovered {
            theme.text_muted
        } else {
            theme.border
        };

        let sz = self.ring_size;
        let dot = self
            .dot_size
            .map(|d| d.clamp(2.0, sz))
            .unwrap_or_else(|| (sz * (10.0 / 18.0)).max(4.0));
        let selected = self.selected;
        let label = self.label;
        let font_size = self.font_size;

        let mut builder = ui.container_with_id(AxisKind::Row, label, id, |ui| {
            ui.zstack(|ui| {
                ui.txt("")
                    .w(sz)
                    .h(sz)
                    .bg(ring_bg)
                    .bd(ring_bd_w, ring_bd_col)
                    .circle();
                if selected {
                    ui.txt("").w(dot).h(dot).bg(primary).circle();
                }
            })
            .w(sz)
            .h(sz)
            .center();

            if !label.is_empty() {
                let mut t = ui.txt(label).fg(text_col);
                if let Some(pt) = font_size {
                    t = t.sz(pt);
                }
                let _ = t;
            }
        });
        let node = &mut builder.ui.nodes[builder.node_idx];
        node.role = Role::Radio;
        node.semantic_value = Some(String::from(if selected { "true" } else { "false" }));
        node.enabled = effective_enabled;
        node.focusable = effective_enabled;
        node.hit_testable = true;
        node.style.gap = 8.0;
        node.style.pad_l = 4.0;
        node.style.pad_r = 4.0;
        node.style.pad_t = 2.0;
        node.style.pad_b = 2.0;
        node.style.radius = 6.0;
        builder.changed = clicked;
        builder
    }
}

/// Configure-before-build vertical or horizontal radio button group with keyboard arrow navigation.
pub struct RadioGroup<'a> {
    id_label: &'a str,
    selected: &'a mut usize,
    options: &'a [&'a str],
    horizontal: bool,
    gap: f32,
    ring_size: Option<f32>,
    dot_size: Option<f32>,
    ring_bg: Option<Color>,
    ring_border: Option<Color>,
    active_color: Option<Color>,
    fg: Option<Color>,
    font_size: Option<f32>,
    enabled: bool,
}

impl<'a> RadioGroup<'a> {
    /// Creates a radio button group bound to `selected` over `options`.
    pub fn new(id_label: &'a str, selected: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self {
            id_label,
            selected,
            options,
            horizontal: false,
            gap: 4.0,
            ring_size: None,
            dot_size: None,
            ring_bg: None,
            ring_border: None,
            active_color: None,
            fg: None,
            font_size: None,
            enabled: true,
        }
    }

    /// Lays out radio options horizontally (`true`) or vertically (`false`, default).
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    /// Sets spacing between radio options in logical points (default `4.0`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Sets the outer ring diameter for each radio option in logical points.
    pub fn ring_size(mut self, diameter: f32) -> Self {
        self.ring_size = Some(diameter.max(10.0));
        self
    }

    /// Sets the selected inner dot diameter for each radio option in logical points.
    pub fn dot_size(mut self, diameter: f32) -> Self {
        self.dot_size = Some(diameter.max(2.0));
        self
    }

    /// Overrides the outer ring background color for all options.
    pub fn ring_bg(mut self, color: Color) -> Self {
        self.ring_bg = Some(color);
        self
    }

    /// Overrides the unselected outer ring border color for all options.
    pub fn ring_border(mut self, color: Color) -> Self {
        self.ring_border = Some(color);
        self
    }

    /// Overrides the active selected ring border and inner dot accent color for all options.
    pub fn active_color(mut self, color: Color) -> Self {
        self.active_color = Some(color);
        self
    }

    /// Overrides the label text color for all options.
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Overrides the label font size in logical points for all options.
    pub fn font_size(mut self, pt: f32) -> Self {
        self.font_size = Some(pt);
        self
    }

    /// Sets whether this radio group is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this radio group into `ui` and returns its [`StyleBuilder`] (with `.changed()`).
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let group_id = ui.ids.id(self.id_label);
        let effective_enabled = self.enabled && ui.is_scope_enabled();
        let disabled_prev = !effective_enabled || ui.prev_disabled_ids.contains(&group_id);
        let mut changed = false;

        ui.ids.push_u64(group_id.0);
        let mut opt_ids = Vec::with_capacity(self.options.len());
        for (i, &opt) in self.options.iter().enumerate() {
            ui.ids.push_u64(i as u64);
            opt_ids.push(ui.ids.id(opt));
            ui.ids.pop_id();
        }
        ui.ids.pop_id();

        if !disabled_prev && !self.options.is_empty() {
            if *self.selected >= self.options.len() {
                *self.selected = self.options.len() - 1;
            }
            if ui.focused_id.is_some_and(|fid| opt_ids.contains(&fid)) {
                match ui.last_key_pressed {
                    Some(Key::Down | Key::Right) => {
                        let next = (*self.selected + 1) % self.options.len();
                        if next != *self.selected {
                            *self.selected = next;
                            ui.focused_id = Some(opt_ids[next]);
                            changed = true;
                        }
                    }
                    Some(Key::Up | Key::Left) => {
                        let next = if *self.selected == 0 {
                            self.options.len() - 1
                        } else {
                            *self.selected - 1
                        };
                        if next != *self.selected {
                            *self.selected = next;
                            ui.focused_id = Some(opt_ids[next]);
                            changed = true;
                        }
                    }
                    _ => {}
                }
            }
        }

        let axis = if self.horizontal {
            AxisKind::Row
        } else {
            AxisKind::Col
        };
        let options = self.options;
        let current_sel = *self.selected;
        let ring_size = self.ring_size;
        let dot_size = self.dot_size;
        let ring_bg = self.ring_bg;
        let ring_border = self.ring_border;
        let active_color = self.active_color;
        let fg = self.fg;
        let font_size = self.font_size;
        let mut picked = None;

        let mut builder = ui.container_with_id(axis, self.id_label, group_id, |ui| {
            for (i, &opt) in options.iter().enumerate() {
                ui.ids.push_u64(i as u64);
                let mut radio = Radio::new(opt, i == current_sel).enabled(effective_enabled);
                if let Some(sz) = ring_size {
                    radio = radio.ring_size(sz);
                }
                if let Some(ds) = dot_size {
                    radio = radio.dot_size(ds);
                }
                if let Some(bg) = ring_bg {
                    radio = radio.ring_bg(bg);
                }
                if let Some(bd) = ring_border {
                    radio = radio.ring_border(bd);
                }
                if let Some(ac) = active_color {
                    radio = radio.active_color(ac);
                }
                if let Some(col) = fg {
                    radio = radio.fg(col);
                }
                if let Some(pt) = font_size {
                    radio = radio.font_size(pt);
                }
                if radio.show(ui).changed() && !disabled_prev {
                    picked = Some(i);
                }
                ui.ids.pop_id();
            }
        });
        if let Some(idx) = picked {
            if idx != *self.selected {
                *self.selected = idx;
                changed = true;
            }
        }
        builder = builder.gap(self.gap);
        if !effective_enabled {
            builder = builder.enabled(false);
        }
        builder.changed = changed;
        builder
    }
}

fn snap_to_step(val: f32, min_v: f32, max_v: f32, step: Option<f32>) -> f32 {
    let clamped = val.clamp(min_v, max_v);
    if let Some(s) = step {
        if s.is_finite() && s > 0.0 {
            let k = ((clamped - min_v) / s).round();
            return (min_v + k * s).clamp(min_v, max_v);
        }
    }
    clamped
}

/// Configure-before-build horizontal or vertical slider with optional step snapping,
/// fine-drag (`Shift`), `Home`/`End` keyboard jumps, double-click reset, and compact mode.
pub struct Slider<'a> {
    label: &'a str,
    value: &'a mut f32,
    range: RangeInclusive<f32>,
    step: Option<f32>,
    default_value: Option<f32>,
    formatter: Option<fn(f32) -> String>,
    vertical: bool,
    card: bool,
    track_h: f32,
    thumb_size: f32,
    track_bg: Option<Color>,
    track_bd: Option<(f32, Color)>,
    fill: Option<Color>,
    fg: Option<Color>,
    hit_slop: f32,
    enabled: bool,
}

impl<'a> Slider<'a> {
    /// Creates a horizontal card slider over `range`.
    pub fn new(label: &'a str, value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        Self {
            label,
            value,
            range,
            step: None,
            default_value: None,
            formatter: None,
            vertical: false,
            card: true,
            track_h: 8.0,
            thumb_size: 14.0,
            track_bg: None,
            track_bd: None,
            fill: None,
            fg: None,
            hit_slop: 0.0,
            enabled: true,
        }
    }

    /// Snaps slider values to multiples of `step` from the range start.
    pub fn step(mut self, step: f32) -> Self {
        self.step = (step.is_finite() && step > 0.0).then_some(step);
        self
    }

    /// Sets a default value restored on double-clicking the slider track.
    pub fn default_value(mut self, default: f32) -> Self {
        self.default_value = Some(default);
        self
    }

    /// Sets a custom readout value formatter (default formats with 2 decimals).
    pub fn format(mut self, f: fn(f32) -> String) -> Self {
        self.formatter = Some(f);
        self
    }

    /// Switches between horizontal (`false`, default) and vertical (`true`) orientation.
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Controls whether the outer card chrome and header readout row are rendered (`true` by default).
    pub fn card(mut self, show_card: bool) -> Self {
        self.card = show_card;
        self
    }

    /// Strips the outer card chrome and header readout row (shorthand for `.card(false)`).
    pub fn compact(mut self) -> Self {
        self.card = false;
        self
    }

    /// Sets the inner track bar thickness in logical points (default `8.0`).
    pub fn track_h(mut self, height: f32) -> Self {
        self.track_h = height.max(4.0);
        self
    }

    /// Sets the circular thumb knob diameter in logical points (default `14.0`).
    pub fn thumb_size(mut self, diameter: f32) -> Self {
        self.thumb_size = diameter.max(6.0);
        self
    }

    /// Overrides the track container background color.
    pub fn track_bg(mut self, color: Color) -> Self {
        self.track_bg = Some(color);
        self
    }

    /// Overrides the track border width and color.
    pub fn track_bd(mut self, width: f32, color: Color) -> Self {
        self.track_bd = Some((width.max(0.0), color));
        self
    }

    /// Overrides the active filled track and thumb accent color.
    pub fn fill(mut self, color: Color) -> Self {
        self.fill = Some(color);
        self
    }

    /// Overrides the header label text color.
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Expands the pointer hit area of the slider track by `px` logical points on each side.
    pub fn hit_slop(mut self, px: f32) -> Self {
        self.hit_slop = if px.is_finite() { px.max(0.0) } else { 0.0 };
        self
    }

    /// Sets whether this slider is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this slider into `ui` and returns its [`StyleBuilder`] (with `.changed()`).
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let start = *self.range.start();
        let end = *self.range.end();
        let min_v = start.min(end);
        let max_v = start.max(end);
        let span = (max_v - min_v).max(1e-6);

        let id = ui.ids.id(self.label);
        let _ = ui.ids.register_interactive(id);
        let effective_enabled = self.enabled && ui.is_scope_enabled();
        let disabled_prev = !effective_enabled || ui.prev_disabled_ids.contains(&id);

        let mut changed = false;
        let pad = 4.0_f32;
        if !disabled_prev && ui.double_clicked_id == Some(id) {
            if let Some(def) = self.default_value {
                let next = snap_to_step(def, min_v, max_v, self.step);
                if (next - *self.value).abs() > f32::EPSILON {
                    *self.value = next;
                    changed = true;
                }
            }
        } else if !disabled_prev && (ui.pressed_id == Some(id) || ui.clicked_id == Some(id)) {
            if let (Some([px, py]), Some(prev)) = (ui.pointer_pos, ui.prev_rects.get(&id).copied())
            {
                let fine = ui.last_modifiers.shift;
                let next = if fine && ui.pressed_id == Some(id) && ui.just_pressed_id != Some(id) {
                    let delta_px = if self.vertical {
                        -ui.frame_pointer_delta[1]
                    } else {
                        ui.frame_pointer_delta[0]
                    };
                    let inner_len = if self.vertical {
                        (prev.h - pad * 2.0).max(1.0)
                    } else {
                        (prev.w - pad * 2.0).max(1.0)
                    };
                    *self.value + (delta_px / inner_len) * span * 0.2
                } else {
                    let t = if self.vertical {
                        let inner_h = (prev.h - pad * 2.0).max(1.0);
                        (1.0 - (py - (prev.y + pad)) / inner_h).clamp(0.0, 1.0)
                    } else {
                        let inner_w = (prev.w - pad * 2.0).max(1.0);
                        ((px - (prev.x + pad)) / inner_w).clamp(0.0, 1.0)
                    };
                    min_v + t * span
                };
                let next = snap_to_step(next, min_v, max_v, self.step);
                if (next - *self.value).abs() > f32::EPSILON {
                    *self.value = next;
                    changed = true;
                }
            }
        } else if !disabled_prev && ui.focused_id == Some(id) {
            let base_step = self.step.unwrap_or(span * 0.02);
            let step = if ui.last_modifiers.shift {
                base_step * 0.25
            } else {
                base_step
            };
            let next_opt = match ui.last_key_pressed {
                Some(Key::Right | Key::Up) => Some((*self.value + step).min(max_v)),
                Some(Key::Left | Key::Down) => Some((*self.value - step).max(min_v)),
                Some(Key::Home) => Some(min_v),
                Some(Key::End) => Some(max_v),
                _ => None,
            };
            if let Some(raw_next) = next_opt {
                let next = snap_to_step(raw_next, min_v, max_v, self.step);
                if (next - *self.value).abs() > f32::EPSILON {
                    *self.value = next;
                    changed = true;
                }
            }
        }

        *self.value = self.value.clamp(min_v, max_v);
        let norm = ((*self.value - min_v) / span).clamp(0.0, 1.0);

        let theme = ui.theme;
        let active_fill = if effective_enabled {
            self.fill.unwrap_or(theme.primary)
        } else {
            theme.text_muted
        };
        let track_bg = self.track_bg.unwrap_or(theme.surface_alt);
        let text_col = if effective_enabled {
            self.fg.unwrap_or(theme.text)
        } else {
            theme.text_muted
        };
        let readout = match self.formatter {
            Some(f) => f(*self.value),
            None => format!("{:.2}", *self.value),
        };
        let focused = !disabled_prev && ui.focused_id == Some(id);
        let (bd_w, bd_col) = if !effective_enabled {
            (1.0, theme.border)
        } else if let Some((w, c)) = self.track_bd {
            (
                if focused { w.max(2.0) } else { w },
                if focused { theme.focus_ring } else { c },
            )
        } else {
            (
                if focused { 2.0 } else { 1.0 },
                if focused {
                    theme.focus_ring
                } else {
                    theme.border
                },
            )
        };

        let track_h = self.track_h;
        let thumb_d = self.thumb_size;
        let outer_h = track_h + pad * 2.0;
        let hit_slop = self.hit_slop;
        let vertical = self.vertical;
        let label = self.label;
        let card = self.card;
        let prev_track = ui.prev_rects.get(&id).copied();

        let emit_track = |ui: &mut UiContext, readout_val: String| {
            let track = ui.container_with_id(AxisKind::ZStack, label, id, |ui| {
                if vertical {
                    ui.col(|ui| {
                        let rem = (1.0 - norm).max(0.001);
                        if norm < 0.995 {
                            ui.txt("").grow(rem).w(track_h);
                        }
                        let fill_g = norm.max(0.02);
                        ui.txt("")
                            .grow(fill_g)
                            .w(track_h)
                            .bg(active_fill)
                            .r(track_h * 0.5);
                    })
                    .w(track_h)
                    .grow(1.0);
                    let inner_h =
                        prev_track.map_or(140.0 - pad * 2.0, |r| (r.h - pad * 2.0).max(1.0));
                    let knob_d = thumb_d.min(outer_h);
                    let knob_y =
                        ((1.0 - norm) * (inner_h - knob_d)).clamp(0.0, (inner_h - knob_d).max(0.0));
                    let knob_x = (track_h - knob_d) * 0.5;
                    ui.txt("")
                        .w(knob_d)
                        .h(knob_d)
                        .bg(theme.on_primary)
                        .bd(2.0, active_fill)
                        .circle()
                        .offset(knob_x, knob_y);
                } else {
                    ui.row(|ui| {
                        if norm >= 0.995 {
                            ui.txt("")
                                .grow(1.0)
                                .h(track_h)
                                .bg(active_fill)
                                .r(track_h * 0.5);
                        } else {
                            let fill_g = norm.max(0.02);
                            ui.txt("")
                                .grow(fill_g)
                                .h(track_h)
                                .bg(active_fill)
                                .r(track_h * 0.5);
                            ui.txt("").grow((1.0 - fill_g).max(0.001)).h(track_h);
                        }
                    })
                    .h(track_h);
                    let inner_w = prev_track.map_or(160.0, |r| (r.w - pad * 2.0).max(1.0));
                    let knob_d = thumb_d.min(outer_h);
                    let knob_x =
                        (norm * (inner_w - knob_d)).clamp(0.0, (inner_w - knob_d).max(0.0));
                    let knob_y = (track_h - knob_d) * 0.5;
                    ui.txt("")
                        .w(knob_d)
                        .h(knob_d)
                        .bg(theme.on_primary)
                        .bd(2.0, active_fill)
                        .circle()
                        .offset(knob_x, knob_y);
                }
            });
            let idx = track.node_idx;
            {
                let node = &mut track.ui.nodes[idx];
                node.role = Role::Slider;
                node.semantic_value = Some(readout_val);
                node.enabled = effective_enabled;
                node.focusable = effective_enabled;
                node.hit_testable = true;
                if vertical {
                    node.style.width = Some(outer_h);
                    node.style.height = Some(140.0);
                } else {
                    node.style.height = Some(outer_h);
                }
                node.style.pad_l = pad;
                node.style.pad_r = pad;
                node.style.pad_t = pad;
                node.style.pad_b = pad;
                node.style.bg = Some(track_bg);
                node.style.border_width = bd_w;
                node.style.border_color = bd_col;
                node.style.radius = outer_h * 0.5;
            }
            if hit_slop > 0.0 {
                track.ui.extra_mut(idx).hit_slop = hit_slop;
            }
        };

        let mut builder = ui.col(|ui| {
            if card {
                ui.row(|ui| {
                    ui.txt(label).fg(text_col).grow(1.0);
                    ui.txt(&readout).fg(theme.text_muted).sz(12.0);
                })
                .gap(8.0);
            }
            emit_track(ui, readout.clone());
        });
        if card {
            builder = builder
                .p(12.0)
                .gap(8.0)
                .bg(theme.surface)
                .bd(1.0, theme.border)
                .r(theme.radius);
        }
        builder.changed = changed;
        builder
    }
}

/// Configure-before-build dual-thumb range slider (`low <= high`) over `range`.
pub struct RangeSlider<'a> {
    label: &'a str,
    low: &'a mut f32,
    high: &'a mut f32,
    range: RangeInclusive<f32>,
    step: Option<f32>,
    card: bool,
    track_h: f32,
    thumb_size: f32,
    track_bg: Option<Color>,
    track_bd: Option<(f32, Color)>,
    fill: Option<Color>,
    fg: Option<Color>,
    hit_slop: f32,
    enabled: bool,
}

impl<'a> RangeSlider<'a> {
    /// Creates a dual-thumb range slider over `range`.
    pub fn new(
        label: &'a str,
        low: &'a mut f32,
        high: &'a mut f32,
        range: RangeInclusive<f32>,
    ) -> Self {
        Self {
            label,
            low,
            high,
            range,
            step: None,
            card: true,
            track_h: 8.0,
            thumb_size: 14.0,
            track_bg: None,
            track_bd: None,
            fill: None,
            fg: None,
            hit_slop: 0.0,
            enabled: true,
        }
    }

    /// Snaps range endpoints to multiples of `step`.
    pub fn step(mut self, step: f32) -> Self {
        self.step = (step.is_finite() && step > 0.0).then_some(step);
        self
    }

    /// Controls whether the outer card chrome and header row are rendered (`true` by default).
    pub fn card(mut self, show_card: bool) -> Self {
        self.card = show_card;
        self
    }

    /// Strips outer card chrome and header row (shorthand for `.card(false)`).
    pub fn compact(mut self) -> Self {
        self.card = false;
        self
    }

    /// Sets inner track bar height in logical points (default `8.0`).
    pub fn track_h(mut self, height: f32) -> Self {
        self.track_h = height.max(4.0);
        self
    }

    /// Sets circular thumb diameter in logical points (default `14.0`).
    pub fn thumb_size(mut self, diameter: f32) -> Self {
        self.thumb_size = diameter.max(6.0);
        self
    }

    /// Overrides the track container background color.
    pub fn track_bg(mut self, color: Color) -> Self {
        self.track_bg = Some(color);
        self
    }

    /// Overrides the track border width and color.
    pub fn track_bd(mut self, width: f32, color: Color) -> Self {
        self.track_bd = Some((width.max(0.0), color));
        self
    }

    /// Overrides the active range fill and thumb border color.
    pub fn fill(mut self, color: Color) -> Self {
        self.fill = Some(color);
        self
    }

    /// Overrides the header label text color.
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Expands pointer hit area of the track by `px` logical points on each side.
    pub fn hit_slop(mut self, px: f32) -> Self {
        self.hit_slop = if px.is_finite() { px.max(0.0) } else { 0.0 };
        self
    }

    /// Sets whether this range slider is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this range slider into `ui` and returns its [`StyleBuilder`] (with `.changed()`).
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let min_v = (*self.range.start()).min(*self.range.end());
        let max_v = (*self.range.start()).max(*self.range.end());
        let span = (max_v - min_v).max(1e-6);

        *self.low = self.low.clamp(min_v, max_v);
        *self.high = self.high.clamp(*self.low, max_v);

        let id = ui.ids.id(self.label);
        let _ = ui.ids.register_interactive(id);
        let effective_enabled = self.enabled && ui.is_scope_enabled();
        let disabled_prev = !effective_enabled || ui.prev_disabled_ids.contains(&id);
        let mut changed = false;
        let pad = 4.0_f32;

        if !disabled_prev
            && (ui.just_pressed_id == Some(id)
                || ui.pressed_id == Some(id)
                || ui.clicked_id == Some(id))
        {
            if let (Some([px, _]), Some(prev)) = (ui.pointer_pos, ui.prev_rects.get(&id).copied()) {
                let inner_w = (prev.w - pad * 2.0).max(1.0);
                let t = ((px - (prev.x + pad)) / inner_w).clamp(0.0, 1.0);
                let val = snap_to_step(min_v + t * span, min_v, max_v, self.step);
                let active_thumb =
                    if ui.just_pressed_id == Some(id) || !ui.range_drag_thumb.contains_key(&id) {
                        let d_low = (val - *self.low).abs();
                        let d_high = (val - *self.high).abs();
                        let pick = if d_low <= d_high { 0 } else { 1 };
                        ui.range_drag_thumb.insert(id, pick);
                        pick
                    } else {
                        ui.range_drag_thumb.get(&id).copied().unwrap_or(0)
                    };
                if active_thumb == 0 {
                    let next = val.min(*self.high);
                    if (next - *self.low).abs() > f32::EPSILON {
                        *self.low = next;
                        changed = true;
                    }
                } else {
                    let next = val.max(*self.low);
                    if (next - *self.high).abs() > f32::EPSILON {
                        *self.high = next;
                        changed = true;
                    }
                }
            }
        } else if !disabled_prev && ui.focused_id == Some(id) {
            let step = self.step.unwrap_or(span * 0.02);
            let active_thumb = ui.range_drag_thumb.get(&id).copied().unwrap_or(1);
            match ui.last_key_pressed {
                Some(Key::Right) => {
                    if active_thumb == 0 {
                        *self.low = snap_to_step(
                            (*self.low + step).min(*self.high),
                            min_v,
                            max_v,
                            self.step,
                        );
                    } else {
                        *self.high =
                            snap_to_step((*self.high + step).min(max_v), min_v, max_v, self.step);
                    }
                    changed = true;
                }
                Some(Key::Left) => {
                    if active_thumb == 0 {
                        *self.low =
                            snap_to_step((*self.low - step).max(min_v), min_v, max_v, self.step);
                    } else {
                        *self.high = snap_to_step(
                            (*self.high - step).max(*self.low),
                            min_v,
                            max_v,
                            self.step,
                        );
                    }
                    changed = true;
                }
                _ => {}
            }
        }

        let n_low = ((*self.low - min_v) / span).clamp(0.0, 1.0);
        let n_high = ((*self.high - min_v) / span).clamp(n_low, 1.0);
        let theme = ui.theme;
        let accent = if effective_enabled {
            self.fill.unwrap_or(theme.primary)
        } else {
            theme.text_muted
        };
        let track_bg = self.track_bg.unwrap_or(theme.surface_alt);
        let text_col = if effective_enabled {
            self.fg.unwrap_or(theme.text)
        } else {
            theme.text_muted
        };
        let readout = format!("{:.2} .. {:.2}", *self.low, *self.high);
        let focused = !disabled_prev && ui.focused_id == Some(id);
        let (bd_w, bd_col) = if !effective_enabled {
            (1.0, theme.border)
        } else if let Some((w, c)) = self.track_bd {
            (
                if focused { w.max(2.0) } else { w },
                if focused { theme.focus_ring } else { c },
            )
        } else {
            (
                if focused { 2.0 } else { 1.0 },
                if focused {
                    theme.focus_ring
                } else {
                    theme.border
                },
            )
        };

        let track_h = self.track_h;
        let thumb_d = self.thumb_size;
        let outer_h = track_h.max(thumb_d) + 4.0;
        let label = self.label;
        let card = self.card;
        let hit_slop = self.hit_slop;
        let prev_track = ui.prev_rects.get(&id).copied();

        let mut builder = ui.col(|ui| {
            if card {
                ui.row(|ui| {
                    ui.txt(label).fg(text_col).grow(1.0);
                    ui.txt(&readout).fg(theme.text_muted).sz(12.0);
                })
                .gap(8.0);
            }

            let inner_w = prev_track.map_or(180.0, |r| (r.w - pad * 2.0).max(1.0));
            let inner_h = (outer_h - 4.0).max(thumb_d);
            let bar_y = ((inner_h - track_h) * 0.5).max(0.0);
            let knob_y = ((inner_h - thumb_d) * 0.5).max(0.0);
            let travel = (inner_w - thumb_d).max(0.0);
            let low_x = (n_low * travel).clamp(0.0, travel);
            let high_x = (n_high * travel).clamp(low_x, travel);
            let fill_x = low_x + thumb_d * 0.5;
            let fill_w = (high_x - low_x).max(2.0);

            let track = ui.container_with_id(AxisKind::ZStack, label, id, |ui| {
                ui.txt("")
                    .w(fill_w)
                    .h(track_h)
                    .bg(accent)
                    .r(track_h * 0.5)
                    .offset(fill_x, bar_y);
                ui.txt("")
                    .w(thumb_d)
                    .h(thumb_d)
                    .bg(theme.on_primary)
                    .bd(2.0, accent)
                    .circle()
                    .offset(low_x, knob_y);
                ui.txt("")
                    .w(thumb_d)
                    .h(thumb_d)
                    .bg(theme.on_primary)
                    .bd(2.0, accent)
                    .circle()
                    .offset(high_x, knob_y);
            });
            let idx = track.node_idx;
            {
                let node = &mut track.ui.nodes[idx];
                node.role = Role::Slider;
                node.semantic_value = Some(readout);
                node.enabled = effective_enabled;
                node.focusable = effective_enabled;
                node.hit_testable = true;
                node.style.height = Some(outer_h);
                node.style.pad_l = pad;
                node.style.pad_r = pad;
                node.style.pad_t = 2.0;
                node.style.pad_b = 2.0;
                node.style.bg = Some(track_bg);
                node.style.border_width = bd_w;
                node.style.border_color = bd_col;
                node.style.radius = outer_h * 0.5;
            }
            if hit_slop > 0.0 {
                track.ui.extra_mut(idx).hit_slop = hit_slop;
            }
        });
        if card {
            builder = builder
                .p(12.0)
                .gap(8.0)
                .bg(theme.surface)
                .bd(1.0, theme.border)
                .r(theme.radius);
        }
        builder.changed = changed;
        builder
    }
}

/// Configure-before-build generic numeric input supporting integer and floating-point types,
/// drag-to-scrub, non-destructive typing, optional prefix/suffix, and `-` / `+` steppers.
pub struct NumberInput<'a, T: Numeric> {
    id_label: &'a str,
    value: &'a mut T,
    range: RangeInclusive<T>,
    step: T,
    drag_speed: f32,
    prefix: Option<&'a str>,
    suffix: Option<&'a str>,
    precision: Option<usize>,
    show_steppers: bool,
    stepper_bg: Option<Color>,
    stepper_fg: Option<Color>,
    stepper_size: Option<[f32; 2]>,
    input_height: Option<f32>,
    affix_fg: Option<Color>,
    enabled: bool,
}

impl<'a, T: Numeric> NumberInput<'a, T> {
    /// Creates a numeric input bound to `value` within `range`.
    pub fn new(id_label: &'a str, value: &'a mut T, range: RangeInclusive<T>) -> Self {
        Self {
            id_label,
            value,
            range,
            step: T::default_step(),
            drag_speed: 0.25,
            prefix: None,
            suffix: None,
            precision: None,
            show_steppers: true,
            stepper_bg: None,
            stepper_fg: None,
            stepper_size: None,
            input_height: None,
            affix_fg: None,
            enabled: true,
        }
    }

    /// Sets the stepper and arrow-key increment amount.
    pub fn step(mut self, step: T) -> Self {
        if step.to_f64().is_finite() && step.to_f64() > 0.0 {
            self.step = step;
        }
        self
    }

    /// Sets units changed per logical pixel when dragging the scrub handle (`0.0` disables scrubbing).
    pub fn drag_speed(mut self, units_per_px: f32) -> Self {
        self.drag_speed = if units_per_px.is_finite() {
            units_per_px.max(0.0)
        } else {
            0.0
        };
        self
    }

    /// Displays a prefix label (which also acts as a horizontal drag-to-scrub handle).
    pub fn prefix(mut self, prefix: &'a str) -> Self {
        self.prefix = (!prefix.is_empty()).then_some(prefix);
        self
    }

    /// Displays a suffix unit label (e.g. `"px"`, `"dB"`, `"%"`).
    pub fn suffix(mut self, suffix: &'a str) -> Self {
        self.suffix = (!suffix.is_empty()).then_some(suffix);
        self
    }

    /// Sets fixed decimal precision for floating-point formatting.
    pub fn precision(mut self, decimals: usize) -> Self {
        self.precision = Some(decimals);
        self
    }

    /// Shows or hides the `-` / `+` stepper buttons (`true` by default).
    pub fn show_steppers(mut self, show: bool) -> Self {
        self.show_steppers = show;
        self
    }

    /// Overrides the `-` / `+` stepper button background color.
    pub fn stepper_bg(mut self, color: Color) -> Self {
        self.stepper_bg = Some(color);
        self
    }

    /// Overrides the `-` / `+` stepper button text color.
    pub fn stepper_fg(mut self, color: Color) -> Self {
        self.stepper_fg = Some(color);
        self
    }

    /// Overrides the `-` / `+` stepper button `(width, height)` in logical points.
    pub fn stepper_size(mut self, width: f32, height: f32) -> Self {
        self.stepper_size = Some([width.max(12.0), height.max(12.0)]);
        self
    }

    /// Overrides the inner text input height in logical points (default `30.0`).
    pub fn input_height(mut self, height: f32) -> Self {
        self.input_height = Some(height.max(16.0));
        self
    }

    /// Overrides the prefix and suffix label foreground text color.
    pub fn affix_fg(mut self, color: Color) -> Self {
        self.affix_fg = Some(color);
        self
    }

    /// Sets whether this numeric input is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this numeric input into `ui` and returns its [`StyleBuilder`] (with `.changed()`).
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let min_f = self.range.start().to_f64().min(self.range.end().to_f64());
        let max_f = self.range.start().to_f64().max(self.range.end().to_f64());
        let step_f = self.step.to_f64().max(1e-9);
        let cur_clamped = T::from_f64(self.value.to_f64().clamp(min_f, max_f));
        *self.value = cur_clamped;

        let id = ui.ids.id(self.id_label);
        let effective_enabled = self.enabled && ui.is_scope_enabled();
        let disabled_prev = !effective_enabled || ui.prev_disabled_ids.contains(&id);
        ui.ids.push_u64(id.0);
        let input_id = ui.ids.id("__num_edit__");
        let scrub_id = ui.ids.id("__num_scrub__");
        let dec_id = ui.ids.id("-");
        let inc_id = ui.ids.id("+");
        ui.ids.pop_id();

        let mut changed = false;
        let dec_clicked = self.show_steppers
            && !disabled_prev
            && (ui.clicked_id == Some(dec_id) || ui.activated_id == Some(dec_id));
        let inc_clicked = self.show_steppers
            && !disabled_prev
            && (ui.clicked_id == Some(inc_id) || ui.activated_id == Some(inc_id));
        if dec_clicked {
            let next = T::from_f64((self.value.to_f64() - step_f).clamp(min_f, max_f));
            if next != *self.value {
                *self.value = next;
                changed = true;
            }
        }
        if inc_clicked {
            let next = T::from_f64((self.value.to_f64() + step_f).clamp(min_f, max_f));
            if next != *self.value {
                *self.value = next;
                changed = true;
            }
        }

        // Drag-to-scrub on prefix handle (or root container when dragging).
        if !disabled_prev && self.drag_speed > 0.0 {
            if ui.just_pressed_id == Some(scrub_id) {
                if let Some([px, _]) = ui.pointer_pos {
                    ui.number_scrub = Some((scrub_id, px, self.value.to_f64()));
                }
            }
            if ui.pressed_id == Some(scrub_id) {
                if let (Some((sid, start_x, start_val)), Some([px, _])) =
                    (ui.number_scrub, ui.pointer_pos)
                {
                    if sid == scrub_id {
                        let scale = if ui.last_modifiers.shift { 0.2 } else { 1.0 };
                        let delta = (px - start_x) as f64 * (self.drag_speed as f64) * scale;
                        let next = T::from_f64((start_val + delta).clamp(min_f, max_f));
                        if next != *self.value {
                            *self.value = next;
                            changed = true;
                        }
                    }
                }
            } else if ui.number_scrub.is_some_and(|(sid, _, _)| sid == scrub_id) {
                ui.number_scrub = None;
            }
        }

        let input_focused = !disabled_prev && ui.focused_id == Some(input_id);
        if input_focused {
            let delta_step = if ui.last_modifiers.shift {
                step_f * 10.0
            } else {
                step_f
            };
            match ui.last_key_pressed {
                Some(Key::Up) => {
                    let next = T::from_f64((self.value.to_f64() + delta_step).clamp(min_f, max_f));
                    if next != *self.value {
                        *self.value = next;
                        changed = true;
                    }
                }
                Some(Key::Down) => {
                    let next = T::from_f64((self.value.to_f64() - delta_step).clamp(min_f, max_f));
                    if next != *self.value {
                        *self.value = next;
                        changed = true;
                    }
                }
                _ => {}
            }
        }

        let mut edit_state = ui
            .widget_text_states
            .remove(&id)
            .unwrap_or_else(|| TextEditState::with_text(&self.value.format_clean(self.precision)));

        // Non-destructive typing: only re-sync text from value when unfocused or externally changed via steppers/scrub.
        if !input_focused || changed {
            let formatted = self.value.format_clean(self.precision);
            if edit_state.text() != formatted {
                edit_state.set_text(&formatted);
            }
        }

        let theme = ui.theme;
        let show_steppers = self.show_steppers;
        let input_h = self.input_height.unwrap_or(30.0);
        let [step_w, step_h] = self.stepper_size.unwrap_or([28.0, input_h]);
        let step_bg = self.stepper_bg.unwrap_or(theme.surface_alt);
        let step_fg = self.stepper_fg.unwrap_or(theme.text);
        let affix_fg = self.affix_fg.unwrap_or(theme.text_muted);
        let input_pad_v = 4.0_f32.min((input_h - 14.0).max(0.0) * 0.5);
        let prefix = self.prefix;
        let suffix = self.suffix;
        let precision = self.precision;
        let drag_speed = self.drag_speed;
        let val_ref = self.value;

        let mut builder = ui.container_with_id(AxisKind::Row, self.id_label, id, |ui| {
            if show_steppers {
                let mut dec = ui
                    .btn("-")
                    .w(step_w)
                    .h(step_h)
                    .px(0.0)
                    .py(0.0)
                    .bg(step_bg)
                    .fg(step_fg)
                    .bd(1.0, theme.border)
                    .r((theme.radius - 2.0).max(4.0));
                if !effective_enabled {
                    dec = dec.enabled(false);
                }
                let _ = dec;
            }

            if let Some(pref) = prefix {
                let mut scrub_node =
                    LayoutNode::new_leaf(scrub_id, Role::Label, String::from(pref));
                scrub_node.payload = NodePayload::Text(String::from(pref));
                scrub_node.hit_testable = drag_speed > 0.0 && effective_enabled;
                scrub_node.enabled = effective_enabled;
                scrub_node.style = Style {
                    pad_l: 4.0,
                    pad_r: 4.0,
                    fg: Some(affix_fg),
                    font_size: Some(12.0),
                    ..Style::default()
                };
                let s_idx = ui.alloc_node(scrub_node, true);
                if drag_speed > 0.0 && effective_enabled {
                    ui.extra_mut(s_idx).cursor = Some(CursorIcon::ResizeH);
                }
            }

            let (idx, text_changed, submitted) = ui.text_input_node(
                "__num_edit__",
                &mut edit_state,
                false,
                false,
                true,
                false,
                effective_enabled,
            );
            ui.nodes[idx].style.grow = 1.0;
            ui.nodes[idx].style.height = Some(input_h);
            ui.nodes[idx].style.pad_t = input_pad_v;
            ui.nodes[idx].style.pad_b = input_pad_v;
            if text_changed || submitted {
                let trimmed = edit_state.text();
                let trimmed = trimmed.trim();
                if let Some(parsed) = T::parse_str(trimmed) {
                    let clamped = T::from_f64(parsed.to_f64().clamp(min_f, max_f));
                    if clamped != *val_ref {
                        *val_ref = clamped;
                        changed = true;
                    }
                    if submitted {
                        let formatted = val_ref.format_clean(precision);
                        edit_state.set_text(&formatted);
                    }
                } else if submitted {
                    let formatted = val_ref.format_clean(precision);
                    edit_state.set_text(&formatted);
                }
            }

            if let Some(suf) = suffix {
                ui.txt(suf).sz(12.0).fg(affix_fg).px(4.0);
            }

            if show_steppers {
                let mut inc = ui
                    .btn("+")
                    .w(step_w)
                    .h(step_h)
                    .px(0.0)
                    .py(0.0)
                    .bg(step_bg)
                    .fg(step_fg)
                    .bd(1.0, theme.border)
                    .r((theme.radius - 2.0).max(4.0));
                if !effective_enabled {
                    inc = inc.enabled(false);
                }
                let _ = inc;
            }
        });
        builder.ui.widget_text_states.insert(id, edit_state);
        builder = builder
            .w(160.0)
            .p(3.0)
            .gap(4.0)
            .align_center()
            .bg(theme.surface)
            .bd(1.0, theme.border)
            .r(theme.radius);
        builder.changed = changed;
        builder
    }
}

/// Configure-before-build horizontal or vertical split pane with draggable/keyboard-resizable divider,
/// pixel minimum pane bounds, custom divider colors, and double-click ratio reset.
pub struct SplitPane<'a> {
    id_label: &'a str,
    ratio: &'a mut f32,
    vertical: bool,
    divider_size: f32,
    divider_color: Option<Color>,
    divider_hover_color: Option<Color>,
    divider_active_color: Option<Color>,
    min_a_px: f32,
    min_b_px: f32,
    default_ratio: f32,
}

impl<'a> SplitPane<'a> {
    /// Creates a horizontal split pane (left/right panes with a vertical divider).
    pub fn horizontal(id_label: &'a str, ratio: &'a mut f32) -> Self {
        Self {
            id_label,
            ratio,
            vertical: false,
            divider_size: 6.0,
            divider_color: None,
            divider_hover_color: None,
            divider_active_color: None,
            min_a_px: 0.0,
            min_b_px: 0.0,
            default_ratio: 0.5,
        }
    }

    /// Creates a vertical split pane (top/bottom panes with a horizontal divider).
    pub fn vertical(id_label: &'a str, ratio: &'a mut f32) -> Self {
        Self {
            id_label,
            ratio,
            vertical: true,
            divider_size: 6.0,
            divider_color: None,
            divider_hover_color: None,
            divider_active_color: None,
            min_a_px: 0.0,
            min_b_px: 0.0,
            default_ratio: 0.5,
        }
    }

    /// Sets the draggable divider thickness in logical points (default `6.0`).
    pub fn divider_size(mut self, px: f32) -> Self {
        self.divider_size = px.max(1.0);
        self
    }

    /// Overrides the idle divider fill color (defaults to `theme.border`).
    pub fn divider_color(mut self, color: Color) -> Self {
        self.divider_color = Some(color);
        self
    }

    /// Overrides the hovered/focused divider fill color (defaults to `theme.primary`).
    pub fn divider_hover_color(mut self, color: Color) -> Self {
        self.divider_hover_color = Some(color);
        self
    }

    /// Overrides the actively dragged divider fill color (defaults to hover color or `theme.primary`).
    pub fn divider_active_color(mut self, color: Color) -> Self {
        self.divider_active_color = Some(color);
        self
    }

    /// Sets minimum logical pixel size for the first pane (left or top).
    pub fn min_a_px(mut self, px: f32) -> Self {
        self.min_a_px = px.max(0.0);
        self
    }

    /// Sets minimum logical pixel size for the second pane (right or bottom).
    pub fn min_b_px(mut self, px: f32) -> Self {
        self.min_b_px = px.max(0.0);
        self
    }

    /// Sets the default split ratio restored when double-clicking the divider (default `0.5`).
    pub fn default_ratio(mut self, ratio: f32) -> Self {
        self.default_ratio = ratio.clamp(0.05, 0.95);
        self
    }

    /// Emits this split pane into `ui`.
    pub fn show<A, B>(self, ui: &mut UiContext, first: A, second: B) -> StyleBuilder<'_>
    where
        A: FnOnce(&mut UiContext),
        B: FnOnce(&mut UiContext),
    {
        let split_id = ui.ids.id(self.id_label);
        ui.ids.push_u64(split_id.0);
        let div_name = if self.vertical {
            "__vsplit_div__"
        } else {
            "__hsplit_div__"
        };
        let div_id = ui.ids.id(div_name);
        let _ = ui.ids.register_interactive(div_id);

        let prev_rect = ui.prev_rects.get(&split_id).copied();
        let (min_ratio, max_ratio) = if let Some(prev) = prev_rect {
            let total = if self.vertical { prev.h } else { prev.w }.max(1.0);
            let lo = (self.min_a_px / total).clamp(0.05, 0.9);
            let hi = (1.0 - self.min_b_px / total).clamp(lo.max(0.1), 0.95);
            if self.min_a_px <= 0.0 && self.min_b_px <= 0.0 {
                (0.1, 0.9)
            } else {
                (lo, hi)
            }
        } else {
            (0.1, 0.9)
        };

        let mut changed = false;
        if ui.double_clicked_id == Some(div_id) {
            let next = self.default_ratio.clamp(min_ratio, max_ratio);
            if (next - *self.ratio).abs() > f32::EPSILON {
                *self.ratio = next;
                changed = true;
            }
        } else if ui.pressed_id == Some(div_id) {
            if let (Some([px, py]), Some(prev)) = (ui.pointer_pos, prev_rect) {
                let raw = if self.vertical {
                    (py - prev.y) / prev.h.max(1.0)
                } else {
                    (px - prev.x) / prev.w.max(1.0)
                };
                let next = raw.clamp(min_ratio, max_ratio);
                if (next - *self.ratio).abs() > f32::EPSILON {
                    *self.ratio = next;
                    changed = true;
                }
            }
        } else if ui.focused_id == Some(div_id) {
            let step = if ui.last_modifiers.shift { 0.01 } else { 0.04 };
            let delta = match (self.vertical, ui.last_key_pressed) {
                (false, Some(Key::Right)) | (true, Some(Key::Down)) => step,
                (false, Some(Key::Left)) | (true, Some(Key::Up)) => -step,
                _ => 0.0,
            };
            if delta != 0.0 {
                let next = (*self.ratio + delta).clamp(min_ratio, max_ratio);
                if (next - *self.ratio).abs() > f32::EPSILON {
                    *self.ratio = next;
                    changed = true;
                }
            }
        }
        *self.ratio = self.ratio.clamp(min_ratio, max_ratio);

        let r_a = *self.ratio;
        let r_b = 1.0 - r_a;
        let div_color = if ui.pressed_id == Some(div_id) {
            self.divider_active_color
                .or(self.divider_hover_color)
                .unwrap_or(ui.theme.primary)
        } else if ui.hovered_id == Some(div_id) || ui.focused_id == Some(div_id) {
            self.divider_hover_color.unwrap_or(ui.theme.primary)
        } else {
            self.divider_color.unwrap_or(ui.theme.border)
        };
        let div_sz = self.divider_size;
        let vertical = self.vertical;

        let axis = if vertical {
            AxisKind::Col
        } else {
            AxisKind::Row
        };
        let mut builder = ui.container_with_id(axis, self.id_label, split_id, |ui| {
            ui.col(first).grow(r_a);
            let mut div = LayoutNode::new_leaf(
                div_id,
                Role::SplitDivider,
                String::from(if vertical {
                    "VSplitDivider"
                } else {
                    "HSplitDivider"
                }),
            );
            if vertical {
                div.style.height = Some(div_sz);
                div.intrinsic_w = 24.0;
                div.intrinsic_h = div_sz;
                div.content_w = 24.0;
                div.content_h = div_sz;
            } else {
                div.style.width = Some(div_sz);
                div.intrinsic_w = div_sz;
                div.intrinsic_h = 24.0;
                div.content_w = div_sz;
                div.content_h = 24.0;
            }
            div.style.bg = Some(div_color);
            div.semantic_value = Some(format!("{r_a:.2}"));
            div.focusable = true;
            div.hit_testable = true;
            let div_idx = ui.alloc_node(div, true);
            ui.extra_mut(div_idx).cursor = Some(if vertical {
                CursorIcon::ResizeV
            } else {
                CursorIcon::ResizeH
            });
            ui.col(second).grow(r_b);
        });
        builder.ui.ids.pop_id();
        builder.changed = changed;
        builder
    }
}

/// Configure-before-build dropdown selector widget.
pub struct Dropdown<'a> {
    id_label: &'a str,
    selected: &'a mut usize,
    options: &'a [&'a str],
    style: DropdownStyle,
    enabled: bool,
}

impl<'a> Dropdown<'a> {
    /// Creates a dropdown bound to `selected` over `options`.
    pub fn new(id_label: &'a str, selected: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self {
            id_label,
            selected,
            options,
            style: DropdownStyle::default(),
            enabled: true,
        }
    }

    /// Sets popup and item styling overrides.
    pub fn style(mut self, style: DropdownStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets whether this dropdown is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this dropdown with default item rows.
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let b = ui.dropdown_styled(self.id_label, self.selected, self.options, &self.style);
        if !self.enabled {
            b.enabled(false)
        } else {
            b
        }
    }

    /// Emits this dropdown with a custom row renderer `item_fn(ui, index, label, is_selected)`.
    pub fn show_with<F>(self, ui: &mut UiContext, item_fn: F) -> StyleBuilder<'_>
    where
        F: FnMut(&mut UiContext, usize, &str, bool),
    {
        let b = ui.dropdown_with(
            self.id_label,
            self.selected,
            self.options,
            &self.style,
            item_fn,
        );
        if !self.enabled {
            b.enabled(false)
        } else {
            b
        }
    }
}

/// Configure-before-build searchable combobox widget.
pub struct Combobox<'a> {
    id_label: &'a str,
    selected: &'a mut usize,
    query: &'a mut TextEditState,
    options: &'a [&'a str],
    style: DropdownStyle,
    enabled: bool,
}

impl<'a> Combobox<'a> {
    /// Creates a searchable combobox bound to `selected` and `query`.
    pub fn new(
        id_label: &'a str,
        selected: &'a mut usize,
        query: &'a mut TextEditState,
        options: &'a [&'a str],
    ) -> Self {
        Self {
            id_label,
            selected,
            query,
            options,
            style: DropdownStyle::default(),
            enabled: true,
        }
    }

    /// Sets popup and item styling overrides.
    pub fn style(mut self, style: DropdownStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets whether this combobox is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this combobox with default item rows.
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let b = ui.combobox_styled(
            self.id_label,
            self.selected,
            self.query,
            self.options,
            &self.style,
        );
        if !self.enabled {
            b.enabled(false)
        } else {
            b
        }
    }

    /// Emits this combobox with custom item row rendering.
    pub fn show_with<F>(self, ui: &mut UiContext, item_fn: F) -> StyleBuilder<'_>
    where
        F: FnMut(&mut UiContext, usize, &str, bool, bool),
    {
        let b = ui.combobox_with(
            self.id_label,
            self.selected,
            self.query,
            self.options,
            &self.style,
            item_fn,
        );
        if !self.enabled {
            b.enabled(false)
        } else {
            b
        }
    }
}

/// Configure-before-build single-key keybind capture row widget.
pub struct Keybind<'a> {
    label: &'a str,
    key: &'a mut Key,
    button_w: Option<f32>,
    button_bg: Option<Color>,
    button_fg: Option<Color>,
    capturing_bg: Option<Color>,
    capturing_fg: Option<Color>,
    style: Option<BoxStyle>,
    enabled: bool,
}

impl<'a> Keybind<'a> {
    /// Creates a keybind capture widget bound to `key`.
    pub fn new(label: &'a str, key: &'a mut Key) -> Self {
        Self {
            label,
            key,
            button_w: None,
            button_bg: None,
            button_fg: None,
            capturing_bg: None,
            capturing_fg: None,
            style: None,
            enabled: true,
        }
    }

    /// Overrides the capture button width in logical points.
    pub fn button_w(mut self, width: f32) -> Self {
        self.button_w = Some(width.max(24.0));
        self
    }

    /// Overrides the idle capture button background color.
    pub fn button_bg(mut self, color: Color) -> Self {
        self.button_bg = Some(color);
        self
    }

    /// Overrides the idle capture button text color.
    pub fn button_fg(mut self, color: Color) -> Self {
        self.button_fg = Some(color);
        self
    }

    /// Overrides the capture button background color while awaiting key input.
    pub fn capturing_bg(mut self, color: Color) -> Self {
        self.capturing_bg = Some(color);
        self
    }

    /// Overrides the capture button text color while awaiting key input.
    pub fn capturing_fg(mut self, color: Color) -> Self {
        self.capturing_fg = Some(color);
        self
    }

    /// Applies a [`BoxStyle`] to the outer keybind row container.
    pub fn style(mut self, style: BoxStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Sets whether this keybind capture widget is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this keybind capture row into `ui` and returns its [`StyleBuilder`] (with `.changed()`).
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let id = ui.ids.id(self.label);
        let effective_enabled = self.enabled && ui.is_scope_enabled();
        let disabled_prev = !effective_enabled || ui.prev_disabled_ids.contains(&id);
        let mut changed = false;
        if let Some((cap_id, new_key)) = ui.captured_key {
            if cap_id == id && !disabled_prev {
                *self.key = new_key;
                ui.captured_key = None;
                changed = true;
            }
        }

        let capturing = !disabled_prev && ui.capturing_keybind_id == Some(id);
        let key_text = if capturing {
            String::from("Press key...")
        } else {
            super::controls::format_key_name(*self.key)
        };

        let surface = ui.theme.surface;
        let border = ui.theme.border;
        let radius = ui.theme.radius;
        let surface_alt = ui.theme.surface_alt;
        let primary = ui.theme.primary;
        let on_primary = ui.theme.on_primary;
        let text_col = ui.theme.text;
        let btn_w = self.button_w.unwrap_or(if capturing { 92.0 } else { 64.0 });
        let btn_bg = if capturing {
            self.capturing_bg.unwrap_or(primary)
        } else {
            self.button_bg.unwrap_or(surface_alt)
        };
        let btn_fg = if capturing {
            self.capturing_fg.unwrap_or(on_primary)
        } else {
            self.button_fg.unwrap_or(text_col)
        };
        let label = self.label;
        let mut entered_capture = false;

        let mut builder = ui
            .row(|ui| {
                ui.txt(label).fg(text_col).grow(1.0);
                let mut resp = ui
                    .btn(&key_text)
                    .w(btn_w)
                    .h(30.0)
                    .px(0.0)
                    .py(0.0)
                    .bg(btn_bg)
                    .fg(btn_fg)
                    .r(6.0);
                if !effective_enabled {
                    resp = resp.enabled(false);
                }
                if !disabled_prev && resp.clicked() {
                    entered_capture = true;
                }
            })
            .p(12.0)
            .gap(10.0)
            .bg(surface)
            .bd(1.0, border)
            .r(radius);

        if let Some(ref st) = self.style {
            builder = builder.apply(st);
        }
        if !effective_enabled {
            builder = builder.enabled(false);
        }
        if entered_capture {
            builder.ui.capturing_keybind_id = Some(id);
        }
        builder.changed = changed;
        builder
    }
}

/// Configure-before-build chorded shortcut capture row widget (`Ctrl`/`Shift`/`Alt`/`Super` + `Key`).
pub struct KeybindChord<'a> {
    label: &'a str,
    mods: &'a mut Modifiers,
    key: &'a mut Key,
    button_w: Option<f32>,
    button_bg: Option<Color>,
    button_fg: Option<Color>,
    capturing_bg: Option<Color>,
    capturing_fg: Option<Color>,
    style: Option<BoxStyle>,
    enabled: bool,
}

impl<'a> KeybindChord<'a> {
    /// Creates a chorded shortcut capture widget bound to `mods` and `key`.
    pub fn new(label: &'a str, mods: &'a mut Modifiers, key: &'a mut Key) -> Self {
        Self {
            label,
            mods,
            key,
            button_w: None,
            button_bg: None,
            button_fg: None,
            capturing_bg: None,
            capturing_fg: None,
            style: None,
            enabled: true,
        }
    }

    /// Overrides the capture button width in logical points.
    pub fn button_w(mut self, width: f32) -> Self {
        self.button_w = Some(width.max(24.0));
        self
    }

    /// Overrides the idle capture button background color.
    pub fn button_bg(mut self, color: Color) -> Self {
        self.button_bg = Some(color);
        self
    }

    /// Overrides the idle capture button text color.
    pub fn button_fg(mut self, color: Color) -> Self {
        self.button_fg = Some(color);
        self
    }

    /// Overrides the capture button background color while awaiting chord input.
    pub fn capturing_bg(mut self, color: Color) -> Self {
        self.capturing_bg = Some(color);
        self
    }

    /// Overrides the capture button text color while awaiting chord input.
    pub fn capturing_fg(mut self, color: Color) -> Self {
        self.capturing_fg = Some(color);
        self
    }

    /// Applies a [`BoxStyle`] to the outer keybind chord row container.
    pub fn style(mut self, style: BoxStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Sets whether this chorded keybind widget is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this chorded keybind capture row into `ui` and returns its [`StyleBuilder`] (with `.changed()`).
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let id = ui.ids.id(self.label);
        let effective_enabled = self.enabled && ui.is_scope_enabled();
        let disabled_prev = !effective_enabled || ui.prev_disabled_ids.contains(&id);
        let mut changed = false;
        if let Some((cap_id, new_mods, new_key)) = ui.captured_chord {
            if cap_id == id && !disabled_prev {
                *self.mods = new_mods;
                *self.key = new_key;
                ui.captured_chord = None;
                ui.captured_key = None;
                changed = true;
            }
        }

        let capturing = !disabled_prev && ui.capturing_keybind_id == Some(id);
        let key_text = if capturing {
            String::from("Press keys...")
        } else {
            super::controls::format_chord_name(*self.mods, *self.key)
        };

        let surface = ui.theme.surface;
        let border = ui.theme.border;
        let radius = ui.theme.radius;
        let surface_alt = ui.theme.surface_alt;
        let primary = ui.theme.primary;
        let on_primary = ui.theme.on_primary;
        let text_col = ui.theme.text;
        let button_w = self.button_w;
        let btn_bg = if capturing {
            self.capturing_bg.unwrap_or(primary)
        } else {
            self.button_bg.unwrap_or(surface_alt)
        };
        let btn_fg = if capturing {
            self.capturing_fg.unwrap_or(on_primary)
        } else {
            self.button_fg.unwrap_or(text_col)
        };
        let label = self.label;
        let mut entered_capture = false;

        let mut builder = ui
            .row(|ui| {
                ui.txt(label).fg(text_col).grow(1.0);
                let mut resp = ui
                    .btn(&key_text)
                    .h(30.0)
                    .px(10.0)
                    .py(0.0)
                    .bg(btn_bg)
                    .fg(btn_fg)
                    .r(6.0);
                if let Some(w) = button_w {
                    resp = resp.w(w);
                } else {
                    resp = resp.min_w(if capturing { 104.0 } else { 76.0 });
                }
                if !effective_enabled {
                    resp = resp.enabled(false);
                }
                if !disabled_prev && resp.clicked() {
                    entered_capture = true;
                }
            })
            .p(12.0)
            .gap(10.0)
            .bg(surface)
            .bd(1.0, border)
            .r(radius);

        if let Some(ref st) = self.style {
            builder = builder.apply(st);
        }
        if !effective_enabled {
            builder = builder.enabled(false);
        }
        if entered_capture {
            builder.ui.capturing_keybind_id = Some(id);
        }
        builder.changed = changed;
        builder
    }
}

/// Visual and layout overrides for [`ColorPicker`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorPickerStyle {
    /// Total popover card width in logical points (defaults to `sv_size + 24.0`, or `204.0`).
    pub popover_width: Option<f32>,
    /// Saturation/value plane height (and default width when `popover_width` is unset) in logical points.
    pub sv_size: Option<f32>,
    /// Height of the hue and alpha slider bars in logical points (defaults to `14.0`).
    pub bar_height: Option<f32>,
    /// Popover background fill color (defaults to `theme.surface`).
    pub popover_bg: Option<Color>,
    /// Popover border `(width, color)` (defaults to `(1.0, theme.border)`).
    pub popover_bd: Option<(f32, Color)>,
    /// Popover corner radius in logical points (defaults to `theme.radius`).
    pub popover_radius: Option<f32>,
    /// Popover drop shadow `(blur_radius, color)` (defaults to `(14.0, rgba(0, 0, 0, 130))`).
    pub popover_shadow: Option<(f32, Color)>,
    /// Shows or hides the alpha slider bar and alpha hex channel (defaults to `true`).
    pub show_alpha: Option<bool>,
    /// Square swatch preview size in logical points inside the trigger button (defaults to `20.0 x 16.0`).
    pub swatch_size: Option<f32>,
}

impl ColorPickerStyle {
    /// Creates a default [`ColorPickerStyle`] inheriting values from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the popover width in logical points.
    pub fn popover_width(mut self, width: f32) -> Self {
        self.popover_width = Some(width.max(120.0));
        self
    }

    /// Sets the saturation/value plane size in logical points.
    pub fn sv_size(mut self, size: f32) -> Self {
        self.sv_size = Some(size.max(48.0));
        self
    }

    /// Sets the hue and alpha slider bar height in logical points.
    pub fn bar_height(mut self, height: f32) -> Self {
        self.bar_height = Some(height.max(6.0));
        self
    }

    /// Overrides the popover background fill color.
    pub fn popover_bg(mut self, color: Color) -> Self {
        self.popover_bg = Some(color);
        self
    }

    /// Overrides the popover border width and color.
    pub fn popover_bd(mut self, width: f32, color: Color) -> Self {
        self.popover_bd = Some((width.max(0.0), color));
        self
    }

    /// Overrides the popover corner radius in logical points.
    pub fn popover_radius(mut self, radius: f32) -> Self {
        self.popover_radius = Some(radius.max(0.0));
        self
    }

    /// Overrides the popover drop shadow `(blur_radius, color)`.
    pub fn popover_shadow(mut self, blur: f32, color: Color) -> Self {
        self.popover_shadow = Some((blur.max(0.0), color));
        self
    }

    /// Controls whether the alpha slider bar is shown.
    pub fn show_alpha(mut self, show: bool) -> Self {
        self.show_alpha = Some(show);
        self
    }

    /// Overrides the square trigger swatch preview size in logical points.
    pub fn swatch_size(mut self, size: f32) -> Self {
        self.swatch_size = Some(size.max(8.0));
        self
    }
}

/// Configure-before-build color picker widget.
pub struct ColorPicker<'a> {
    id_label: &'a str,
    color: &'a mut Color,
    style: ColorPickerStyle,
    enabled: bool,
}

impl<'a> ColorPicker<'a> {
    /// Creates a color picker swatch and popover bound to `color`.
    pub fn new(id_label: &'a str, color: &'a mut Color) -> Self {
        Self {
            id_label,
            color,
            style: ColorPickerStyle::default(),
            enabled: true,
        }
    }

    /// Sets popover and swatch visual overrides via [`ColorPickerStyle`].
    pub fn style(mut self, style: ColorPickerStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets whether this color picker is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this color picker into `ui`.
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let b = ui.color_picker_styled(self.id_label, self.color, &self.style);
        if !self.enabled {
            b.enabled(false)
        } else {
            b
        }
    }
}

impl crate::ui::context::Widget for Button<'_> {
    type Response<'u> = ButtonResponse<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Button::show(self, ui)
    }
}

impl crate::ui::context::Widget for Toggle<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Toggle::show(self, ui)
    }
}

impl crate::ui::context::Widget for Checkbox<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Checkbox::show(self, ui)
    }
}

impl crate::ui::context::Widget for Radio<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Radio::show(self, ui)
    }
}

impl crate::ui::context::Widget for RadioGroup<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        RadioGroup::show(self, ui)
    }
}

impl crate::ui::context::Widget for Slider<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Slider::show(self, ui)
    }
}

impl crate::ui::context::Widget for RangeSlider<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        RangeSlider::show(self, ui)
    }
}

impl<T: Numeric> crate::ui::context::Widget for NumberInput<'_, T> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        NumberInput::show(self, ui)
    }
}

impl crate::ui::context::Widget for Dropdown<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Dropdown::show(self, ui)
    }
}

impl crate::ui::context::Widget for Combobox<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Combobox::show(self, ui)
    }
}

impl crate::ui::context::Widget for Keybind<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Keybind::show(self, ui)
    }
}

impl crate::ui::context::Widget for KeybindChord<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        KeybindChord::show(self, ui)
    }
}

impl crate::ui::context::Widget for ColorPicker<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        ColorPicker::show(self, ui)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ColorPicker, ColorPickerStyle, Keybind, KeybindChord, NumberInput, Radio, RadioGroup,
        SplitPane,
    };
    use crate::ui::context::{BoxStyle, UiContext};
    use crate::ui::draw::DrawCmd;
    use crate::ui::types::{Color, Key, Modifiers, PointerButton, RectShape};

    #[test]
    fn split_pane_divider_idle_hover_and_active_color_overrides() {
        let mut ui = UiContext::new();
        let mut ratio = 0.5_f32;
        let idle = Color::from_hex(0x112233);
        let hover = Color::from_hex(0x445566);
        let active = Color::from_hex(0x778899);

        let run = |ui: &mut UiContext, r: &mut f32| {
            ui.begin_frame(400.0, 200.0, 1.0);
            SplitPane::horizontal("sp_col", r)
                .divider_color(idle)
                .divider_hover_color(hover)
                .divider_active_color(active)
                .show(
                    ui,
                    |ui| {
                        ui.txt("A");
                    },
                    |ui| {
                        ui.txt("B");
                    },
                )
                .w(400.0)
                .h(200.0);
            ui.end_frame();
        };

        run(&mut ui, &mut ratio);
        assert!(ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Rect { bg, .. } if *bg == idle)));

        let div_bounds = ui
            .semantics()
            .iter()
            .find(|n| n.label == "HSplitDivider")
            .expect("divider present")
            .bounds;

        ui.on_pointer_move(div_bounds.x + 2.0, div_bounds.y + 10.0);
        run(&mut ui, &mut ratio);
        assert!(ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Rect { bg, .. } if *bg == hover)));

        ui.on_pointer_down(PointerButton::Left);
        run(&mut ui, &mut ratio);
        assert!(ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Rect { bg, .. } if *bg == active)));
        ui.on_pointer_up(PointerButton::Left);
    }

    #[test]
    fn radio_and_radio_group_style_overrides_and_horizontal_layout() {
        let mut ui = UiContext::new();
        let mut selected = 0usize;
        let ring_bg = Color::from_hex(0x121820);
        let ring_border = Color::from_hex(0x556677);
        let active_col = Color::from_hex(0xF43F5E);

        let run = |ui: &mut UiContext, sel: &mut usize| -> bool {
            ui.begin_frame(400.0, 200.0, 1.0);
            let chg = ui
                .add(
                    RadioGroup::new("size_rg", sel, &["S", "M", "L"])
                        .horizontal(true)
                        .gap(16.0)
                        .ring_size(18.0)
                        .ring_bg(ring_bg)
                        .ring_border(ring_border)
                        .active_color(active_col)
                        .dot_size(8.0)
                        .fg(Color::WHITE)
                        .font_size(13.0)
                        .enabled(true),
                )
                .changed();
            ui.add(
                Radio::new("Solo", false)
                    .ring_bg(ring_bg)
                    .ring_border(ring_border)
                    .active_color(active_col)
                    .dot_size(6.0),
            );
            ui.end_frame();
            chg
        };

        run(&mut ui, &mut selected);

        let has_ring_bg = ui.draw_list().base_cmds.iter().any(|c| {
            matches!(
                c,
                DrawCmd::Rect {
                    bg,
                    border_color,
                    shape: RectShape::Circle,
                    ..
                } if *bg == ring_bg && *border_color == ring_border
            )
        });
        assert!(
            has_ring_bg,
            "expected unselected radio ring_bg and ring_border"
        );

        let has_active_dot = ui.draw_list().base_cmds.iter().any(|c| {
            matches!(
                c,
                DrawCmd::Rect {
                    rect,
                    bg,
                    shape: RectShape::Circle,
                    ..
                } if *bg == active_col && (rect.w - 8.0).abs() < 0.5
            )
        });
        assert!(
            has_active_dot,
            "expected selected radio dot_size 8 and active_color"
        );

        let s_rect = ui
            .semantics()
            .iter()
            .find(|n| n.label == "S")
            .expect("S radio")
            .bounds;
        let m_rect = ui
            .semantics()
            .iter()
            .find(|n| n.label == "M")
            .expect("M radio")
            .bounds;
        assert!(
            m_rect.x >= s_rect.x + s_rect.w + 15.0 && (m_rect.y - s_rect.y).abs() < 2.0,
            "expected horizontal RadioGroup with gap 16: s={s_rect:?}, m={m_rect:?}"
        );

        ui.on_pointer_move(m_rect.x + 6.0, m_rect.y + 6.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        let changed = run(&mut ui, &mut selected);
        assert!(changed);
        assert_eq!(selected, 1);
    }

    #[test]
    fn number_input_stepper_and_affix_overrides() {
        let mut ui = UiContext::new();
        let mut val = 10_i32;
        let step_bg = Color::from_hex(0x2A1A3A);
        let step_fg = Color::from_hex(0xE9D5FF);
        let affix_fg = Color::from_hex(0x38BDF8);

        ui.begin_frame(400.0, 200.0, 1.0);
        ui.add(
            NumberInput::new("count", &mut val, 0..=100)
                .prefix("Qty")
                .suffix("pcs")
                .stepper_bg(step_bg)
                .stepper_fg(step_fg)
                .stepper_size(24.0, 22.0)
                .input_height(22.0)
                .affix_fg(affix_fg),
        );
        ui.end_frame();

        let has_stepper_rect = ui.draw_list().base_cmds.iter().any(|c| {
            matches!(
                c,
                DrawCmd::Rect { rect, bg, .. }
                    if *bg == step_bg && (rect.w - 24.0).abs() < 0.5 && (rect.h - 22.0).abs() < 0.5
            )
        });
        assert!(
            has_stepper_rect,
            "expected custom stepper_bg and stepper_size"
        );

        let has_step_fg = ui.draw_list().base_cmds.iter().any(
            |c| matches!(c, DrawCmd::Text { text, color, .. } if text == "+" && *color == step_fg),
        );
        assert!(has_step_fg, "expected custom stepper_fg");

        let has_prefix_fg = ui.draw_list().base_cmds.iter().any(|c| {
            matches!(c, DrawCmd::Text { text, color, .. } if text == "Qty" && *color == affix_fg)
        });
        let has_suffix_fg = ui.draw_list().base_cmds.iter().any(|c| {
            matches!(c, DrawCmd::Text { text, color, .. } if text == "pcs" && *color == affix_fg)
        });
        assert!(
            has_prefix_fg && has_suffix_fg,
            "expected custom affix_fg on prefix and suffix"
        );
    }

    #[test]
    fn keybind_and_keybind_chord_builder_overrides_and_capture() {
        let mut ui = UiContext::new();
        let mut key = Key::Char('g');
        let mut mods = Modifiers {
            ctrl: true,
            ..Modifiers::default()
        };
        let mut chord_key = Key::Char('s');
        let btn_bg = Color::from_hex(0x203040);
        let btn_fg = Color::from_hex(0xFFEEAA);
        let cap_bg = Color::from_hex(0xAA2244);
        let cap_fg = Color::from_hex(0xFFFFFF);
        let card_bg = Color::from_hex(0x14181E);

        let run = |ui: &mut UiContext, k: &mut Key, m: &mut Modifiers, ck: &mut Key| {
            ui.begin_frame(420.0, 260.0, 1.0);
            ui.add(
                Keybind::new("Interact", k)
                    .button_w(88.0)
                    .button_bg(btn_bg)
                    .button_fg(btn_fg)
                    .capturing_bg(cap_bg)
                    .capturing_fg(cap_fg)
                    .style(BoxStyle::new().bg(card_bg))
                    .enabled(true),
            );
            ui.add(
                KeybindChord::new("Save", m, ck)
                    .button_w(120.0)
                    .button_bg(btn_bg)
                    .button_fg(btn_fg)
                    .capturing_bg(cap_bg)
                    .capturing_fg(cap_fg)
                    .style(BoxStyle::new().bg(card_bg))
                    .enabled(true),
            );
            ui.end_frame();
        };

        run(&mut ui, &mut key, &mut mods, &mut chord_key);
        assert!(ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Rect { bg, .. } if *bg == card_bg)));
        assert!(ui.draw_list().base_cmds.iter().any(|c| {
            matches!(
                c,
                DrawCmd::Rect { rect, bg, .. } if *bg == btn_bg && (rect.w - 88.0).abs() < 0.5
            )
        }));
        assert!(ui.draw_list().base_cmds.iter().any(|c| {
            matches!(c, DrawCmd::Text { text, color, .. } if text == "G" && *color == btn_fg)
        }));

        // Click Interact button to enter capturing state and check capturing colors.
        let btn_rect = ui
            .semantics()
            .iter()
            .find(|n| n.label == "G")
            .expect("G button")
            .bounds;
        ui.on_pointer_move(btn_rect.x + 8.0, btn_rect.y + 8.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        run(&mut ui, &mut key, &mut mods, &mut chord_key);
        run(&mut ui, &mut key, &mut mods, &mut chord_key);
        assert!(ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Rect { bg, .. } if *bg == cap_bg)));
        assert!(ui.draw_list().base_cmds.iter().any(|c| {
            matches!(c, DrawCmd::Text { text, color, .. } if text == "Press key..." && *color == cap_fg)
        }));

        ui.on_key_down(Key::Char('f'), Modifiers::default());
        run(&mut ui, &mut key, &mut mods, &mut chord_key);
        assert_eq!(key, Key::Char('f'));
    }

    #[test]
    fn color_picker_style_overrides_swatch_popover_and_hides_alpha() {
        let mut ui = UiContext::new();
        let mut color = Color::from_hex(0x3B82F6);
        let pop_bg = Color::from_hex(0x181C24);
        let pop_bd = Color::from_hex(0x60A5FA);
        let pop_sh = Color::rgba(5, 10, 20, 180);

        let style = ColorPickerStyle::new()
            .popover_width(240.0)
            .sv_size(140.0)
            .bar_height(18.0)
            .popover_bg(pop_bg)
            .popover_bd(2.0, pop_bd)
            .popover_radius(12.0)
            .popover_shadow(18.0, pop_sh)
            .show_alpha(false)
            .swatch_size(24.0);

        let run = |ui: &mut UiContext, col: &mut Color| {
            ui.begin_frame(500.0, 420.0, 1.0);
            ui.add(ColorPicker::new("accent_cp", col).style(style.clone()));
            ui.end_frame();
        };

        run(&mut ui, &mut color);

        // Verify custom square swatch_size = 24x24.
        let has_swatch = ui.draw_list().base_cmds.iter().any(|c| {
            matches!(
                c,
                DrawCmd::Rect { rect, bg, .. }
                    if *bg == color && (rect.w - 24.0).abs() < 0.5 && (rect.h - 24.0).abs() < 0.5
            )
        });
        assert!(has_swatch, "expected custom 24x24 swatch_size");

        // Open color picker popover.
        let trig = ui
            .prev_rect_by_label("accent_cp")
            .expect("color picker trigger rect");
        ui.on_pointer_move(trig.x + 10.0, trig.y + 10.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        run(&mut ui, &mut color);

        let has_pop = ui.draw_list().overlay_cmds.iter().any(|c| {
            matches!(
                c,
                DrawCmd::Rect {
                    rect,
                    bg,
                    border_width,
                    border_color,
                    radius,
                    shadow_blur,
                    shadow_color,
                    ..
                } if *bg == pop_bg
                    && (rect.w - 240.0).abs() < 0.5
                    && (*border_width - 2.0).abs() < 0.1
                    && *border_color == pop_bd
                    && (*radius - 12.0).abs() < 0.1
                    && (*shadow_blur - 18.0).abs() < 0.1
                    && *shadow_color == pop_sh
            )
        });
        assert!(
            has_pop,
            "expected custom ColorPickerStyle popover geometry and colors"
        );

        // Verify alpha bar is omitted when show_alpha = false.
        let has_alpha_node = ui.semantics().iter().any(|n| n.label == "ColorAlpha");
        assert!(
            !has_alpha_node,
            "ColorAlpha should not render when show_alpha is false"
        );
    }
}
