use super::*;
use crate::ui::context::{BoxStyle, TextLayoutSnapshot};

const CARET_SOLID_WINDOW_S: f64 = 0.5;
const CARET_BLINK_PERIOD_S: f64 = 0.53;

#[allow(clippy::too_many_arguments)]
fn apply_text_input_events(
    state: &mut TextEditState,
    preedit: Option<&str>,
    commit: Option<&str>,
    events: &[(Key, Modifiers)],
    multiline: bool,
    masked: bool,
    submit_on_enter: bool,
    tab_indent: bool,
    snap: Option<&TextLayoutSnapshot>,
) -> (bool, bool) {
    let before = state.text();
    let mut submitted = false;

    if let Some(pre) = preedit {
        if pre.is_empty() {
            state.clear_ime_preedit();
        } else {
            state.set_ime_preedit(String::from(pre));
        }
    }
    if let Some(committed) = commit {
        state.commit_ime(committed);
    }

    for &(key, mods) in events {
        let accel = (mods.ctrl || mods.super_key) && !mods.alt;
        if accel {
            match key {
                Key::Char('a' | 'A') => state.select_all(),
                Key::Char('c' | 'C') if !masked => {
                    if let Some(sel) = state.copy_selection() {
                        crate::os::clipboard::set_text(&sel);
                    }
                }
                Key::Char('x' | 'X') if !masked => {
                    if let Some(sel) = state.cut_selection() {
                        crate::os::clipboard::set_text(&sel);
                    }
                }
                Key::Char('v' | 'V') => {
                    if let Some(clip) = crate::os::clipboard::get_text() {
                        state.paste(&clip);
                    }
                }
                Key::Char('z' | 'Z') => {
                    if mods.shift {
                        let _ = state.redo();
                    } else {
                        let _ = state.undo();
                    }
                }
                Key::Char('y' | 'Y') => {
                    let _ = state.redo();
                }
                Key::Left => state.move_word_left(mods.shift),
                Key::Right => state.move_word_right(mods.shift),
                Key::Backspace => state.backspace_word(),
                Key::Delete => state.delete_word_forward(),
                Key::Home => state.move_home(mods.shift),
                Key::End => state.move_end(mods.shift),
                _ => {}
            }
            continue;
        }

        if mods.ctrl || mods.alt || mods.super_key {
            continue;
        }

        match key {
            Key::Backspace => state.backspace(),
            Key::Delete => state.delete_forward(),
            Key::Left => state.move_left(mods.shift),
            Key::Right => state.move_right(mods.shift),
            Key::Up if multiline => {
                if let Some(s) = snap {
                    let (next, px) = s.move_visual_vertical(state.cursor(), -1, state.preferred_x);
                    if mods.shift {
                        state.select_to(next);
                    } else {
                        state.set_cursor(next);
                    }
                    state.preferred_x = Some(px);
                } else {
                    state.move_up(mods.shift);
                }
            }
            Key::Down if multiline => {
                if let Some(s) = snap {
                    let (next, px) = s.move_visual_vertical(state.cursor(), 1, state.preferred_x);
                    if mods.shift {
                        state.select_to(next);
                    } else {
                        state.set_cursor(next);
                    }
                    state.preferred_x = Some(px);
                } else {
                    state.move_down(mods.shift);
                }
            }
            Key::PageUp if multiline => {
                if let Some(s) = snap {
                    let rows = (s.text_rect.h / s.line_height.max(1.0)).floor().max(1.0) as isize;
                    let (next, px) =
                        s.move_visual_vertical(state.cursor(), -rows, state.preferred_x);
                    if mods.shift {
                        state.select_to(next);
                    } else {
                        state.set_cursor(next);
                    }
                    state.preferred_x = Some(px);
                } else {
                    state.move_home(mods.shift);
                }
            }
            Key::PageDown if multiline => {
                if let Some(s) = snap {
                    let rows = (s.text_rect.h / s.line_height.max(1.0)).floor().max(1.0) as isize;
                    let (next, px) =
                        s.move_visual_vertical(state.cursor(), rows, state.preferred_x);
                    if mods.shift {
                        state.select_to(next);
                    } else {
                        state.set_cursor(next);
                    }
                    state.preferred_x = Some(px);
                } else {
                    state.move_end(mods.shift);
                }
            }
            Key::Home => {
                if multiline {
                    if let Some(s) = snap {
                        let edge = s.visual_line_edge(state.cursor(), false);
                        if mods.shift {
                            state.select_to(edge);
                        } else {
                            state.set_cursor(edge);
                        }
                    } else {
                        state.move_line_home(mods.shift);
                    }
                } else {
                    state.move_home(mods.shift);
                }
            }
            Key::End => {
                if multiline {
                    if let Some(s) = snap {
                        let edge = s.visual_line_edge(state.cursor(), true);
                        if mods.shift {
                            state.select_to(edge);
                        } else {
                            state.set_cursor(edge);
                        }
                    } else {
                        state.move_line_end(mods.shift);
                    }
                } else {
                    state.move_end(mods.shift);
                }
            }
            Key::Tab if multiline && tab_indent => {
                if mods.shift {
                    let cur = state.cursor();
                    let raw = state.text();
                    let line_start = raw[..cur.min(raw.len())].rfind('\n').map_or(0, |i| i + 1);
                    let spaces = raw[line_start..]
                        .bytes()
                        .take(4)
                        .take_while(|&b| b == b' ')
                        .count();
                    if spaces > 0 {
                        let new_cur = cur.saturating_sub(spaces).max(line_start);
                        state.set_cursor(line_start);
                        state.select_to(line_start + spaces);
                        state.insert_str("");
                        state.set_cursor(new_cur);
                    }
                } else {
                    state.insert_str("    ");
                }
            }
            Key::Space => state.insert_str(" "),
            Key::Enter if multiline && (!submit_on_enter || mods.shift) => state.insert_str("\n"),
            Key::Enter if !multiline || submit_on_enter => {
                submitted = true;
            }
            Key::Char(ch) if !ch.is_control() => {
                let mut utf8 = [0u8; 4];
                state.insert_str(ch.encode_utf8(&mut utf8));
            }
            _ => {}
        }
    }

    (state.text() != before, submitted)
}

fn display_byte_to_raw_byte(raw: &str, display_byte: usize, masked: bool) -> usize {
    if !masked {
        return display_byte.min(raw.len());
    }
    raw.char_indices()
        .nth(display_byte)
        .map_or(raw.len(), |(idx, _)| idx)
}

impl UiContext {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn text_input_node(
        &mut self,
        id_label: &str,
        state: &mut TextEditState,
        multiline: bool,
        masked: bool,
        submit_on_enter: bool,
        tab_indent: bool,
        enabled: bool,
    ) -> (usize, bool, bool) {
        let id = self.ids.id(id_label);
        let _ = self.ids.register_interactive(id);
        let disabled_prev =
            !enabled || !self.is_scope_enabled() || self.prev_disabled_ids.contains(&id);
        let focused = !disabled_prev && self.focused_id == Some(id);
        let hovered = !disabled_prev && self.hovered_id == Some(id);

        state.set_clock_s(self.elapsed_time_s());
        let prev_snap = self.prev_text_layouts.get(&id).cloned();

        // Wheel scroll for multiline textarea.
        if multiline && !disabled_prev && self.frame_scroll_delta[1] != 0.0 {
            if let Some(ref snap) = prev_snap {
                if self
                    .pointer_pos
                    .is_some_and(|[px, py]| snap.text_rect.contains(px, py))
                {
                    let max_y = (snap.total_h - snap.text_rect.h).max(0.0);
                    state.scroll_y =
                        (state.scroll_y - self.frame_scroll_delta[1] * 28.0).clamp(0.0, max_y);
                }
            }
        }

        let mut changed = false;
        let mut submitted = false;
        if !disabled_prev {
            if self.double_clicked_id == Some(id) {
                if let Some([px, py]) = self.pointer_pos {
                    if let Some(ref snap) = prev_snap {
                        let lx = px - snap.text_rect.x + state.scroll_x;
                        let ly = py - snap.text_rect.y + state.scroll_y;
                        let off = display_byte_to_raw_byte(
                            &state.text(),
                            snap.hit_test_local(lx, ly),
                            masked,
                        );
                        state.select_word_at(off);
                    } else {
                        state.select_all();
                    }
                } else {
                    state.select_all();
                }
            } else if let Some([px, py]) = self.pointer_pos {
                if self.just_pressed_id == Some(id) || self.pressed_id == Some(id) {
                    let hit_disp_byte = if let Some(ref snap) = prev_snap {
                        let lx = px - snap.text_rect.x + state.scroll_x;
                        let ly = py - snap.text_rect.y + state.scroll_y;
                        snap.hit_test_local(lx, ly)
                    } else if let Some(prev_r) = self.prev_rects.get(&id).copied() {
                        let inner = Rect::new(
                            prev_r.x + 10.0,
                            prev_r.y + 7.0,
                            (prev_r.w - 20.0).max(1.0),
                            (prev_r.h - 14.0).max(1.0),
                        );
                        let fallback = TextLayoutSnapshot::fallback_plain(
                            &state.display_text(),
                            inner,
                            self.theme.font_size,
                            1.35,
                            multiline,
                        );
                        fallback.hit_test_local(
                            px - inner.x + state.scroll_x,
                            py - inner.y + state.scroll_y,
                        )
                    } else {
                        state.cursor()
                    };
                    let off = display_byte_to_raw_byte(&state.text(), hit_disp_byte, masked);
                    if self.just_pressed_id == Some(id) {
                        if self.last_modifiers.shift {
                            state.select_to(off);
                        } else {
                            state.set_cursor(off);
                        }
                    } else {
                        state.select_to(off);
                    }
                }
            }
        }

        if focused {
            self.focused_is_text = true;
            if multiline && tab_indent {
                self.focused_tab_indent = true;
            }
            let preedit = self.pending_ime_preedit.take();
            let commit = self.pending_ime_commit.take();
            let events = core::mem::take(&mut self.pending_key_events);
            let (text_changed, sub) = apply_text_input_events(
                state,
                preedit.as_deref(),
                commit.as_deref(),
                &events,
                multiline,
                masked,
                submit_on_enter,
                tab_indent,
                prev_snap.as_ref(),
            );
            changed = text_changed;
            submitted = sub;
            let caret_pos = if masked {
                let raw = state.text();
                let clamped = state.cursor().min(raw.len());
                let prefix_chars = raw[..clamped].chars().count();
                let preedit_chars = state.ime_preedit().map_or(0, |p| p.chars().count());
                prefix_chars + preedit_chars
            } else {
                state.cursor() + state.ime_preedit().map_or(0, str::len)
            };

            // Keep caret in view by updating scroll_x (single-line) or scroll_y (multi-line).
            if let Some(ref snap) = prev_snap {
                let (_, cx, cy, ch) = snap.caret_local(caret_pos);
                if multiline {
                    if cy + ch - state.scroll_y > snap.text_rect.h {
                        state.scroll_y = (cy + ch - snap.text_rect.h).max(0.0);
                    } else if cy - state.scroll_y < 0.0 {
                        state.scroll_y = cy.max(0.0);
                    }
                    let max_y = (snap.total_h - snap.text_rect.h).max(0.0);
                    state.scroll_y = state.scroll_y.clamp(0.0, max_y);
                    state.scroll_x = 0.0;
                } else {
                    let visible_w = (snap.text_rect.w - 4.0).max(1.0);
                    if cx - state.scroll_x > visible_w {
                        state.scroll_x = (cx - visible_w).max(0.0);
                    } else if cx - state.scroll_x < 0.0 {
                        state.scroll_x = cx.max(0.0);
                    }
                    let max_x = (snap.total_w - snap.text_rect.w + 6.0).max(0.0);
                    state.scroll_x = state.scroll_x.clamp(0.0, max_x);
                    state.scroll_y = 0.0;
                }
            }

            // Caret blink scheduled via one-shot wake timer (0% idle CPU between blinks).
            let since = (self.elapsed_time_s() - state.last_activity_time_s).max(0.0);
            let caret_visible = if since < CARET_SOLID_WINDOW_S {
                true
            } else {
                let phase = ((since - CARET_SOLID_WINDOW_S) / CARET_BLINK_PERIOD_S) as u64;
                phase.is_multiple_of(2)
            };
            let next_blink_delay = if since < CARET_SOLID_WINDOW_S {
                CARET_SOLID_WINDOW_S - since
            } else {
                CARET_BLINK_PERIOD_S - ((since - CARET_SOLID_WINDOW_S) % CARET_BLINK_PERIOD_S)
            };
            self.request_wake_in(next_blink_delay.max(0.02));
            self.focused_caret_visible = caret_visible;

            self.focused_caret = Some((id, caret_pos));
            self.focused_text_scroll = Some((id, state.scroll_x, state.scroll_y));
            self.focused_selection = state.selection_range().map(|(s0, s1)| {
                if masked {
                    let raw = state.text();
                    let c0 = raw[..s0.min(raw.len())].chars().count();
                    let c1 = raw[..s1.min(raw.len())].chars().count();
                    (id, c0, c1)
                } else {
                    (id, s0, s1)
                }
            });
        } else {
            // Keep scroll offset clamped when unfocused.
            if !multiline {
                state.scroll_x = 0.0;
            }
        }

        let (display, semantic_val) = if masked {
            let disp_len = state.display_text().chars().count();
            let sem_len = state.text().chars().count();
            ("*".repeat(disp_len), "*".repeat(sem_len))
        } else {
            (state.display_text(), state.text())
        };
        let border_col = if focused {
            self.theme.primary
        } else if hovered {
            self.theme.text_muted
        } else {
            self.theme.border
        };

        let style = Style {
            pad_l: 10.0,
            pad_r: 10.0,
            pad_t: 7.0,
            pad_b: 7.0,
            bg: Some(self.theme.surface_alt),
            fg: Some(self.theme.text),
            border_width: if focused { 2.0 } else { 1.0 },
            border_color: border_col,
            radius: self.theme.radius,
            font_size: Some(self.theme.font_size),
            wrap: multiline,
            ellipsis: !multiline && !focused,
            ..Style::default()
        };

        let mut node = LayoutNode::new_leaf(id, Role::TextInput, String::from(id_label));
        node.style = style;
        node.semantic_value = Some(semantic_val);
        node.payload = NodePayload::Text(display);
        node.enabled = enabled && self.is_scope_enabled();
        node.focusable = node.enabled;
        node.hit_testable = true;
        if !node.enabled {
            node.style.fg = Some(self.theme.text_muted);
            node.style.border_color = self.theme.border;
        }
        let idx = self.alloc_node(node, true);

        (idx, changed, submitted)
    }

    /// Single-line focusable text input backed by a UTF-8 gap buffer, IME, clipboard, and undo history.
    ///
    /// Returns a [`TextInputResponse`] (with `.changed()`, `.submitted()`, `.caret_rect()`, `.placeholder(text)`).
    pub fn input(&mut self, id_label: &str, state: &mut TextEditState) -> TextInputResponse<'_> {
        TextInput::new(id_label, state).show(self)
    }

    /// Single-line focusable password input masking displayed characters with `*` and disabling clipboard copy/cut.
    pub fn password_input(
        &mut self,
        id_label: &str,
        state: &mut TextEditState,
    ) -> TextInputResponse<'_> {
        TextInput::new(id_label, state).password(true).show(self)
    }

    /// Multi-line focusable text editor backed by a UTF-8 gap buffer, IME, clipboard, and undo history.
    ///
    /// For `submit_on_enter` or `tab_indent`, configure via [`TextArea::new`].
    pub fn textarea(&mut self, id_label: &str, state: &mut TextEditState) -> TextInputResponse<'_> {
        TextArea::new(id_label, state).show(self)
    }
}

/// Configure-before-build single-line text input widget.
pub struct TextInput<'a> {
    id_label: &'a str,
    state: &'a mut TextEditState,
    placeholder: Option<&'a str>,
    password: bool,
    mono: bool,
    enabled: bool,
    caret_color: Option<Color>,
    placeholder_color: Option<Color>,
    selection_bg: Option<Color>,
    focus_border_width: Option<f32>,
    style: Option<BoxStyle>,
}

impl<'a> TextInput<'a> {
    /// Creates a single-line text input bound to `state`.
    pub fn new(id_label: &'a str, state: &'a mut TextEditState) -> Self {
        Self {
            id_label,
            state,
            placeholder: None,
            password: false,
            mono: false,
            enabled: true,
            caret_color: None,
            placeholder_color: None,
            selection_bg: None,
            focus_border_width: None,
            style: None,
        }
    }

    /// Sets placeholder hint text displayed when empty.
    pub fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = Some(text);
        self
    }

    /// Masks input characters with `*` and disables clipboard copy/cut when `true`.
    pub fn password(mut self, masked: bool) -> Self {
        self.password = masked;
        self
    }

    /// Uses a monospace font family when `true`.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Sets whether this text input is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Overrides the text caret color when focused (defaults to `theme.primary`).
    pub fn caret_color(mut self, color: Color) -> Self {
        self.caret_color = Some(color);
        self
    }

    /// Overrides the placeholder text color when empty (defaults to `theme.text_muted`).
    pub fn placeholder_color(mut self, color: Color) -> Self {
        self.placeholder_color = Some(color);
        self
    }

    /// Overrides the text selection highlight background color.
    pub fn selection_bg(mut self, color: Color) -> Self {
        self.selection_bg = Some(color);
        self
    }

    /// Overrides the border width in logical points while this input holds focus (default `2.0`).
    pub fn focus_border_width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.focus_border_width = Some(width.max(0.0));
        }
        self
    }

    /// Applies a reusable [`BoxStyle`] token to this text input.
    pub fn style(mut self, style: &BoxStyle) -> Self {
        self.style = Some(style.clone());
        self
    }

    /// Emits this text input into `ui` and returns its [`TextInputResponse`].
    pub fn show(self, ui: &mut UiContext) -> TextInputResponse<'_> {
        let (idx, changed, submitted) = ui.text_input_node(
            self.id_label,
            self.state,
            false,
            self.password,
            true,
            false,
            self.enabled,
        );
        let mut resp = TextInputResponse {
            ui,
            node_idx: idx,
            changed,
            submitted,
        };
        if let Some(ref st) = self.style {
            resp = resp.apply(st);
        }
        if let Some(ph) = self.placeholder {
            resp.ui.extra_mut(idx).placeholder = Some(String::from(ph));
        }
        if self.mono {
            resp.ui.nodes[idx].style.mono = true;
        }
        if let Some(c) = self.caret_color {
            resp.ui.extra_mut(idx).caret_color = Some(c);
        }
        if let Some(c) = self.placeholder_color {
            resp.ui.extra_mut(idx).placeholder_color = Some(c);
        }
        if let Some(c) = self.selection_bg {
            resp.ui.extra_mut(idx).selection_bg = Some(c);
        }
        if let Some(w) = self.focus_border_width {
            if resp.focused() {
                resp.ui.nodes[idx].style.border_width = w;
            }
        }
        resp
    }
}

/// Configure-before-build multi-line text area widget.
pub struct TextArea<'a> {
    id_label: &'a str,
    state: &'a mut TextEditState,
    placeholder: Option<&'a str>,
    submit_on_enter: bool,
    tab_indent: bool,
    mono: bool,
    enabled: bool,
    caret_color: Option<Color>,
    placeholder_color: Option<Color>,
    selection_bg: Option<Color>,
    focus_border_width: Option<f32>,
    style: Option<BoxStyle>,
}

impl<'a> TextArea<'a> {
    /// Creates a multi-line text area bound to `state`.
    pub fn new(id_label: &'a str, state: &'a mut TextEditState) -> Self {
        Self {
            id_label,
            state,
            placeholder: None,
            submit_on_enter: false,
            tab_indent: false,
            mono: false,
            enabled: true,
            caret_color: None,
            placeholder_color: None,
            selection_bg: None,
            focus_border_width: None,
            style: None,
        }
    }

    /// Sets placeholder hint text displayed when empty.
    pub fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = Some(text);
        self
    }

    /// Submits on `Enter` (while `Shift+Enter` inserts a newline) when `true`.
    pub fn submit_on_enter(mut self, submit: bool) -> Self {
        self.submit_on_enter = submit;
        self
    }

    /// Inserts/removes 4-space indentation on `Tab`/`Shift+Tab` instead of moving focus when `true`.
    pub fn tab_indent(mut self, indent: bool) -> Self {
        self.tab_indent = indent;
        self
    }

    /// Uses a monospace font family when `true`.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Sets whether this text area is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Overrides the text caret color when focused (defaults to `theme.primary`).
    pub fn caret_color(mut self, color: Color) -> Self {
        self.caret_color = Some(color);
        self
    }

    /// Overrides the placeholder text color when empty (defaults to `theme.text_muted`).
    pub fn placeholder_color(mut self, color: Color) -> Self {
        self.placeholder_color = Some(color);
        self
    }

    /// Overrides the text selection highlight background color.
    pub fn selection_bg(mut self, color: Color) -> Self {
        self.selection_bg = Some(color);
        self
    }

    /// Overrides the border width in logical points while this text area holds focus (default `2.0`).
    pub fn focus_border_width(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.focus_border_width = Some(width.max(0.0));
        }
        self
    }

    /// Applies a reusable [`BoxStyle`] token to this text area.
    pub fn style(mut self, style: &BoxStyle) -> Self {
        self.style = Some(style.clone());
        self
    }

    /// Emits this text area into `ui` and returns its [`TextInputResponse`].
    pub fn show(self, ui: &mut UiContext) -> TextInputResponse<'_> {
        let (idx, changed, submitted) = ui.text_input_node(
            self.id_label,
            self.state,
            true,
            false,
            self.submit_on_enter,
            self.tab_indent,
            self.enabled,
        );
        let mut resp = TextInputResponse {
            ui,
            node_idx: idx,
            changed,
            submitted,
        };
        if let Some(ref st) = self.style {
            resp = resp.apply(st);
        }
        if let Some(ph) = self.placeholder {
            resp.ui.extra_mut(idx).placeholder = Some(String::from(ph));
        }
        if self.mono {
            resp.ui.nodes[idx].style.mono = true;
        }
        if let Some(c) = self.caret_color {
            resp.ui.extra_mut(idx).caret_color = Some(c);
        }
        if let Some(c) = self.placeholder_color {
            resp.ui.extra_mut(idx).placeholder_color = Some(c);
        }
        if let Some(c) = self.selection_bg {
            resp.ui.extra_mut(idx).selection_bg = Some(c);
        }
        if let Some(w) = self.focus_border_width {
            if resp.focused() {
                resp.ui.nodes[idx].style.border_width = w;
            }
        }
        resp
    }
}

impl crate::ui::context::Widget for TextInput<'_> {
    type Response<'u> = TextInputResponse<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        TextInput::show(self, ui)
    }
}

impl crate::ui::context::Widget for TextArea<'_> {
    type Response<'u> = TextInputResponse<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        TextArea::show(self, ui)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::draw::DrawCmd;
    use crate::ui::types::PointerButton;

    #[test]
    fn text_input_reports_clicks_even_while_already_focused() {
        let mut ui = UiContext::new();
        let mut state = TextEditState::new();
        let frame = |ui: &mut UiContext, state: &mut TextEditState| -> (bool, bool) {
            ui.begin_frame(400.0, 200.0, 1.0);
            let resp = ui.input("kb_in", state);
            let out = (resp.clicked(), resp.focused());
            ui.end_frame();
            out
        };
        assert_eq!(frame(&mut ui, &mut state), (false, false));
        let b = ui
            .semantics()
            .iter()
            .find(|n| n.label == "kb_in")
            .expect("kb_in node")
            .bounds;
        let tap = |ui: &mut UiContext| {
            ui.on_pointer_move(b.x + 8.0, b.y + b.h * 0.5);
            ui.on_pointer_down(PointerButton::Left);
            ui.on_pointer_up(PointerButton::Left);
        };

        tap(&mut ui);
        assert_eq!(frame(&mut ui, &mut state), (true, true));
        assert_eq!(frame(&mut ui, &mut state), (false, true));

        // A second tap on the already-focused input fires again.
        tap(&mut ui);
        assert_eq!(frame(&mut ui, &mut state), (true, true));
    }

    #[test]
    fn text_input_custom_caret_placeholder_selection_focus_border_and_style() {
        let mut ui = UiContext::new();
        let mut state = TextEditState::new();
        let ph_col = Color::from_hex(0x94A3B8);
        let caret_col = Color::from_hex(0xF43F5E);
        let sel_col = Color::rgba(34, 197, 94, 120);
        let box_style = BoxStyle::new().w(280.0).r(10.0);

        ui.begin_frame(400.0, 200.0, 1.0);
        ui.add(
            TextInput::new("search_in", &mut state)
                .placeholder("Search...")
                .placeholder_color(ph_col)
                .caret_color(caret_col)
                .selection_bg(sel_col)
                .focus_border_width(3.0)
                .style(&box_style),
        );
        ui.end_frame();

        let bounds = ui
            .semantics()
            .iter()
            .find(|n| n.label == "search_in")
            .expect("search_in node")
            .bounds;
        assert!((bounds.w - 280.0).abs() < 0.5);

        let has_placeholder = ui.draw_list().base_cmds.iter().any(|cmd| {
            matches!(cmd, DrawCmd::Text { text, color, .. } if text == "Search..." && *color == ph_col)
        });
        assert!(has_placeholder, "expected placeholder with custom color");

        let has_styled_radius = ui.draw_list().base_cmds.iter().any(|cmd| {
            matches!(cmd, DrawCmd::Rect { radius, border_width, .. } if (*radius - 10.0).abs() < 1e-4 && (*border_width - 1.0).abs() < 1e-4)
        });
        assert!(
            has_styled_radius,
            "expected BoxStyle radius and unfocused border width"
        );

        // Focus the input on frame 2, then select all on frame 3.
        ui.on_pointer_move(bounds.x + 12.0, bounds.y + 10.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        state.insert_str("hello");

        ui.begin_frame(400.0, 200.0, 1.0);
        TextInput::new("search_in", &mut state)
            .placeholder("Search...")
            .placeholder_color(ph_col)
            .caret_color(caret_col)
            .selection_bg(sel_col)
            .focus_border_width(3.0)
            .style(&box_style)
            .show(&mut ui);
        ui.end_frame();

        state.select_all();
        ui.begin_frame(400.0, 200.0, 1.0);
        TextInput::new("search_in", &mut state)
            .placeholder("Search...")
            .placeholder_color(ph_col)
            .caret_color(caret_col)
            .selection_bg(sel_col)
            .focus_border_width(3.0)
            .style(&box_style)
            .show(&mut ui);
        ui.end_frame();

        let has_focus_bd = ui.draw_list().base_cmds.iter().any(|cmd| {
            matches!(cmd, DrawCmd::Rect { border_width, .. } if (*border_width - 3.0).abs() < 1e-4)
        });
        assert!(has_focus_bd, "expected focused border width 3.0");

        let has_sel_bg = ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|cmd| matches!(cmd, DrawCmd::Rect { bg, .. } if *bg == sel_col));
        assert!(
            has_sel_bg,
            "expected selection highlight with custom selection_bg"
        );

        let has_caret = ui.draw_list().base_cmds.iter().any(|cmd| {
            matches!(cmd, DrawCmd::Rect { rect, bg, .. } if *bg == caret_col && (rect.w - 2.0).abs() < 0.5)
        });
        assert!(has_caret, "expected caret rect with custom caret_color");
    }

    #[test]
    fn text_area_custom_caret_placeholder_selection_focus_border_and_style() {
        let mut ui = UiContext::new();
        let mut state = TextEditState::new();
        let ph_col = Color::from_hex(0x64748B);
        let caret_col = Color::from_hex(0x38BDF8);
        let sel_col = Color::rgba(168, 85, 247, 110);
        let box_style = BoxStyle::new().w(300.0).h(120.0).r(12.0);

        ui.begin_frame(400.0, 300.0, 1.0);
        ui.add(
            TextArea::new("notes_area", &mut state)
                .placeholder("Write notes...")
                .placeholder_color(ph_col)
                .caret_color(caret_col)
                .selection_bg(sel_col)
                .focus_border_width(4.0)
                .style(&box_style),
        );
        ui.end_frame();

        let bounds = ui
            .semantics()
            .iter()
            .find(|n| n.label == "notes_area")
            .expect("notes_area node")
            .bounds;
        assert!((bounds.w - 300.0).abs() < 0.5);
        assert!((bounds.h - 120.0).abs() < 0.5);

        let has_placeholder = ui.draw_list().base_cmds.iter().any(|cmd| {
            matches!(cmd, DrawCmd::Text { text, color, .. } if text == "Write notes..." && *color == ph_col)
        });
        assert!(
            has_placeholder,
            "expected textarea placeholder with custom color"
        );

        // Focus the textarea on frame 2, then select all on frame 3.
        ui.on_pointer_move(bounds.x + 12.0, bounds.y + 12.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        state.insert_str("line one\nline two");

        ui.begin_frame(400.0, 300.0, 1.0);
        ui.add(
            TextArea::new("notes_area", &mut state)
                .placeholder("Write notes...")
                .placeholder_color(ph_col)
                .caret_color(caret_col)
                .selection_bg(sel_col)
                .focus_border_width(4.0)
                .style(&box_style),
        );
        ui.end_frame();

        state.select_all();
        ui.begin_frame(400.0, 300.0, 1.0);
        ui.add(
            TextArea::new("notes_area", &mut state)
                .placeholder("Write notes...")
                .placeholder_color(ph_col)
                .caret_color(caret_col)
                .selection_bg(sel_col)
                .focus_border_width(4.0)
                .style(&box_style),
        );
        ui.end_frame();

        let has_focus_bd = ui.draw_list().base_cmds.iter().any(|cmd| {
            matches!(cmd, DrawCmd::Rect { border_width, .. } if (*border_width - 4.0).abs() < 1e-4)
        });
        assert!(has_focus_bd, "expected focused textarea border width 4.0");

        let has_sel_bg = ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|cmd| matches!(cmd, DrawCmd::Rect { bg, .. } if *bg == sel_col));
        assert!(
            has_sel_bg,
            "expected textarea selection highlight with custom selection_bg"
        );

        let has_caret = ui.draw_list().base_cmds.iter().any(|cmd| {
            matches!(cmd, DrawCmd::Rect { rect, bg, .. } if *bg == caret_col && (rect.w - 2.0).abs() < 0.5)
        });
        assert!(
            has_caret,
            "expected textarea caret rect with custom caret_color"
        );
    }
}
