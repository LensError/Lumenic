//! Form widgets: [`SearchInput`], [`FormField`], [`Chip`], [`MultiSelect`], [`TagInput`], [`Alert`], and
//! [`InlineEdit`].

use super::*;
use crate::sys::id::WidgetId;
use crate::ui::context::{shift_color_luminance, BoxStyle, Widget};
use core::f32::consts::TAU;

const SEARCH_INPUT: &str = "__search_input__";
const SEARCH_CLEAR: &str = "__search_clear__";
const CHIP_REMOVE: &str = "__chip_remove__";
const MS_POPUP: &str = "__multiselect_popup__";
const MS_SEARCH: &str = "__multiselect_search__";
const TAG_INPUT: &str = "__tag_input__";
const ALERT_CLOSE: &str = "__alert_close__";
const INLINE_INPUT: &str = "__inline_edit_input__";

const SUCCESS_COLOR: Color = Color::from_hex(0x22C55E);
const WARNING_COLOR: Color = Color::from_hex(0xF59E0B);
const ERROR_COLOR: Color = Color::from_hex(0xEF4444);

fn stroke_w(size: f32) -> f32 {
    (1.6 / size.max(6.0)).clamp(0.06, 0.2)
}

fn push_ring(out: &mut Vec<StrokeSegment>, c: [f32; 2], r: f32, n: u32, width: f32, color: Color) {
    let n_f = n.max(3) as f32;
    for i in 0..n.max(3) {
        let a0 = (i as f32) / n_f * TAU;
        let a1 = ((i + 1) as f32) / n_f * TAU;
        out.push(StrokeSegment {
            p0: [c[0] + r * a0.cos(), c[1] + r * a0.sin()],
            p1: [c[0] + r * a1.cos(), c[1] + r * a1.sin()],
            width,
            color,
        });
    }
}

fn seg(p0: [f32; 2], p1: [f32; 2], width: f32, color: Color) -> StrokeSegment {
    StrokeSegment {
        p0,
        p1,
        width,
        color,
    }
}

fn magnifier_segments(color: Color, size: f32) -> Vec<StrokeSegment> {
    let w = stroke_w(size) * 1.1;
    let mut out = Vec::with_capacity(13);
    push_ring(&mut out, [0.42, 0.42], 0.26, 12, w, color);
    out.push(seg([0.62, 0.62], [0.86, 0.86], w * 1.2, color));
    out
}

fn cross_segments(color: Color, size: f32, inset: f32) -> Vec<StrokeSegment> {
    let w = stroke_w(size) * 1.1;
    let a = inset;
    let b = 1.0 - inset;
    vec![seg([a, a], [b, b], w, color), seg([b, a], [a, b], w, color)]
}

fn alert_icon_segments(level: AlertLevel, color: Color, size: f32) -> Vec<StrokeSegment> {
    let w = stroke_w(size) * 1.1;
    let mut out = Vec::with_capacity(24);
    match level {
        AlertLevel::Warning => {
            out.push(seg([0.5, 0.1], [0.93, 0.87], w, color));
            out.push(seg([0.93, 0.87], [0.07, 0.87], w, color));
            out.push(seg([0.07, 0.87], [0.5, 0.1], w, color));
            out.push(seg([0.5, 0.38], [0.5, 0.6], w, color));
            out.push(seg([0.5, 0.72], [0.5, 0.725], w * 1.2, color));
        }
        _ => {
            push_ring(&mut out, [0.5, 0.5], 0.42, 16, w, color);
            match level {
                AlertLevel::Info => {
                    out.push(seg([0.5, 0.46], [0.5, 0.72], w, color));
                    out.push(seg([0.5, 0.3], [0.5, 0.305], w * 1.2, color));
                }
                AlertLevel::Success => {
                    out.push(seg([0.3, 0.52], [0.45, 0.66], w, color));
                    out.push(seg([0.45, 0.66], [0.71, 0.37], w, color));
                }
                _ => {
                    out.push(seg([0.36, 0.36], [0.64, 0.64], w, color));
                    out.push(seg([0.64, 0.36], [0.36, 0.64], w, color));
                }
            }
        }
    }
    out
}

fn icon_node(ui: &mut UiContext, id_label: &str, segments: Vec<StrokeSegment>, size: f32) {
    let s = size.max(6.0);
    let cid = ui.ids.id(id_label);
    let mut node = LayoutNode::new_leaf(cid, Role::Container, String::new());
    node.style.width = Some(s);
    node.style.height = Some(s);
    node.payload = NodePayload::Segments {
        segments,
        normalized: true,
    };
    node.intrinsic_w = s;
    node.intrinsic_h = s;
    node.content_w = s;
    node.content_h = s;
    ui.alloc_node(node, true);
}

/// Returns `true` when `id` was clicked or keyboard-activated this frame and was enabled last frame.
fn was_activated(ui: &UiContext, id: WidgetId) -> bool {
    !ui.prev_disabled_ids.contains(&id)
        && (ui.clicked_id == Some(id) || ui.activated_id == Some(id))
}

/// Returns `true` when the first pending key event this frame is an unmodified `key`.
fn first_key_is(ui: &UiContext, key: Key) -> bool {
    ui.pending_key_events
        .first()
        .is_some_and(|&(k, m)| k == key && !m.ctrl && !m.alt && !m.super_key)
}

#[allow(clippy::too_many_arguments)]
fn small_icon_button(
    ui: &mut UiContext,
    id_label: &str,
    icon_label: &str,
    fg: Color,
    hover_bg: Color,
    size: f32,
    radius: f32,
    enabled: bool,
) {
    let b = ui
        .btn_with(id_label, |ui| {
            icon_node(ui, icon_label, cross_segments(fg, size, 0.28), size);
        })
        .bg(Color::TRANSPARENT)
        .hover_bg(hover_bg)
        .p(2.0)
        .gap(0.0)
        .r(radius)
        .no_focus_ring()
        .justify_center()
        .align_center();
    if !enabled {
        let _ = b.enabled(false);
    }
}

/// Visual overrides for [`SearchInput`]; every `None` field inherits from `ui.theme`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchInputStyle {
    /// Field background color (defaults to `theme.surface_alt`).
    pub bg: Option<Color>,
    /// Text color (defaults to `theme.text`).
    pub fg: Option<Color>,
    /// Border width in logical points (defaults to `1.0`).
    pub border_width: Option<f32>,
    /// Border color while unfocused (defaults to `theme.border`).
    pub border_color: Option<Color>,
    /// Border color while hovered (defaults to `theme.text_muted`).
    pub hover_border_color: Option<Color>,
    /// Border color while the input holds focus (defaults to `theme.primary`).
    pub focus_border_color: Option<Color>,
    /// Corner radius in logical points (defaults to `theme.radius`).
    pub radius: Option<f32>,
    /// Horizontal padding in logical points (defaults to `10.0`).
    pub padding_x: Option<f32>,
    /// Gap between icon, text, and clear button in logical points (defaults to `8.0`).
    pub gap: Option<f32>,
    /// Field height in logical points (defaults to `34.0`).
    pub height: Option<f32>,
    /// Font size in logical points (defaults to `theme.font_size`).
    pub font_size: Option<f32>,
    /// Magnifier icon color (defaults to `theme.text_muted`).
    pub icon_color: Option<Color>,
    /// Magnifier icon size in logical points (defaults to `16.0`).
    pub icon_size: Option<f32>,
    /// Placeholder text color (defaults to `theme.text_muted`).
    pub placeholder_color: Option<Color>,
    /// Caret color (defaults to `theme.primary`).
    pub caret_color: Option<Color>,
    /// Text selection highlight color.
    pub selection_bg: Option<Color>,
    /// Clear button icon color (defaults to `theme.text_muted`).
    pub clear_fg: Option<Color>,
    /// Clear button hover background (defaults to `theme.border`).
    pub clear_hover_bg: Option<Color>,
    /// Clear button icon size in logical points (defaults to `14.0`).
    pub clear_size: Option<f32>,
}

impl SearchInputStyle {
    /// Creates an empty style; every unset field inherits from the active theme.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets: field background color (defaults to `theme.surface_alt`).
    pub fn bg(mut self, value: Color) -> Self {
        self.bg = Some(value);
        self
    }

    /// Sets: text color (defaults to `theme.text`).
    pub fn fg(mut self, value: Color) -> Self {
        self.fg = Some(value);
        self
    }

    /// Sets: border width in logical points (defaults to `1.0`).
    pub fn border_width(mut self, value: f32) -> Self {
        self.border_width = Some(value);
        self
    }

    /// Sets: border color while unfocused (defaults to `theme.border`).
    pub fn border_color(mut self, value: Color) -> Self {
        self.border_color = Some(value);
        self
    }

    /// Sets: border color while hovered (defaults to `theme.text_muted`).
    pub fn hover_border_color(mut self, value: Color) -> Self {
        self.hover_border_color = Some(value);
        self
    }

    /// Sets: border color while the input holds focus (defaults to `theme.primary`).
    pub fn focus_border_color(mut self, value: Color) -> Self {
        self.focus_border_color = Some(value);
        self
    }

    /// Sets: corner radius in logical points (defaults to `theme.radius`).
    pub fn radius(mut self, value: f32) -> Self {
        self.radius = Some(value);
        self
    }

    /// Sets: horizontal padding in logical points (defaults to `10.0`).
    pub fn padding_x(mut self, value: f32) -> Self {
        self.padding_x = Some(value);
        self
    }

    /// Sets: gap between icon, text, and clear button in logical points (defaults to `8.0`).
    pub fn gap(mut self, value: f32) -> Self {
        self.gap = Some(value);
        self
    }

    /// Sets: field height in logical points (defaults to `34.0`).
    pub fn height(mut self, value: f32) -> Self {
        self.height = Some(value);
        self
    }

    /// Sets: font size in logical points (defaults to `theme.font_size`).
    pub fn font_size(mut self, value: f32) -> Self {
        self.font_size = Some(value);
        self
    }

    /// Sets: magnifier icon color (defaults to `theme.text_muted`).
    pub fn icon_color(mut self, value: Color) -> Self {
        self.icon_color = Some(value);
        self
    }

    /// Sets: magnifier icon size in logical points (defaults to `16.0`).
    pub fn icon_size(mut self, value: f32) -> Self {
        self.icon_size = Some(value);
        self
    }

    /// Sets: placeholder text color (defaults to `theme.text_muted`).
    pub fn placeholder_color(mut self, value: Color) -> Self {
        self.placeholder_color = Some(value);
        self
    }

    /// Sets: caret color (defaults to `theme.primary`).
    pub fn caret_color(mut self, value: Color) -> Self {
        self.caret_color = Some(value);
        self
    }

    /// Sets: text selection highlight color.
    pub fn selection_bg(mut self, value: Color) -> Self {
        self.selection_bg = Some(value);
        self
    }

    /// Sets: clear button icon color (defaults to `theme.text_muted`).
    pub fn clear_fg(mut self, value: Color) -> Self {
        self.clear_fg = Some(value);
        self
    }

    /// Sets: clear button hover background (defaults to `theme.border`).
    pub fn clear_hover_bg(mut self, value: Color) -> Self {
        self.clear_hover_bg = Some(value);
        self
    }

    /// Sets: clear button icon size in logical points (defaults to `14.0`).
    pub fn clear_size(mut self, value: f32) -> Self {
        self.clear_size = Some(value);
        self
    }
}

/// Result of emitting a [`SearchInput`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchInputResponse {
    /// The query text changed this frame (typing or clearing).
    pub changed: bool,
    /// `Enter` was pressed while the input held focus.
    pub submitted: bool,
    /// The trailing clear button was activated and the query was emptied.
    pub cleared: bool,
    /// The text field holds keyboard focus.
    pub focused: bool,
}

/// Configure-before-build single-line search field with a leading magnifier icon and a trailing
/// clear button shown while the query is non-empty.
pub struct SearchInput<'a> {
    id_label: &'a str,
    state: &'a mut TextEditState,
    placeholder: Option<&'a str>,
    enabled: bool,
    width: Option<f32>,
    style: SearchInputStyle,
}

impl<'a> SearchInput<'a> {
    /// Creates a search field bound to `state`.
    pub fn new(id_label: &'a str, state: &'a mut TextEditState) -> Self {
        Self {
            id_label,
            state,
            placeholder: None,
            enabled: true,
            width: None,
            style: SearchInputStyle::default(),
        }
    }

    /// Sets placeholder hint text shown while empty.
    pub fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = Some(text);
        self
    }

    /// Sets whether the field is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Sets an explicit field width in logical points (defaults to `240.0`).
    pub fn w(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Replaces all visual overrides with `style`.
    pub fn style(mut self, style: SearchInputStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the search field into `ui`.
    pub fn show(self, ui: &mut UiContext) -> SearchInputResponse {
        let id = ui.ids.id(self.id_label);
        ui.ids.push_u64(id.0);
        let input_id = ui.ids.id(SEARCH_INPUT);
        let clear_id = ui.ids.id(SEARCH_CLEAR);
        ui.ids.pop_id();
        let enabled = self.enabled && ui.is_scope_enabled() && !ui.prev_disabled_ids.contains(&id);
        let state = self.state;

        let mut cleared = false;
        if enabled {
            if !state.is_empty() && was_activated(ui, clear_id) {
                state.set_text("");
                cleared = true;
                ui.consume_click();
                ui.focused_id = Some(input_id);
                ui.mark_dirty();
            } else if ui.clicked_id == Some(id) {
                ui.focused_id = Some(input_id);
                ui.mark_dirty();
            }
        }

        let theme = ui.theme;
        let st = &self.style;
        let focused = enabled && ui.focused_id == Some(input_id);
        let hovered = enabled && ui.hovered_id.is_some_and(|h| h == id || h == input_id);
        let fg = st.fg.unwrap_or(theme.text);
        let icon_size = st.icon_size.unwrap_or(16.0);
        let icon_col = st.icon_color.unwrap_or(theme.text_muted);
        let clear_fg = st.clear_fg.unwrap_or(theme.text_muted);
        let clear_hover = st.clear_hover_bg.unwrap_or(theme.border);
        let clear_size = st.clear_size.unwrap_or(14.0);
        let font_size = st.font_size.unwrap_or(theme.font_size);
        let radius = st.radius.unwrap_or(theme.radius);
        let border_col = if focused {
            st.focus_border_color.unwrap_or(theme.primary)
        } else if hovered {
            st.hover_border_color.unwrap_or(theme.text_muted)
        } else {
            st.border_color.unwrap_or(theme.border)
        };
        let placeholder = self.placeholder;

        let mut changed = false;
        let mut submitted = false;
        let b = ui.container_with_id(AxisKind::Row, self.id_label, id, |ui| {
            icon_node(
                ui,
                "__search_icon__",
                magnifier_segments(icon_col, icon_size),
                icon_size,
            );
            let mut ti = TextInput::new(SEARCH_INPUT, &mut *state).enabled(enabled);
            if let Some(p) = placeholder {
                ti = ti.placeholder(p);
            }
            if let Some(c) = st.placeholder_color {
                ti = ti.placeholder_color(c);
            }
            if let Some(c) = st.caret_color {
                ti = ti.caret_color(c);
            }
            if let Some(c) = st.selection_bg {
                ti = ti.selection_bg(c);
            }
            let r = ti
                .show(ui)
                .no_bg()
                .borderless()
                .no_focus_ring()
                .grow(1.0)
                .px(0.0)
                .py(2.0)
                .fg(fg)
                .sz(font_size);
            changed = r.changed();
            submitted = r.submitted();
            if !state.is_empty() {
                small_icon_button(
                    ui,
                    SEARCH_CLEAR,
                    "__search_clear_icon__",
                    clear_fg,
                    clear_hover,
                    clear_size,
                    (radius - 2.0).max(3.0),
                    enabled,
                );
            }
        });
        let idx = b.node_idx;
        b.ui.nodes[idx].hit_testable = enabled;
        b.ui.extra_mut(idx).cursor = Some(CursorIcon::Text);
        let _ = b
            .bg(st.bg.unwrap_or(theme.surface_alt))
            .bd(st.border_width.unwrap_or(1.0), border_col)
            .r(radius)
            .px(st.padding_x.unwrap_or(10.0))
            .py(0.0)
            .gap(st.gap.unwrap_or(8.0))
            .h(st.height.unwrap_or(34.0))
            .w(self.width.unwrap_or(240.0))
            .align_center();

        SearchInputResponse {
            changed: changed || cleared,
            submitted,
            cleared,
            focused,
        }
    }
}

impl Widget for SearchInput<'_> {
    type Response<'u> = SearchInputResponse;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        SearchInput::show(self, ui)
    }
}

/// Validation state rendered beneath a [`FormField`] with semantic coloring.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum FieldState {
    /// No validation feedback; the helper text (if any) is shown instead.
    #[default]
    Normal,
    /// Positive confirmation message.
    Valid(String),
    /// Non-blocking warning message.
    Warning(String),
    /// Blocking validation error message.
    Error(String),
}

impl FieldState {
    /// Returns the attached message, or `None` for [`FieldState::Normal`].
    pub fn message(&self) -> Option<&str> {
        match self {
            Self::Normal => None,
            Self::Valid(m) | Self::Warning(m) | Self::Error(m) => Some(m.as_str()),
        }
    }

    /// Returns `true` for [`FieldState::Error`].
    pub fn is_error(&self) -> bool {
        matches!(self, Self::Error(_))
    }
}

/// Visual overrides for [`FormField`]; every `None` field inherits from `ui.theme`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FormFieldStyle {
    /// Label text color (defaults to `theme.text`).
    pub label_fg: Option<Color>,
    /// Label font size (defaults to `theme.font_size - 1.0`).
    pub label_size: Option<f32>,
    /// Label font weight (defaults to `600`).
    pub label_weight: Option<u16>,
    /// Required `*` mark color (defaults to the error color).
    pub required_fg: Option<Color>,
    /// Helper text color (defaults to `theme.text_muted`).
    pub helper_fg: Option<Color>,
    /// Helper/status message font size (defaults to `12.0`).
    pub message_size: Option<f32>,
    /// [`FieldState::Valid`] message color (defaults to green `#22C55E`).
    pub valid_color: Option<Color>,
    /// [`FieldState::Warning`] message color (defaults to amber `#F59E0B`).
    pub warning_color: Option<Color>,
    /// [`FieldState::Error`] message color (defaults to red `#EF4444`).
    pub error_color: Option<Color>,
    /// Vertical gap between label, control, and message (defaults to `4.0`).
    pub gap: Option<f32>,
}

impl FormFieldStyle {
    /// Creates an empty style; every unset field inherits from the active theme.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets: label text color (defaults to `theme.text`).
    pub fn label_fg(mut self, value: Color) -> Self {
        self.label_fg = Some(value);
        self
    }

    /// Sets: label font size (defaults to `theme.font_size - 1.0`).
    pub fn label_size(mut self, value: f32) -> Self {
        self.label_size = Some(value);
        self
    }

    /// Sets: label font weight (defaults to `600`).
    pub fn label_weight(mut self, value: u16) -> Self {
        self.label_weight = Some(value);
        self
    }

    /// Sets: required `*` mark color (defaults to the error color).
    pub fn required_fg(mut self, value: Color) -> Self {
        self.required_fg = Some(value);
        self
    }

    /// Sets: helper text color (defaults to `theme.text_muted`).
    pub fn helper_fg(mut self, value: Color) -> Self {
        self.helper_fg = Some(value);
        self
    }

    /// Sets: helper/status message font size (defaults to `12.0`).
    pub fn message_size(mut self, value: f32) -> Self {
        self.message_size = Some(value);
        self
    }

    /// Sets: [`FieldState::Valid`] message color (defaults to green `#22C55E`).
    pub fn valid_color(mut self, value: Color) -> Self {
        self.valid_color = Some(value);
        self
    }

    /// Sets: [`FieldState::Warning`] message color (defaults to amber `#F59E0B`).
    pub fn warning_color(mut self, value: Color) -> Self {
        self.warning_color = Some(value);
        self
    }

    /// Sets: [`FieldState::Error`] message color (defaults to red `#EF4444`).
    pub fn error_color(mut self, value: Color) -> Self {
        self.error_color = Some(value);
        self
    }

    /// Sets: vertical gap between label, control, and message (defaults to `4.0`).
    pub fn gap(mut self, value: f32) -> Self {
        self.gap = Some(value);
        self
    }
}

impl FormFieldStyle {
    /// Resolves the message color for `state`, or `None` for [`FieldState::Normal`].
    pub fn status_color(&self, state: &FieldState) -> Option<Color> {
        match state {
            FieldState::Normal => None,
            FieldState::Valid(_) => Some(self.valid_color.unwrap_or(SUCCESS_COLOR)),
            FieldState::Warning(_) => Some(self.warning_color.unwrap_or(WARNING_COLOR)),
            FieldState::Error(_) => Some(self.error_color.unwrap_or(ERROR_COLOR)),
        }
    }
}

/// Configure-before-build labeled form field wrapper: label, optional required `*`, a child
/// control slot, and helper text or a [`FieldState`] message.
pub struct FormField<'a> {
    label: &'a str,
    required: bool,
    helper: Option<&'a str>,
    state: FieldState,
    width: Option<f32>,
    style: FormFieldStyle,
}

impl<'a> FormField<'a> {
    /// Creates a field with the visible `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            required: false,
            helper: None,
            state: FieldState::Normal,
            width: None,
            style: FormFieldStyle::default(),
        }
    }

    /// Shows a trailing `*` required mark after the label when `true`.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Sets helper text shown beneath the control while the state is [`FieldState::Normal`].
    pub fn helper(mut self, text: &'a str) -> Self {
        self.helper = Some(text);
        self
    }

    /// Sets the validation state; its message replaces the helper text.
    pub fn state(mut self, state: FieldState) -> Self {
        self.state = state;
        self
    }

    /// Sets an explicit field width in logical points.
    pub fn w(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Replaces all visual overrides with `style`.
    pub fn style(mut self, style: FormFieldStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the field column, running `f` to populate the control slot.
    pub fn show<F: FnOnce(&mut UiContext)>(self, ui: &mut UiContext, f: F) -> StyleBuilder<'_> {
        let theme = ui.theme;
        let st = &self.style;
        let label_fg = st.label_fg.unwrap_or(theme.text);
        let label_size = st.label_size.unwrap_or((theme.font_size - 1.0).max(8.0));
        let label_weight = st.label_weight.unwrap_or(600);
        let req_fg = st
            .required_fg
            .unwrap_or_else(|| st.error_color.unwrap_or(ERROR_COLOR));
        let msg_size = st.message_size.unwrap_or(12.0);
        let (msg, msg_col) = match (self.state.message(), st.status_color(&self.state)) {
            (Some(m), Some(c)) if !m.is_empty() => (Some(m), c),
            _ => (self.helper, st.helper_fg.unwrap_or(theme.text_muted)),
        };
        let label = self.label;
        let required = self.required;

        let mut b = ui
            .col(|ui| {
                if !label.is_empty() || required {
                    ui.row(|ui| {
                        ui.txt(label)
                            .fg(label_fg)
                            .sz(label_size)
                            .weight(label_weight);
                        if required {
                            ui.txt("*").fg(req_fg).sz(label_size).weight(label_weight);
                        }
                    })
                    .gap(2.0)
                    .align_center();
                }
                f(ui);
                if let Some(m) = msg {
                    ui.txt(m).fg(msg_col).sz(msg_size).wrap();
                }
            })
            .gap(st.gap.unwrap_or(4.0));
        if let Some(w) = self.width {
            b = b.w(w);
        }
        b
    }
}

/// Visual overrides for [`Chip`] pills (also used by [`MultiSelect`] and [`TagInput`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChipStyle {
    /// Pill background (defaults to `theme.surface_alt`).
    pub bg: Option<Color>,
    /// Pill hover background (defaults to `theme.border`).
    pub hover_bg: Option<Color>,
    /// Label color (defaults to `theme.text`).
    pub fg: Option<Color>,
    /// Background while selected (defaults to `theme.primary`).
    pub selected_bg: Option<Color>,
    /// Label color while selected (defaults to `theme.on_primary`).
    pub selected_fg: Option<Color>,
    /// Border width in logical points (defaults to `1.0`).
    pub border_width: Option<f32>,
    /// Border color (defaults to `theme.border`).
    pub border_color: Option<Color>,
    /// Corner radius in logical points (defaults to `height / 2`, a full pill).
    pub radius: Option<f32>,
    /// Pill height in logical points (defaults to `24.0`).
    pub height: Option<f32>,
    /// Horizontal padding in logical points (defaults to `10.0`, `6.0` right when removable).
    pub padding_x: Option<f32>,
    /// Gap between label and remove button (defaults to `4.0`).
    pub gap: Option<f32>,
    /// Label font size (defaults to `12.0`).
    pub font_size: Option<f32>,
    /// Remove `x` icon color (defaults to the label color).
    pub remove_fg: Option<Color>,
    /// Remove button hover background (defaults to `theme.border`).
    pub remove_hover_bg: Option<Color>,
    /// Remove `x` icon size in logical points (defaults to `12.0`).
    pub remove_size: Option<f32>,
}

impl ChipStyle {
    /// Creates an empty style; every unset field inherits from the active theme.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets: pill background (defaults to `theme.surface_alt`).
    pub fn bg(mut self, value: Color) -> Self {
        self.bg = Some(value);
        self
    }

    /// Sets: pill hover background (defaults to `theme.border`).
    pub fn hover_bg(mut self, value: Color) -> Self {
        self.hover_bg = Some(value);
        self
    }

    /// Sets: label color (defaults to `theme.text`).
    pub fn fg(mut self, value: Color) -> Self {
        self.fg = Some(value);
        self
    }

    /// Sets: background while selected (defaults to `theme.primary`).
    pub fn selected_bg(mut self, value: Color) -> Self {
        self.selected_bg = Some(value);
        self
    }

    /// Sets: label color while selected (defaults to `theme.on_primary`).
    pub fn selected_fg(mut self, value: Color) -> Self {
        self.selected_fg = Some(value);
        self
    }

    /// Sets: border width in logical points (defaults to `1.0`).
    pub fn border_width(mut self, value: f32) -> Self {
        self.border_width = Some(value);
        self
    }

    /// Sets: border color (defaults to `theme.border`).
    pub fn border_color(mut self, value: Color) -> Self {
        self.border_color = Some(value);
        self
    }

    /// Sets: corner radius in logical points (defaults to `height / 2`, a full pill).
    pub fn radius(mut self, value: f32) -> Self {
        self.radius = Some(value);
        self
    }

    /// Sets: pill height in logical points (defaults to `24.0`).
    pub fn height(mut self, value: f32) -> Self {
        self.height = Some(value);
        self
    }

    /// Sets: horizontal padding in logical points (defaults to `10.0`, `6.0` right when removable).
    pub fn padding_x(mut self, value: f32) -> Self {
        self.padding_x = Some(value);
        self
    }

    /// Sets: gap between label and remove button (defaults to `4.0`).
    pub fn gap(mut self, value: f32) -> Self {
        self.gap = Some(value);
        self
    }

    /// Sets: label font size (defaults to `12.0`).
    pub fn font_size(mut self, value: f32) -> Self {
        self.font_size = Some(value);
        self
    }

    /// Sets: remove `x` icon color (defaults to the label color).
    pub fn remove_fg(mut self, value: Color) -> Self {
        self.remove_fg = Some(value);
        self
    }

    /// Sets: remove button hover background (defaults to `theme.border`).
    pub fn remove_hover_bg(mut self, value: Color) -> Self {
        self.remove_hover_bg = Some(value);
        self
    }

    /// Sets: remove `x` icon size in logical points (defaults to `12.0`).
    pub fn remove_size(mut self, value: f32) -> Self {
        self.remove_size = Some(value);
        self
    }
}

/// Result of emitting a [`Chip`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChipResponse {
    /// The pill body was clicked or keyboard-activated.
    pub clicked: bool,
    /// The trailing remove `x` was clicked or keyboard-activated.
    pub removed: bool,
}

#[allow(clippy::too_many_arguments)]
fn chip_impl(
    ui: &mut UiContext,
    id_label: &str,
    label: &str,
    removable: bool,
    selected: bool,
    enabled: bool,
    st: &ChipStyle,
) -> ChipResponse {
    let id = ui.ids.id(id_label);
    ui.ids.push_u64(id.0);
    let remove_id = ui.ids.id(CHIP_REMOVE);
    ui.ids.pop_id();
    let enabled = enabled && ui.is_scope_enabled();
    let removed = enabled && removable && was_activated(ui, remove_id);
    if removed {
        ui.consume_click();
    }

    let theme = ui.theme;
    let h = st.height.unwrap_or(24.0);
    let fg = if selected {
        st.selected_fg.unwrap_or(theme.on_primary)
    } else {
        st.fg.unwrap_or(theme.text)
    };
    let bg = if selected {
        st.selected_bg.unwrap_or(theme.primary)
    } else {
        st.bg.unwrap_or(theme.surface_alt)
    };
    let hover_bg = if selected {
        shift_color_luminance(bg, if theme.is_dark { 14 } else { -14 })
    } else {
        st.hover_bg.unwrap_or(theme.border)
    };
    let radius = st.radius.unwrap_or(h * 0.5);
    let pad_x = st.padding_x.unwrap_or(10.0);
    let font_size = st.font_size.unwrap_or(12.0);
    let remove_fg = st.remove_fg.unwrap_or(fg);
    let remove_hover = st.remove_hover_bg.unwrap_or(theme.border);
    let remove_size = st.remove_size.unwrap_or(12.0);
    let bd_w = st.border_width.unwrap_or(1.0);
    let bd_col = st.border_color.unwrap_or(theme.border);

    let mut b = ui
        .btn_with(id_label, |ui| {
            ui.txt(label).fg(fg).sz(font_size);
            if removable {
                small_icon_button(
                    ui,
                    CHIP_REMOVE,
                    "__chip_remove_icon__",
                    remove_fg,
                    remove_hover,
                    remove_size,
                    (h * 0.5 - 4.0).max(2.0),
                    enabled,
                );
            }
        })
        .bg(bg)
        .hover_bg(hover_bg)
        .fg(fg)
        .h(h)
        .pl(pad_x)
        .pr(if removable {
            (pad_x * 0.5).max(3.0)
        } else {
            pad_x
        })
        .py(0.0)
        .gap(st.gap.unwrap_or(4.0))
        .r(radius)
        .align_center();
    if bd_w > 0.0 {
        b = b.bd(bd_w, bd_col);
    }
    if !enabled {
        b = b.enabled(false);
    }
    ChipResponse {
        clicked: b.clicked() && !removed,
        removed,
    }
}

/// Configure-before-build clickable pill tag with an optional trailing remove `x`.
pub struct Chip<'a> {
    label: &'a str,
    id_label: Option<&'a str>,
    removable: bool,
    selected: bool,
    enabled: bool,
    style: ChipStyle,
}

impl<'a> Chip<'a> {
    /// Creates a chip displaying `label` (also used as its scoped ID unless [`Chip::id`] is set).
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            id_label: None,
            removable: false,
            selected: false,
            enabled: true,
            style: ChipStyle::default(),
        }
    }

    /// Overrides the scoped ID label (useful when several chips share a display label).
    pub fn id(mut self, id_label: &'a str) -> Self {
        self.id_label = Some(id_label);
        self
    }

    /// Shows a trailing remove `x` button when `true`.
    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    /// Renders the chip with selected colors when `true`.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Sets whether the chip is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Replaces all visual overrides with `style`.
    pub fn style(mut self, style: ChipStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the chip into `ui`.
    pub fn show(self, ui: &mut UiContext) -> ChipResponse {
        chip_impl(
            ui,
            self.id_label.unwrap_or(self.label),
            self.label,
            self.removable,
            self.selected,
            self.enabled,
            &self.style,
        )
    }
}

impl Widget for Chip<'_> {
    type Response<'u> = ChipResponse;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Chip::show(self, ui)
    }
}

/// Configure-before-build multi-selection dropdown: a wrapping trigger row of removable chips plus
/// a searchable popup that toggles option indices in a `Vec<usize>`.
///
/// Returns a [`StyleBuilder`] for the trigger whose `.changed()` reports selection edits.
pub struct MultiSelect<'a> {
    id_label: &'a str,
    selected: &'a mut Vec<usize>,
    options: &'a [&'a str],
    placeholder: Option<&'a str>,
    searchable: bool,
    enabled: bool,
    width: Option<f32>,
    chip_style: ChipStyle,
    popup_style: DropdownStyle,
    trigger_style: Option<BoxStyle>,
}

impl<'a> MultiSelect<'a> {
    /// Creates a multi-select over `options`, toggling indices into `selected`.
    pub fn new(id_label: &'a str, selected: &'a mut Vec<usize>, options: &'a [&'a str]) -> Self {
        Self {
            id_label,
            selected,
            options,
            placeholder: None,
            searchable: true,
            enabled: true,
            width: None,
            chip_style: ChipStyle::default(),
            popup_style: DropdownStyle::default(),
            trigger_style: None,
        }
    }

    /// Sets the text shown in the trigger while nothing is selected (defaults to `"Select..."`).
    pub fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = Some(text);
        self
    }

    /// Shows a filter input at the top of the popup when `true` (default).
    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    /// Sets whether the control is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Sets the trigger width in logical points (defaults to `260.0`).
    pub fn w(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Overrides the styling of the selected-value chips in the trigger.
    pub fn chip_style(mut self, style: ChipStyle) -> Self {
        self.chip_style = style;
        self
    }

    /// Overrides popup container and option row styling.
    pub fn popup_style(mut self, style: DropdownStyle) -> Self {
        self.popup_style = style;
        self
    }

    /// Applies a reusable [`BoxStyle`] token to the trigger after theme defaults.
    pub fn trigger_style(mut self, style: &BoxStyle) -> Self {
        self.trigger_style = Some(style.clone());
        self
    }

    /// Emits the trigger (and popup when open) into `ui`.
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let options = self.options;
        let selected = self.selected;
        let id = ui.ids.id(self.id_label);
        ui.ids.push_u64(id.0);
        let popup_id = ui.ids.id(MS_POPUP);
        ui.ids.push_u64(popup_id.0);
        let search_id = ui.ids.id(MS_SEARCH);
        ui.ids.pop_id();
        ui.ids.pop_id();
        let enabled = self.enabled && ui.is_scope_enabled() && !ui.prev_disabled_ids.contains(&id);
        let theme = ui.theme;
        let mut changed = false;
        let is_open = ui.open_dropdown_id == Some(id);
        let fg = theme.text;
        let muted = theme.text_muted;
        let placeholder = self.placeholder.unwrap_or("Select...");
        let chip_style = &self.chip_style;

        let shown: Vec<usize> = selected
            .iter()
            .copied()
            .filter(|&i| i < options.len())
            .collect();
        let mut remove_idx: Option<usize> = None;
        let mut chip_clicked = false;
        let trig = ui.container_with_id(AxisKind::Row, self.id_label, id, |ui| {
            ui.row_wrap(|ui| {
                if shown.is_empty() {
                    ui.txt(placeholder).fg(muted).sz(theme.font_size);
                }
                for &oi in &shown {
                    ui.ids.push_u64(oi as u64);
                    let r = chip_impl(
                        ui,
                        options[oi],
                        options[oi],
                        true,
                        false,
                        enabled,
                        chip_style,
                    );
                    if r.removed {
                        remove_idx = Some(oi);
                    }
                    chip_clicked |= r.clicked;
                    ui.ids.pop_id();
                }
            })
            .gap(4.0)
            .grow(1.0)
            .align_center();
            let dir = if is_open {
                ChevronDir::Up
            } else {
                ChevronDir::Down
            };
            emit_chevron_icon(ui, "__ms_chev__", dir, 12.0, fg);
        });
        let trig_idx = trig.node_idx;
        trig.ui.nodes[trig_idx].role = Role::Dropdown;
        let border = if is_open { theme.primary } else { theme.border };
        let mut trig = trig
            .bg(theme.surface_alt)
            .bd(1.0, border)
            .r(theme.radius)
            .px(8.0)
            .py(4.0)
            .gap(6.0)
            .min_h(34.0)
            .w(self.width.unwrap_or(260.0))
            .align_center();
        if let Some(ref ts) = self.trigger_style {
            trig = trig.apply(ts);
        }
        if !enabled {
            trig = trig.enabled(false);
        }
        let trig_clicked = trig.clicked();

        if let Some(oi) = remove_idx {
            let before = selected.len();
            selected.retain(|&x| x != oi);
            changed |= selected.len() != before;
        }

        if enabled && (trig_clicked || chip_clicked) {
            if is_open {
                ui.open_dropdown_id = None;
            } else {
                ui.open_dropdown_id = Some(id);
                ui.combobox_highlight.insert(id, 0);
                if let Some(q) = ui.widget_text_states.get_mut(&search_id) {
                    q.set_text("");
                }
                if self.searchable {
                    ui.focused_id = Some(search_id);
                }
            }
        }

        if ui.open_dropdown_id == Some(id) {
            if !enabled || ui.overlay_should_dismiss(popup_id) {
                ui.open_dropdown_id = None;
            } else {
                changed |= show_multiselect_popup(
                    ui,
                    id,
                    popup_id,
                    search_id,
                    selected,
                    options,
                    self.searchable,
                    &self.popup_style,
                );
            }
        }

        StyleBuilder {
            ui,
            node_idx: trig_idx,
            changed,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn show_multiselect_popup(
    ui: &mut UiContext,
    id: WidgetId,
    popup_id: WidgetId,
    search_id: WidgetId,
    selected: &mut Vec<usize>,
    options: &[&str],
    searchable: bool,
    style: &DropdownStyle,
) -> bool {
    let theme = ui.theme;
    let trig_rect = ui
        .prev_rects
        .get(&id)
        .copied()
        .unwrap_or(Rect::new(0.0, 0.0, 260.0, 34.0));
    let pad = style.padding.unwrap_or(6.0);
    let gap = style.gap.unwrap_or(4.0);
    let max_h = style.max_height.unwrap_or(240.0);
    let min_w = style.min_width.unwrap_or(180.0);
    let menu_w = style
        .width
        .unwrap_or_else(|| trig_rect.w.max(min_w))
        .min((ui.viewport_w - 16.0).max(80.0));
    let item_h = style.item_height.unwrap_or(30.0);
    let est_h = ui.prev_rects.get(&popup_id).map_or(
        ((options.len().max(1) as f32) * (item_h + gap)).min(max_h) + pad * 2.0 + 44.0,
        |r| r.h,
    );
    let menu_x = trig_rect
        .x
        .min((ui.viewport_w - menu_w - 8.0).max(0.0))
        .max(0.0);
    let menu_y =
        if trig_rect.y + trig_rect.h + 4.0 + est_h > ui.viewport_h && trig_rect.y > est_h + 8.0 {
            (trig_rect.y - est_h - 4.0).max(0.0)
        } else {
            trig_rect.y + trig_rect.h + 4.0
        };
    let item_bg = style.item_bg.unwrap_or(Color::TRANSPARENT);
    let item_hover = style.item_hover_bg.unwrap_or(theme.surface_alt);
    let hl_bg = style
        .highlight_bg
        .or(style.item_hover_bg)
        .unwrap_or(theme.border);
    let item_fg = style.item_fg.unwrap_or(theme.text);
    let sel_fg = style.selected_fg.unwrap_or(theme.text);
    let sel_bg = style.selected_bg.unwrap_or(item_bg);
    let box_col = style.selected_indicator.unwrap_or(theme.primary);
    let item_r = style.item_radius.unwrap_or(6.0);
    let font_size = style.font_size.unwrap_or(theme.font_size);
    let [ipx, ipy] = style.item_padding.unwrap_or([8.0, 4.0]);

    let mut query = ui.widget_text_states.remove(&search_id).unwrap_or_default();
    let mut changed = false;

    ui.ids.push_u64(id.0);
    let ov = ui.build_container_overlay_with_id(MS_POPUP, popup_id, |ui| {
        let mut submitted = false;
        if searchable {
            let r = TextInput::new(MS_SEARCH, &mut query)
                .placeholder("Search...")
                .show(ui)
                .sz(font_size);
            submitted = r.submitted();
        }
        let needle = query.text().to_lowercase();
        let filtered: Vec<usize> = options
            .iter()
            .enumerate()
            .filter(|(_, o)| needle.is_empty() || o.to_lowercase().contains(&needle))
            .map(|(i, _)| i)
            .collect();

        let mut toggle: Option<usize> = None;
        if !filtered.is_empty() {
            let hl = ui.combobox_highlight.entry(id).or_insert(0);
            if *hl >= filtered.len() {
                *hl = 0;
            }
            if ui.focused_id == Some(search_id) {
                match ui.last_key_pressed {
                    Some(Key::Down) => *hl = (*hl + 1) % filtered.len(),
                    Some(Key::Up) => *hl = hl.checked_sub(1).unwrap_or(filtered.len() - 1),
                    _ => {}
                }
            }
            if submitted {
                toggle = Some(filtered[*hl]);
            }
        }
        let hl_idx = ui.combobox_highlight.get(&id).copied().unwrap_or(0);

        if filtered.is_empty() {
            ui.txt("No matches")
                .fg(theme.text_muted)
                .sz(12.0)
                .px(8.0)
                .py(6.0);
        } else {
            ui.scroll("__multiselect_list__", |ui| {
                for (fi, &oi) in filtered.iter().enumerate() {
                    ui.ids.push_u64(oi as u64);
                    let is_sel = selected.contains(&oi);
                    let fg = if is_sel { sel_fg } else { item_fg };
                    let bg = if fi == hl_idx && searchable {
                        hl_bg
                    } else if is_sel {
                        sel_bg
                    } else {
                        item_bg
                    };
                    let opt = options[oi];
                    let mut b = ui
                        .btn_with(opt, |ui| {
                            let mark = ui
                                .row(|ui| {
                                    if is_sel {
                                        icon_node(
                                            ui,
                                            "__ms_check__",
                                            checkbox_mark_segments(theme.on_primary),
                                            14.0,
                                        );
                                    }
                                })
                                .w(16.0)
                                .h(16.0)
                                .r(4.0)
                                .justify_center()
                                .align_center();
                            if is_sel {
                                let _ = mark.bg(box_col).bd(1.0, box_col);
                            } else {
                                let _ = mark.bd(1.0, theme.border);
                            }
                            ui.txt(opt).fg(fg).sz(font_size);
                        })
                        .justify_start()
                        .align_center()
                        .bg(bg)
                        .hover_bg(item_hover)
                        .fg(fg)
                        .px(ipx)
                        .py(ipy)
                        .r(item_r)
                        .h(item_h);
                    if let Some(c) = style.selected_hover_bg.filter(|_| is_sel) {
                        b = b.hover_bg(c);
                    }
                    if b.clicked() {
                        toggle = Some(oi);
                    }
                    ui.ids.pop_id();
                }
            })
            .max_h(max_h)
            .gap(gap);
        }

        if let Some(oi) = toggle {
            if let Some(pos) = selected.iter().position(|&x| x == oi) {
                selected.remove(pos);
            } else {
                selected.push(oi);
            }
            changed = true;
            if searchable {
                ui.focused_id = Some(search_id);
            }
        }
    });
    let ov_idx = ov.node_idx;
    ov.ui.nodes[ov_idx].role = Role::Menu;
    ov.ui.nodes[ov_idx].hit_testable = true;
    let mut ov = ov
        .pos(menu_x, menu_y)
        .clamp_viewport()
        .w(menu_w)
        .p(pad)
        .gap(gap)
        .bg(style.bg.unwrap_or(theme.surface))
        .r(style.radius.unwrap_or(theme.radius));
    let bd_w = style.border_width.unwrap_or(1.0);
    if bd_w > 0.0 {
        ov = ov.bd(bd_w, style.border_color.unwrap_or(theme.border));
    }
    if let Some((blur, col)) = style.shadow {
        if blur > 0.0 {
            ov = ov.shadow(blur, col);
        }
    }
    if style.glass {
        let _ = ov.glass();
    }
    ui.ids.pop_id();
    ui.widget_text_states.insert(search_id, query);

    ui.register_overlay(OverlayEntry {
        id: popup_id,
        kind: OverlayKind::Popup,
        bounds: ui.prev_rects.get(&popup_id).copied().unwrap_or(Rect::ZERO),
        trigger_rect: trig_rect,
        trap_focus: false,
        dismiss_on_outside_click: true,
        dismiss_on_escape: true,
    });
    changed
}

impl Widget for MultiSelect<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        MultiSelect::show(self, ui)
    }
}

/// Configure-before-build free-form tag editor: removable chips followed by an inline input.
///
/// `Enter` or `,` commits the typed text as a tag; `Backspace` on an empty input removes the last
/// tag. Returns a [`StyleBuilder`] whose `.changed()` reports tag list edits.
pub struct TagInput<'a> {
    id_label: &'a str,
    tags: &'a mut Vec<String>,
    placeholder: Option<&'a str>,
    allow_duplicates: bool,
    enabled: bool,
    width: Option<f32>,
    chip_style: ChipStyle,
    style: Option<BoxStyle>,
}

impl<'a> TagInput<'a> {
    /// Creates a tag editor bound to `tags`.
    pub fn new(id_label: &'a str, tags: &'a mut Vec<String>) -> Self {
        Self {
            id_label,
            tags,
            placeholder: None,
            allow_duplicates: false,
            enabled: true,
            width: None,
            chip_style: ChipStyle::default(),
            style: None,
        }
    }

    /// Sets placeholder text shown while there are no tags and the input is empty.
    pub fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = Some(text);
        self
    }

    /// Permits adding a tag equal to an existing one when `true` (default `false`).
    pub fn allow_duplicates(mut self, allow: bool) -> Self {
        self.allow_duplicates = allow;
        self
    }

    /// Sets whether the editor is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Sets the editor width in logical points (defaults to `280.0`).
    pub fn w(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Overrides the styling of tag chips.
    pub fn chip_style(mut self, style: ChipStyle) -> Self {
        self.chip_style = style;
        self
    }

    /// Applies a reusable [`BoxStyle`] token to the outer container after theme defaults.
    pub fn style(mut self, style: &BoxStyle) -> Self {
        self.style = Some(style.clone());
        self
    }

    /// Emits the tag editor into `ui`.
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let tags = self.tags;
        let id = ui.ids.id(self.id_label);
        ui.ids.push_u64(id.0);
        let input_id = ui.ids.id(TAG_INPUT);
        ui.ids.pop_id();
        let enabled = self.enabled && ui.is_scope_enabled() && !ui.prev_disabled_ids.contains(&id);
        let mut query = ui.widget_text_states.remove(&input_id).unwrap_or_default();
        let mut changed = false;

        if enabled && ui.clicked_id == Some(id) {
            ui.focused_id = Some(input_id);
            ui.mark_dirty();
        }
        let focused = enabled && ui.focused_id == Some(input_id);
        // Pop before the input consumes the event; it would treat Backspace as a no-op anyway.
        if focused
            && query.is_empty()
            && query.ime_preedit().is_none()
            && first_key_is(ui, Key::Backspace)
            && tags.pop().is_some()
        {
            changed = true;
        }

        let theme = ui.theme;
        let chip_style = &self.chip_style;
        let placeholder = if tags.is_empty() {
            self.placeholder
        } else {
            None
        };
        let mut remove_idx: Option<usize> = None;
        let mut submitted = false;
        let b = ui.container_with_id(AxisKind::Row, self.id_label, id, |ui| {
            for (i, t) in tags.iter().enumerate() {
                ui.ids.push_u64(i as u64);
                if chip_impl(ui, t, t, true, false, enabled, chip_style).removed {
                    remove_idx = Some(i);
                }
                ui.ids.pop_id();
            }
            let mut ti = TextInput::new(TAG_INPUT, &mut query).enabled(enabled);
            if let Some(p) = placeholder {
                ti = ti.placeholder(p);
            }
            let r = ti
                .show(ui)
                .no_bg()
                .borderless()
                .no_focus_ring()
                .grow(1.0)
                .min_w(80.0)
                .px(4.0)
                .py(4.0);
            submitted = r.submitted();
        });
        let idx = b.node_idx;
        b.ui.nodes[idx].style.flex_wrap = true;
        b.ui.nodes[idx].hit_testable = enabled;
        b.ui.extra_mut(idx).cursor = Some(CursorIcon::Text);
        let mut b = b
            .bg(theme.surface_alt)
            .bd(1.0, if focused { theme.primary } else { theme.border })
            .r(theme.radius)
            .p(4.0)
            .gap(4.0)
            .min_h(34.0)
            .w(self.width.unwrap_or(280.0))
            .align_center();
        if let Some(ref s) = self.style {
            b = b.apply(s);
        }
        if !enabled {
            let _ = b.enabled(false);
        }

        if let Some(i) = remove_idx {
            if i < tags.len() {
                tags.remove(i);
                changed = true;
            }
        }

        let allow_dup = self.allow_duplicates;
        let add = |tags: &mut Vec<String>, raw: &str| -> bool {
            let t = raw.trim();
            if t.is_empty() || (!allow_dup && tags.iter().any(|x| x == t)) {
                return false;
            }
            tags.push(String::from(t));
            true
        };
        let text = query.text();
        if let Some(last_comma) = text.rfind(',') {
            for part in text[..last_comma].split(',') {
                changed |= add(tags, part);
            }
            let rest = String::from(&text[last_comma + 1..]);
            query.set_text(rest.trim_start());
        }
        if submitted {
            changed |= add(tags, &query.text());
            query.set_text("");
        }
        ui.widget_text_states.insert(input_id, query);
        if changed {
            ui.mark_dirty();
        }

        StyleBuilder {
            ui,
            node_idx: idx,
            changed,
        }
    }
}

impl Widget for TagInput<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        TagInput::show(self, ui)
    }
}

/// Semantic severity of an [`Alert`] banner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertLevel {
    /// Neutral information (accent defaults to `theme.primary`).
    #[default]
    Info,
    /// Successful outcome (accent defaults to green `#22C55E`).
    Success,
    /// Caution (accent defaults to amber `#F59E0B`).
    Warning,
    /// Failure (accent defaults to red `#EF4444`).
    Error,
}

/// Visual overrides for [`Alert`]; every `None` field inherits from `ui.theme` or the level accent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AlertStyle {
    /// Accent for [`AlertLevel::Info`] (defaults to `theme.primary`).
    pub info_color: Option<Color>,
    /// Accent for [`AlertLevel::Success`].
    pub success_color: Option<Color>,
    /// Accent for [`AlertLevel::Warning`].
    pub warning_color: Option<Color>,
    /// Accent for [`AlertLevel::Error`].
    pub error_color: Option<Color>,
    /// Banner background (defaults to the accent at low alpha).
    pub bg: Option<Color>,
    /// Border color (defaults to the accent at medium alpha).
    pub border_color: Option<Color>,
    /// Border width in logical points (defaults to `1.0`).
    pub border_width: Option<f32>,
    /// Corner radius in logical points (defaults to `theme.radius`).
    pub radius: Option<f32>,
    /// Inner padding in logical points (defaults to `12.0`).
    pub padding: Option<f32>,
    /// Gap between icon, body, and close button (defaults to `10.0`).
    pub gap: Option<f32>,
    /// Message text color (defaults to `theme.text`).
    pub fg: Option<Color>,
    /// Title text color (defaults to `theme.text`).
    pub title_fg: Option<Color>,
    /// Title font size (defaults to `theme.font_size`).
    pub title_size: Option<f32>,
    /// Message font size (defaults to `theme.font_size - 1.0`).
    pub font_size: Option<f32>,
    /// Icon stroke color (defaults to the accent).
    pub icon_color: Option<Color>,
    /// Icon size in logical points (defaults to `18.0`).
    pub icon_size: Option<f32>,
    /// Hides the leading icon when `Some(false)`.
    pub show_icon: Option<bool>,
    /// Close `x` icon color (defaults to `theme.text_muted`).
    pub close_fg: Option<Color>,
    /// Close button hover background (defaults to the accent at low alpha).
    pub close_hover_bg: Option<Color>,
}

impl AlertStyle {
    /// Creates an empty style; every unset field inherits from the active theme.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets: accent for [`AlertLevel::Info`] (defaults to `theme.primary`).
    pub fn info_color(mut self, value: Color) -> Self {
        self.info_color = Some(value);
        self
    }

    /// Sets: accent for [`AlertLevel::Success`].
    pub fn success_color(mut self, value: Color) -> Self {
        self.success_color = Some(value);
        self
    }

    /// Sets: accent for [`AlertLevel::Warning`].
    pub fn warning_color(mut self, value: Color) -> Self {
        self.warning_color = Some(value);
        self
    }

    /// Sets: accent for [`AlertLevel::Error`].
    pub fn error_color(mut self, value: Color) -> Self {
        self.error_color = Some(value);
        self
    }

    /// Sets: banner background (defaults to the accent at low alpha).
    pub fn bg(mut self, value: Color) -> Self {
        self.bg = Some(value);
        self
    }

    /// Sets: border color (defaults to the accent at medium alpha).
    pub fn border_color(mut self, value: Color) -> Self {
        self.border_color = Some(value);
        self
    }

    /// Sets: border width in logical points (defaults to `1.0`).
    pub fn border_width(mut self, value: f32) -> Self {
        self.border_width = Some(value);
        self
    }

    /// Sets: corner radius in logical points (defaults to `theme.radius`).
    pub fn radius(mut self, value: f32) -> Self {
        self.radius = Some(value);
        self
    }

    /// Sets: inner padding in logical points (defaults to `12.0`).
    pub fn padding(mut self, value: f32) -> Self {
        self.padding = Some(value);
        self
    }

    /// Sets: gap between icon, body, and close button (defaults to `10.0`).
    pub fn gap(mut self, value: f32) -> Self {
        self.gap = Some(value);
        self
    }

    /// Sets: message text color (defaults to `theme.text`).
    pub fn fg(mut self, value: Color) -> Self {
        self.fg = Some(value);
        self
    }

    /// Sets: title text color (defaults to `theme.text`).
    pub fn title_fg(mut self, value: Color) -> Self {
        self.title_fg = Some(value);
        self
    }

    /// Sets: title font size (defaults to `theme.font_size`).
    pub fn title_size(mut self, value: f32) -> Self {
        self.title_size = Some(value);
        self
    }

    /// Sets: message font size (defaults to `theme.font_size - 1.0`).
    pub fn font_size(mut self, value: f32) -> Self {
        self.font_size = Some(value);
        self
    }

    /// Sets: icon stroke color (defaults to the accent).
    pub fn icon_color(mut self, value: Color) -> Self {
        self.icon_color = Some(value);
        self
    }

    /// Sets: icon size in logical points (defaults to `18.0`).
    pub fn icon_size(mut self, value: f32) -> Self {
        self.icon_size = Some(value);
        self
    }

    /// Sets: hides the leading icon when `Some(false)`.
    pub fn show_icon(mut self, value: bool) -> Self {
        self.show_icon = Some(value);
        self
    }

    /// Sets: close `x` icon color (defaults to `theme.text_muted`).
    pub fn close_fg(mut self, value: Color) -> Self {
        self.close_fg = Some(value);
        self
    }

    /// Sets: close button hover background (defaults to the accent at low alpha).
    pub fn close_hover_bg(mut self, value: Color) -> Self {
        self.close_hover_bg = Some(value);
        self
    }
}

impl AlertStyle {
    /// Resolves the accent color for `level` against `theme`.
    pub fn accent(&self, level: AlertLevel, theme: &Theme) -> Color {
        match level {
            AlertLevel::Info => self.info_color.unwrap_or(theme.primary),
            AlertLevel::Success => self.success_color.unwrap_or(SUCCESS_COLOR),
            AlertLevel::Warning => self.warning_color.unwrap_or(WARNING_COLOR),
            AlertLevel::Error => self.error_color.unwrap_or(ERROR_COLOR),
        }
    }
}

/// Result of emitting an [`Alert`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AlertResponse {
    /// The close button was activated this frame; the caller should stop showing the alert.
    pub dismissed: bool,
}

/// Configure-before-build inline callout banner with a vector severity icon, optional title,
/// wrapped message or custom body, and optional close button.
pub struct Alert<'a> {
    id_label: &'a str,
    level: AlertLevel,
    title: Option<&'a str>,
    message: Option<&'a str>,
    closable: bool,
    width: Option<f32>,
    style: AlertStyle,
}

impl<'a> Alert<'a> {
    /// Creates an alert of `level` with a scoped ID.
    pub fn new(id_label: &'a str, level: AlertLevel) -> Self {
        Self {
            id_label,
            level,
            title: None,
            message: None,
            closable: false,
            width: None,
            style: AlertStyle::default(),
        }
    }

    /// Sets a bold title line above the message.
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    /// Sets the wrapped message text.
    pub fn message(mut self, message: &'a str) -> Self {
        self.message = Some(message);
        self
    }

    /// Shows a trailing close `x` button when `true`.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Sets an explicit banner width in logical points.
    pub fn w(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Replaces all visual overrides with `style`.
    pub fn style(mut self, style: AlertStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the alert into `ui`.
    pub fn show(self, ui: &mut UiContext) -> AlertResponse {
        self.show_impl(ui, None::<fn(&mut UiContext)>)
    }

    /// Emits the alert, running `body` beneath the title and message for custom content.
    pub fn show_with<F: FnOnce(&mut UiContext)>(
        self,
        ui: &mut UiContext,
        body: F,
    ) -> AlertResponse {
        self.show_impl(ui, Some(body))
    }

    fn show_impl<F: FnOnce(&mut UiContext)>(
        self,
        ui: &mut UiContext,
        body: Option<F>,
    ) -> AlertResponse {
        let id = ui.ids.id(self.id_label);
        ui.ids.push_u64(id.0);
        let close_id = ui.ids.id(ALERT_CLOSE);
        ui.ids.pop_id();
        let enabled = ui.is_scope_enabled() && !ui.prev_disabled_ids.contains(&id);
        let dismissed = self.closable && enabled && was_activated(ui, close_id);
        if dismissed {
            ui.consume_click();
            ui.mark_dirty();
        }

        let theme = ui.theme;
        let st = &self.style;
        let accent = st.accent(self.level, &theme);
        let tint = |a: u8| Color::rgba(accent.r, accent.g, accent.b, a);
        let icon_size = st.icon_size.unwrap_or(18.0);
        let icon_col = st.icon_color.unwrap_or(accent);
        let fg = st.fg.unwrap_or(theme.text);
        let title_fg = st.title_fg.unwrap_or(theme.text);
        let title_size = st.title_size.unwrap_or(theme.font_size);
        let font_size = st.font_size.unwrap_or((theme.font_size - 1.0).max(8.0));
        let close_fg = st.close_fg.unwrap_or(theme.text_muted);
        let close_hover = st.close_hover_bg.unwrap_or_else(|| tint(48));
        let show_icon = st.show_icon.unwrap_or(true);
        let level = self.level;
        let title = self.title;
        let message = self.message;
        let closable = self.closable;
        let radius = st.radius.unwrap_or(theme.radius);

        let b = ui.container_with_id(AxisKind::Row, self.id_label, id, |ui| {
            if show_icon {
                icon_node(
                    ui,
                    "__alert_icon__",
                    alert_icon_segments(level, icon_col, icon_size),
                    icon_size,
                );
            }
            ui.col(|ui| {
                if let Some(t) = title {
                    ui.txt(t).fg(title_fg).sz(title_size).semibold().wrap();
                }
                if let Some(m) = message {
                    ui.txt(m).fg(fg).sz(font_size).wrap();
                }
                if let Some(f) = body {
                    f(ui);
                }
            })
            .gap(4.0)
            .grow(1.0)
            .shrink(1.0);
            if closable {
                small_icon_button(
                    ui,
                    ALERT_CLOSE,
                    "__alert_close_icon__",
                    close_fg,
                    close_hover,
                    14.0,
                    (radius - 2.0).max(3.0),
                    enabled,
                );
            }
        });
        let mut b = b
            .bg(st.bg.unwrap_or_else(|| tint(30)))
            .r(radius)
            .p(st.padding.unwrap_or(12.0))
            .gap(st.gap.unwrap_or(10.0))
            .align_start();
        let bd_w = st.border_width.unwrap_or(1.0);
        if bd_w > 0.0 {
            b = b.bd(bd_w, st.border_color.unwrap_or_else(|| tint(110)));
        }
        if let Some(w) = self.width {
            let _ = b.w(w);
        }
        AlertResponse { dismissed }
    }
}

impl Widget for Alert<'_> {
    type Response<'u> = AlertResponse;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Alert::show(self, ui)
    }
}

/// Visual overrides for [`InlineEdit`]; every `None` field inherits from `ui.theme`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InlineEditStyle {
    /// Label and input text color (defaults to `theme.text`).
    pub fg: Option<Color>,
    /// Placeholder color shown when the value is empty (defaults to `theme.text_muted`).
    pub placeholder_fg: Option<Color>,
    /// Label hover background (defaults to `theme.surface_alt`).
    pub hover_bg: Option<Color>,
    /// Font size (defaults to `theme.font_size`).
    pub font_size: Option<f32>,
    /// `[horizontal, vertical]` padding in logical points (defaults to `[6.0, 4.0]`).
    pub padding: Option<[f32; 2]>,
    /// Corner radius in logical points (defaults to `theme.radius - 2.0`).
    pub radius: Option<f32>,
    /// Edit-mode input background (defaults to `theme.surface_alt`).
    pub input_bg: Option<Color>,
    /// Edit-mode input border color (defaults to `theme.primary`).
    pub input_border_color: Option<Color>,
    /// Edit-mode caret color (defaults to `theme.primary`).
    pub caret_color: Option<Color>,
}

impl InlineEditStyle {
    /// Creates an empty style; every unset field inherits from the active theme.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets: label and input text color (defaults to `theme.text`).
    pub fn fg(mut self, value: Color) -> Self {
        self.fg = Some(value);
        self
    }

    /// Sets: placeholder color shown when the value is empty (defaults to `theme.text_muted`).
    pub fn placeholder_fg(mut self, value: Color) -> Self {
        self.placeholder_fg = Some(value);
        self
    }

    /// Sets: label hover background (defaults to `theme.surface_alt`).
    pub fn hover_bg(mut self, value: Color) -> Self {
        self.hover_bg = Some(value);
        self
    }

    /// Sets: font size (defaults to `theme.font_size`).
    pub fn font_size(mut self, value: f32) -> Self {
        self.font_size = Some(value);
        self
    }

    /// Sets: `[horizontal, vertical]` padding in logical points (defaults to `[6.0, 4.0]`).
    pub fn padding(mut self, value: [f32; 2]) -> Self {
        self.padding = Some(value);
        self
    }

    /// Sets: corner radius in logical points (defaults to `theme.radius - 2.0`).
    pub fn radius(mut self, value: f32) -> Self {
        self.radius = Some(value);
        self
    }

    /// Sets: edit-mode input background (defaults to `theme.surface_alt`).
    pub fn input_bg(mut self, value: Color) -> Self {
        self.input_bg = Some(value);
        self
    }

    /// Sets: edit-mode input border color (defaults to `theme.primary`).
    pub fn input_border_color(mut self, value: Color) -> Self {
        self.input_border_color = Some(value);
        self
    }

    /// Sets: edit-mode caret color (defaults to `theme.primary`).
    pub fn caret_color(mut self, value: Color) -> Self {
        self.caret_color = Some(value);
        self
    }
}

/// Result of emitting an [`InlineEdit`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InlineEditResponse {
    /// The widget is in edit mode after this frame.
    pub editing: bool,
    /// An edit was committed this frame (`Enter` or focus loss).
    pub committed: bool,
    /// The bound value changed this frame.
    pub changed: bool,
    /// `Escape` discarded the edit this frame.
    pub cancelled: bool,
}

/// Configure-before-build click-to-edit label: double-click (or single click when configured)
/// swaps in a text input; `Enter` or blur commits to the bound `String`, `Escape` reverts.
pub struct InlineEdit<'a> {
    id_label: &'a str,
    value: &'a mut String,
    placeholder: Option<&'a str>,
    single_click: bool,
    enabled: bool,
    width: Option<f32>,
    style: InlineEditStyle,
}

impl<'a> InlineEdit<'a> {
    /// Creates an inline editor bound to `value`.
    pub fn new(id_label: &'a str, value: &'a mut String) -> Self {
        Self {
            id_label,
            value,
            placeholder: None,
            single_click: false,
            enabled: true,
            width: None,
            style: InlineEditStyle::default(),
        }
    }

    /// Sets the muted text shown while the value is empty.
    pub fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = Some(text);
        self
    }

    /// Enters edit mode on a single click instead of a double-click when `true`.
    pub fn single_click(mut self, single: bool) -> Self {
        self.single_click = single;
        self
    }

    /// Sets whether the editor is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Sets an explicit width in logical points for both label and input modes.
    pub fn w(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Replaces all visual overrides with `style`.
    pub fn style(mut self, style: InlineEditStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the label or edit input into `ui`.
    pub fn show(self, ui: &mut UiContext) -> InlineEditResponse {
        let value = self.value;
        let id = ui.ids.id(self.id_label);
        let _ = ui.ids.register_interactive(id);
        ui.ids.push_u64(id.0);
        let edit_id = ui.ids.id(INLINE_INPUT);
        ui.ids.pop_id();
        let enabled = self.enabled && ui.is_scope_enabled() && !ui.prev_disabled_ids.contains(&id);
        let mut resp = InlineEditResponse::default();

        let mut buf = ui.widget_text_states.remove(&edit_id);
        if let Some(ref st) = buf {
            let focused = ui.focused_id == Some(edit_id);
            if !enabled {
                buf = None;
                resp.cancelled = true;
            } else if focused && ui.pending_key_events.iter().any(|&(k, _)| k == Key::Escape) {
                buf = None;
                resp.cancelled = true;
                ui.focused_id = Some(id);
                ui.mark_dirty();
            } else if !focused {
                inline_commit(ui, value, st, &mut resp);
                buf = None;
            }
        }

        let activate = buf.is_none()
            && !resp.cancelled
            && !resp.committed
            && enabled
            && (ui.double_clicked_id == Some(id)
                || ui.activated_id == Some(id)
                || (self.single_click && ui.clicked_id == Some(id)));
        if activate {
            if ui.activated_id == Some(id) {
                // Keyboard activation: the Enter/Space that opened the editor must not also reach
                // the freshly focused input (Enter would commit, Space would replace the text).
                ui.pending_key_events
                    .retain(|&(k, _)| !matches!(k, Key::Enter | Key::Space));
                if ui.pending_ime_commit.as_deref() == Some(" ") {
                    ui.pending_ime_commit = None;
                }
            }
            let mut st = TextEditState::with_text(value);
            st.select_all();
            buf = Some(st);
            ui.focused_id = Some(edit_id);
            ui.focused_is_text = true;
            ui.consume_click();
            ui.mark_dirty();
        }

        let theme = ui.theme;
        let s = &self.style;
        let fg = s.fg.unwrap_or(theme.text);
        let font_size = s.font_size.unwrap_or(theme.font_size);
        let [pad_x, pad_y] = s.padding.unwrap_or([6.0, 4.0]);
        let radius = s.radius.unwrap_or((theme.radius - 2.0).max(2.0));

        if let Some(mut st) = buf {
            ui.ids.push_u64(id.0);
            let mut ti = TextInput::new(INLINE_INPUT, &mut st);
            if let Some(c) = s.caret_color {
                ti = ti.caret_color(c);
            }
            let mut r = ti
                .show(ui)
                .bg(s.input_bg.unwrap_or(theme.surface_alt))
                .bd(1.0, s.input_border_color.unwrap_or(theme.primary))
                .fg(fg)
                .sz(font_size)
                .px(pad_x)
                .py(pad_y)
                .r(radius);
            if let Some(w) = self.width {
                r = r.w(w);
            }
            let submitted = r.submitted();
            ui.ids.pop_id();
            if submitted {
                inline_commit(ui, value, &st, &mut resp);
                if ui.focused_id == Some(edit_id) {
                    ui.focused_id = Some(id);
                }
            } else {
                ui.widget_text_states.insert(edit_id, st);
                ui.escape_capture_id = Some(edit_id);
                resp.editing = true;
            }
        } else {
            let (display, col) = if value.is_empty() {
                (
                    self.placeholder.unwrap_or(""),
                    s.placeholder_fg.unwrap_or(theme.text_muted),
                )
            } else {
                (value.as_str(), fg)
            };
            let b = ui.container_with_id(AxisKind::Row, self.id_label, id, |ui| {
                ui.txt(display).fg(col).sz(font_size);
            });
            let idx = b.node_idx;
            b.ui.nodes[idx].role = Role::Button;
            b.ui.nodes[idx].semantic_value = Some(value.clone());
            b.ui.nodes[idx].hit_testable = enabled;
            b.ui.nodes[idx].focusable = enabled;
            b.ui.extra_mut(idx).cursor = Some(CursorIcon::Text);
            let mut b = b
                .hover_bg(s.hover_bg.unwrap_or(theme.surface_alt))
                .px(pad_x)
                .py(pad_y)
                .r(radius)
                .min_w(40.0)
                .min_h(font_size + pad_y * 2.0)
                .align_center();
            if let Some(w) = self.width {
                b = b.w(w);
            }
            if !enabled {
                let _ = b.enabled(false);
            }
        }
        resp
    }
}

fn inline_commit(
    ui: &mut UiContext,
    value: &mut String,
    st: &TextEditState,
    resp: &mut InlineEditResponse,
) {
    let t = st.text();
    if *value != t {
        *value = t;
        resp.changed = true;
    }
    resp.committed = true;
    ui.mark_dirty();
}

impl Widget for InlineEdit<'_> {
    type Response<'u> = InlineEditResponse;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        InlineEdit::show(self, ui)
    }
}

impl UiContext {
    /// Shorthand for [`SearchInput::new`] with default style.
    pub fn search_input(
        &mut self,
        id_label: &str,
        state: &mut TextEditState,
    ) -> SearchInputResponse {
        SearchInput::new(id_label, state).show(self)
    }

    /// Shorthand for a non-closable [`Alert`] with a plain message.
    pub fn alert(&mut self, id_label: &str, level: AlertLevel, message: &str) -> AlertResponse {
        Alert::new(id_label, level).message(message).show(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::draw::DrawCmd;
    use crate::ui::types::PointerButton;

    fn bounds_of(ui: &UiContext, pred: impl Fn(&crate::ui::draw::SemanticNode) -> bool) -> Rect {
        ui.semantics()
            .iter()
            .find(|n| pred(n))
            .expect("semantic node present")
            .bounds
    }

    fn click_at(ui: &mut UiContext, r: Rect) {
        ui.on_pointer_move(r.x + r.w * 0.5, r.y + r.h * 0.5);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
    }

    fn key(ui: &mut UiContext, k: Key) {
        ui.on_key_down(k, Modifiers::default());
    }

    #[test]
    fn search_input_clear_button_empties_query() {
        let mut ui = UiContext::new();
        let mut q = TextEditState::with_text("needle");
        let mut last = SearchInputResponse::default();
        let mut frame = |ui: &mut UiContext, q: &mut TextEditState| {
            ui.begin_frame(400.0, 200.0, 1.0);
            last = SearchInput::new("search", q).placeholder("Search").show(ui);
            ui.end_frame();
            last
        };
        frame(&mut ui, &mut q);
        assert!(ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Segments { segments, .. } if segments.len() == 13)));
        let clear = bounds_of(&ui, |n| n.label == SEARCH_CLEAR && n.role == Role::Button);
        click_at(&mut ui, clear);
        let r = frame(&mut ui, &mut q);
        assert!(r.cleared && r.changed);
        assert!(q.is_empty());
        let r = frame(&mut ui, &mut q);
        assert!(!r.cleared);
        assert!(!ui.semantics().iter().any(|n| n.label == SEARCH_CLEAR));
    }

    #[test]
    fn tag_input_enter_and_comma_add_backspace_pops() {
        let mut ui = UiContext::new();
        let mut tags: Vec<String> = vec![String::from("rust")];
        let frame = |ui: &mut UiContext, tags: &mut Vec<String>| {
            ui.begin_frame(500.0, 200.0, 1.0);
            let c = TagInput::new("tags", tags).show(ui).changed();
            ui.end_frame();
            c
        };
        frame(&mut ui, &mut tags);
        let input = bounds_of(&ui, |n| n.label == TAG_INPUT);
        click_at(&mut ui, input);
        frame(&mut ui, &mut tags);

        for ch in "gui".chars() {
            key(&mut ui, Key::Char(ch));
        }
        frame(&mut ui, &mut tags);
        key(&mut ui, Key::Enter);
        assert!(frame(&mut ui, &mut tags));
        assert_eq!(tags, ["rust", "gui"]);

        for ch in "wasm,".chars() {
            key(&mut ui, Key::Char(ch));
        }
        assert!(frame(&mut ui, &mut tags));
        assert_eq!(tags, ["rust", "gui", "wasm"]);

        key(&mut ui, Key::Backspace);
        assert!(frame(&mut ui, &mut tags));
        assert_eq!(tags, ["rust", "gui"]);

        // Duplicates are rejected by default.
        for ch in "gui".chars() {
            key(&mut ui, Key::Char(ch));
        }
        key(&mut ui, Key::Enter);
        frame(&mut ui, &mut tags);
        assert_eq!(tags, ["rust", "gui"]);
    }

    #[test]
    fn multiselect_toggles_multiple_options_and_removes_chip() {
        let mut ui = UiContext::new();
        let opts = ["Red", "Green", "Blue"];
        let mut sel: Vec<usize> = Vec::new();
        let frame = |ui: &mut UiContext, sel: &mut Vec<usize>| {
            ui.begin_frame(500.0, 400.0, 1.0);
            let c = MultiSelect::new("colors", sel, &opts).show(ui).changed();
            ui.end_frame();
            c
        };
        frame(&mut ui, &mut sel);
        let trig = bounds_of(&ui, |n| n.label == "colors");
        click_at(&mut ui, trig);
        frame(&mut ui, &mut sel);
        assert!(ui
            .semantics()
            .iter()
            .any(|n| n.is_overlay && n.label == "Green"));

        let green = bounds_of(&ui, |n| n.is_overlay && n.label == "Green");
        click_at(&mut ui, green);
        assert!(frame(&mut ui, &mut sel));
        let blue = bounds_of(&ui, |n| n.is_overlay && n.label == "Blue");
        click_at(&mut ui, blue);
        assert!(frame(&mut ui, &mut sel));
        assert_eq!(sel, [1, 2]);

        // Popup stays open; toggling Green again deselects it.
        let green = bounds_of(&ui, |n| n.is_overlay && n.label == "Green");
        click_at(&mut ui, green);
        frame(&mut ui, &mut sel);
        assert_eq!(sel, [2]);

        // Escape closes the popup, then the trigger chip's remove button clears Blue.
        key(&mut ui, Key::Escape);
        frame(&mut ui, &mut sel);
        assert!(!ui.semantics().iter().any(|n| n.is_overlay));
        let x = bounds_of(&ui, |n| n.label == CHIP_REMOVE && n.role == Role::Button);
        click_at(&mut ui, x);
        assert!(frame(&mut ui, &mut sel));
        assert!(sel.is_empty());
    }

    #[test]
    fn alert_close_reports_dismissed() {
        let mut ui = UiContext::new();
        let mut visible = true;
        let frame = |ui: &mut UiContext, visible: &mut bool| {
            ui.begin_frame(500.0, 200.0, 1.0);
            if *visible {
                let r = Alert::new("save_err", AlertLevel::Error)
                    .title("Save failed")
                    .message("Disk is full.")
                    .closable(true)
                    .show(ui);
                if r.dismissed {
                    *visible = false;
                }
            }
            ui.end_frame();
        };
        frame(&mut ui, &mut visible);
        assert!(ui.draw_list().base_cmds.iter().any(|c| matches!(
            c,
            DrawCmd::Segments { segments, .. } if segments.iter().any(|s| s.color == ERROR_COLOR)
        )));
        let close = bounds_of(&ui, |n| n.label == ALERT_CLOSE && n.role == Role::Button);
        click_at(&mut ui, close);
        frame(&mut ui, &mut visible);
        assert!(!visible);
    }

    #[test]
    fn inline_edit_commits_on_enter_and_reverts_on_escape() {
        let mut ui = UiContext::new();
        let mut name = String::from("Layer");
        let mut last = InlineEditResponse::default();
        let mut frame = |ui: &mut UiContext, v: &mut String| {
            ui.begin_frame(400.0, 200.0, 1.0);
            last = InlineEdit::new("layer_name", v).w(160.0).show(ui);
            ui.end_frame();
            last
        };
        frame(&mut ui, &mut name);
        let label = bounds_of(&ui, |n| n.label == "layer_name");

        // Single click does not enter edit mode by default.
        click_at(&mut ui, label);
        assert!(!frame(&mut ui, &mut name).editing);

        click_at(&mut ui, label);
        click_at(&mut ui, label);
        assert!(frame(&mut ui, &mut name).editing);
        for ch in "Bg".chars() {
            key(&mut ui, Key::Char(ch));
        }
        frame(&mut ui, &mut name);
        key(&mut ui, Key::Escape);
        let r = frame(&mut ui, &mut name);
        assert!(r.cancelled && !r.editing);
        assert_eq!(name, "Layer");

        let label = bounds_of(&ui, |n| n.label == "layer_name");
        click_at(&mut ui, label);
        click_at(&mut ui, label);
        frame(&mut ui, &mut name);
        for ch in "Bg".chars() {
            key(&mut ui, Key::Char(ch));
        }
        frame(&mut ui, &mut name);
        key(&mut ui, Key::Enter);
        let r = frame(&mut ui, &mut name);
        assert!(r.committed && r.changed && !r.editing);
        assert_eq!(name, "Bg");
        frame(&mut ui, &mut name);
        assert!(ui.semantics().iter().any(|n| n.label == "layer_name"));
    }

    #[test]
    fn form_field_renders_required_mark_and_error_color() {
        let mut ui = UiContext::new();
        let mut q = TextEditState::new();
        ui.begin_frame(400.0, 200.0, 1.0);
        let _ = FormField::new("Email")
            .required(true)
            .helper("We never share it")
            .state(FieldState::Error(String::from("Invalid address")))
            .show(&mut ui, |ui| {
                let _ = ui.input("email", &mut q);
            });
        ui.end_frame();
        let texts: Vec<(&str, Color)> = ui
            .draw_list()
            .base_cmds
            .iter()
            .filter_map(|c| match c {
                DrawCmd::Text { text, color, .. } => Some((text.as_str(), *color)),
                _ => None,
            })
            .collect();
        assert!(texts.iter().any(|(t, _)| *t == "*"));
        assert!(texts
            .iter()
            .any(|(t, c)| *t == "Invalid address" && *c == ERROR_COLOR));
        assert!(!texts.iter().any(|(t, _)| *t == "We never share it"));
    }

    #[test]
    fn inline_edit_keyboard_activation_and_escape_inside_popover() {
        let mut ui = UiContext::new();
        let mut name = String::from("Layer");
        let mut open = true;
        let frame =
            |ui: &mut UiContext, v: &mut String, open: &mut bool| {
                let mut last = InlineEditResponse::default();
                ui.begin_frame(400.0, 300.0, 1.0);
                crate::ui::widgets::Popover::new("pop", open, Rect::new(10.0, 10.0, 40.0, 20.0))
                    .show(ui, |ui| {
                        last = InlineEdit::new("layer_name", v).w(160.0).show(ui);
                    });
                ui.end_frame();
                last
            };
        frame(&mut ui, &mut name, &mut open);
        let label_id = ui
            .semantics()
            .iter()
            .find(|n| n.label == "layer_name")
            .expect("label present")
            .id;
        ui.set_focus(Some(label_id));
        frame(&mut ui, &mut name, &mut open);

        // Enter opens the editor without also committing it.
        key(&mut ui, Key::Enter);
        let r = frame(&mut ui, &mut name, &mut open);
        assert!(r.editing && !r.committed, "{r:?}");
        assert_eq!(name, "Layer");

        // Escape reverts the edit but leaves the enclosing popover open.
        key(&mut ui, Key::Escape);
        let r = frame(&mut ui, &mut name, &mut open);
        assert!(r.cancelled && !r.editing, "{r:?}");
        frame(&mut ui, &mut name, &mut open);
        assert!(
            open,
            "Escape in an inline editor must not dismiss the popover"
        );

        // With the editor closed, Escape dismisses the popover as usual.
        key(&mut ui, Key::Escape);
        frame(&mut ui, &mut name, &mut open);
        frame(&mut ui, &mut name, &mut open);
        assert!(!open);
    }
}
