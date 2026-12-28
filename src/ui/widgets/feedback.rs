use super::*;
use crate::ui::context::BoxStyle;

/// Severity level for [`ToastItem`] notifications.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastLevel {
    /// Neutral informational toast.
    #[default]
    Info,
    /// Positive confirmation toast.
    Success,
    /// Caution / non-fatal warning toast.
    Warning,
    /// Error / failure alert toast.
    Error,
}

/// Single notification entry inside [`ToastQueue`].
#[derive(Clone, Debug, PartialEq)]
pub struct ToastItem {
    /// Unique monotonic toast identifier.
    pub id: u64,
    /// Visual severity category.
    pub level: ToastLevel,
    /// Toast body text message.
    pub message: String,
    /// Visible lifetime in seconds before automatic expiry.
    pub duration_s: f64,
    pub(crate) created_at_s: Option<f64>,
}

/// Viewport corner anchor for [`ToastQueue`] overlays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastCorner {
    /// Bottom-right viewport corner (default).
    #[default]
    BottomRight,
    /// Top-right viewport corner.
    TopRight,
    /// Bottom-left viewport corner.
    BottomLeft,
    /// Top-left viewport corner.
    TopLeft,
}

/// Visual style for the dismiss button rendered on default [`ToastQueue`] cards.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ToastCloseStyle {
    /// Subtle borderless ghost icon button that highlights on hover (default).
    #[default]
    Ghost,
    /// Rounded tinted box button with centered vector close icon.
    Boxed,
    /// Circular button with centered vector close icon.
    Circle,
    /// Custom text label button (for example `"Dismiss"` or `"OK"`).
    Text(String),
    /// Custom SVG path `d` string rendered inside the centered close button.
    SvgPath(String),
    /// Omit the close button (toasts still auto-expire unless `duration_s <= 0.0`).
    Hidden,
}

/// Visual styling overrides for default toast cards rendered by [`UiContext::toasts`].
#[derive(Clone, Debug, PartialEq)]
pub struct ToastStyle {
    /// Card background color (defaults to `theme.surface`).
    pub bg: Option<Color>,
    /// Card border width in logical points (defaults to `1.0`).
    pub border_width: Option<f32>,
    /// Card border color (defaults to `theme.border`).
    pub border_color: Option<Color>,
    /// Card corner radius in logical points (defaults to `theme.radius`).
    pub radius: Option<f32>,
    /// Card inner padding in logical points (defaults to `10.0`).
    pub padding: Option<f32>,
    /// Spacing between accent bar, message, and close button in logical points (defaults to `8.0`).
    pub gap: Option<f32>,
    /// Message text color (defaults to `theme.text`).
    pub fg: Option<Color>,
    /// Message font size in logical points (defaults to `13.0`).
    pub font_size: Option<f32>,
    /// Drop shadow `(blur_radius, color)`. `None` disables shadow.
    pub shadow: Option<(f32, Color)>,
    /// Enables frosted-glass backdrop blur (`.glass()`) on each toast card.
    pub glass: bool,
    /// Whether to show the left-side severity accent bar (defaults to `true`).
    pub show_accent_bar: bool,
    /// Dismiss button style (defaults to [`ToastCloseStyle::Ghost`]).
    pub close_style: ToastCloseStyle,
    /// Optional close button background color override.
    pub close_bg: Option<Color>,
    /// Optional close button hover background color override.
    pub close_hover_bg: Option<Color>,
    /// Optional close button icon/text foreground color override (defaults to `theme.text_muted`).
    pub close_fg: Option<Color>,
    /// Optional close button size in logical points (defaults to `24.0`).
    pub close_size: Option<f32>,
}

impl Default for ToastStyle {
    fn default() -> Self {
        Self {
            bg: None,
            border_width: None,
            border_color: None,
            radius: None,
            padding: None,
            gap: None,
            fg: None,
            font_size: None,
            shadow: Some((12.0, Color::rgba(0, 0, 0, 120))),
            glass: false,
            show_accent_bar: true,
            close_style: ToastCloseStyle::Ghost,
            close_bg: None,
            close_hover_bg: None,
            close_fg: None,
            close_size: None,
        }
    }
}

impl ToastStyle {
    /// Overrides the toast card background color.
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Overrides the toast card border width and color.
    pub fn bd(mut self, width: f32, color: Color) -> Self {
        self.border_width = Some(width.max(0.0));
        self.border_color = Some(color);
        self
    }

    /// Overrides the toast card corner radius.
    pub fn r(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.0));
        self
    }

    /// Overrides the toast card inner padding.
    pub fn p(mut self, padding: f32) -> Self {
        self.padding = Some(padding.max(0.0));
        self
    }

    /// Overrides the spacing between toast elements.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap.max(0.0));
        self
    }

    /// Overrides the toast message text color.
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Overrides the toast message font size in logical points.
    pub fn sz(mut self, font_size: f32) -> Self {
        self.font_size = Some(font_size.max(8.0));
        self
    }

    /// Sets or disables (`None`) the toast card drop shadow.
    pub fn shadow(mut self, shadow: Option<(f32, Color)>) -> Self {
        self.shadow = shadow;
        self
    }

    /// Enables or disables frosted-glass backdrop blur on toast cards.
    pub fn glass(mut self, enabled: bool) -> Self {
        self.glass = enabled;
        self
    }

    /// Shows or hides the left-side severity accent bar.
    pub fn show_accent_bar(mut self, show: bool) -> Self {
        self.show_accent_bar = show;
        self
    }

    /// Sets the close button visual style.
    pub fn close_style(mut self, style: ToastCloseStyle) -> Self {
        self.close_style = style;
        self
    }

    /// Overrides the close button background color.
    pub fn close_bg(mut self, color: Color) -> Self {
        self.close_bg = Some(color);
        self
    }

    /// Overrides the close button hover background color.
    pub fn close_hover_bg(mut self, color: Color) -> Self {
        self.close_hover_bg = Some(color);
        self
    }

    /// Overrides the close button icon/text foreground color.
    pub fn close_fg(mut self, color: Color) -> Self {
        self.close_fg = Some(color);
        self
    }

    /// Overrides the close button size in logical points.
    pub fn close_size(mut self, size: f32) -> Self {
        self.close_size = Some(size.max(16.0));
        self
    }
}

/// Auto-dismissing stack of toast notifications rendered by [`UiContext::toasts`] or [`UiContext::toasts_with`].
#[derive(Clone, Debug, Default)]
pub struct ToastQueue {
    items: Vec<ToastItem>,
    next_id: u64,
    /// Anchor corner on the viewport.
    pub corner: ToastCorner,
    /// Optional maximum toast card width in logical points (defaults to `320.0`).
    pub max_width: Option<f32>,
    /// Optional accent color override for [`ToastLevel::Info`].
    pub info_color: Option<Color>,
    /// Optional accent color override for [`ToastLevel::Success`].
    pub success_color: Option<Color>,
    /// Optional accent color override for [`ToastLevel::Warning`].
    pub warning_color: Option<Color>,
    /// Optional accent color override for [`ToastLevel::Error`].
    pub error_color: Option<Color>,
    /// Card and close-button styling overrides used by [`UiContext::toasts`].
    pub style: ToastStyle,
}

impl ToastQueue {
    /// Creates an empty toast notification queue.
    pub fn new() -> Self {
        Self::default()
    }

    /// Pushes an informational toast lasting `3.5` seconds.
    pub fn push(&mut self, message: impl Into<String>) -> u64 {
        self.push_with(ToastLevel::Info, message, 3.5)
    }

    /// Pushes an informational toast lasting `3.5` seconds.
    pub fn info(&mut self, message: impl Into<String>) -> u64 {
        self.push_with(ToastLevel::Info, message, 3.5)
    }

    /// Pushes a success toast lasting `3.5` seconds.
    pub fn success(&mut self, message: impl Into<String>) -> u64 {
        self.push_with(ToastLevel::Success, message, 3.5)
    }

    /// Pushes a warning toast lasting `4.5` seconds.
    pub fn warn(&mut self, message: impl Into<String>) -> u64 {
        self.push_with(ToastLevel::Warning, message, 4.5)
    }

    /// Pushes an error toast lasting `5.5` seconds.
    pub fn error(&mut self, message: impl Into<String>) -> u64 {
        self.push_with(ToastLevel::Error, message, 5.5)
    }

    /// Pushes a toast with explicit severity level and auto-dismiss duration in seconds (`<= 0.0` persists until closed).
    pub fn push_with(
        &mut self,
        level: ToastLevel,
        message: impl Into<String>,
        duration_s: f64,
    ) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.items.push(ToastItem {
            id,
            level,
            message: message.into(),
            duration_s,
            created_at_s: None,
        });
        id
    }

    /// Removes a specific toast by ID. Returns `true` if a matching toast was removed.
    pub fn dismiss(&mut self, id: u64) -> bool {
        let before = self.items.len();
        self.items.retain(|item| item.id != id);
        self.items.len() != before
    }

    /// Returns a slice of currently active toasts.
    pub fn items(&self) -> &[ToastItem] {
        &self.items
    }

    /// Resolves the severity accent color for `level` using queue overrides or `theme`.
    pub fn accent_color(&self, level: ToastLevel, theme: &Theme) -> Color {
        match level {
            ToastLevel::Info => self.info_color.unwrap_or(theme.primary),
            ToastLevel::Success => self.success_color.unwrap_or(Color::from_hex(0x22C55E)),
            ToastLevel::Warning => self.warning_color.unwrap_or(Color::from_hex(0xF59E0B)),
            ToastLevel::Error => self.error_color.unwrap_or(Color::from_hex(0xEF4444)),
        }
    }

    /// Clears all active toasts.
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Returns the number of currently queued toasts.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` when no toasts are active.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// Configure-before-build determinate or indeterminate progress bar widget.
#[derive(Clone, Debug)]
pub struct ProgressBar {
    progress: f32,
    indeterminate: Option<bool>,
    fill: Option<Color>,
    track_bg: Option<Color>,
    track_bd: Option<(f32, Color)>,
    fill_h: Option<f32>,
    fill_radius: Option<f32>,
    style: Option<BoxStyle>,
}

impl ProgressBar {
    /// Creates a progress bar with `progress` in `0.0..=1.0` (values `< 0.0` or non-finite default to indeterminate).
    pub fn new(progress: f32) -> Self {
        Self {
            progress,
            indeterminate: None,
            fill: None,
            track_bg: None,
            track_bd: None,
            fill_h: None,
            fill_radius: None,
            style: None,
        }
    }

    /// Overrides the active fill bar color (defaults to `theme.primary`).
    pub fn fill(mut self, color: Color) -> Self {
        self.fill = Some(color);
        self
    }

    /// Overrides the outer track background color (defaults to `theme.surface_alt`).
    pub fn track_bg(mut self, color: Color) -> Self {
        self.track_bg = Some(color);
        self
    }

    /// Overrides the outer track border width and color (defaults to `1.0` and `theme.border`).
    pub fn track_bd(mut self, width: f32, color: Color) -> Self {
        if width.is_finite() {
            self.track_bd = Some((width.max(0.0), color));
        }
        self
    }

    /// Overrides the inner fill bar height in logical points (outer track adds `2.0` vertical padding, default `8.0`).
    pub fn fill_h(mut self, height: f32) -> Self {
        if height.is_finite() {
            self.fill_h = Some(height.max(2.0));
        }
        self
    }

    /// Overrides the fill bar corner radius in logical points (defaults to half of `fill_h`).
    pub fn fill_radius(mut self, radius: f32) -> Self {
        if radius.is_finite() {
            self.fill_radius = Some(radius.max(0.0));
        }
        self
    }

    /// Enables or disables animated indeterminate sliding indicator mode.
    pub fn indeterminate(mut self, enabled: bool) -> Self {
        self.indeterminate = Some(enabled);
        self
    }

    /// Applies a reusable [`BoxStyle`] token to the outer track container.
    pub fn style(mut self, style: &BoxStyle) -> Self {
        self.style = Some(style.clone());
        self
    }

    /// Emits this progress bar into `ui` and returns its [`StyleBuilder`].
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let ordinal = ui
            .container_stack
            .last()
            .map_or(0, |&p| ui.nodes[p].child_count as usize);
        ui.ids.push_u64(ordinal as u64);
        let id = ui.ids.id("__progress_bar__");
        ui.ids.pop_id();

        let indeterminate = self
            .indeterminate
            .unwrap_or_else(|| !self.progress.is_finite() || self.progress < 0.0);
        let fill_col = self.fill.unwrap_or(ui.theme.primary);
        let surface_alt = ui.theme.surface_alt;
        let border = ui.theme.border;
        let fh = self.fill_h.unwrap_or(8.0);
        let pad = 1.0_f32;
        let outer_h = fh + pad * 2.0;
        let inner_r = self.fill_radius.unwrap_or(fh * 0.5);
        let outer_r = if self.fill_radius.is_some() {
            if inner_r > 0.0 {
                inner_r + pad
            } else {
                0.0
            }
        } else {
            outer_h * 0.5
        };

        let builder = if indeterminate {
            ui.has_active_indeterminate = true;
            let phase = ((ui.elapsed_time_s() * 0.85) % 1.0) as f32;
            let lead = (phase * 1.35 - 0.35).clamp(0.0, 0.68);
            let fill_w = 0.32_f32;
            let trail = (1.0 - lead - fill_w).max(0.001);
            ui.container_with_id(AxisKind::Row, "ProgressBar", id, |ui| {
                if lead > 0.001 {
                    ui.txt("").grow(lead).h(fh);
                }
                ui.txt("").grow(fill_w).h(fh).bg(fill_col).r(inner_r);
                ui.txt("").grow(trail).h(fh);
            })
        } else {
            let norm = if self.progress.is_finite() {
                self.progress.clamp(0.0, 1.0)
            } else {
                0.0
            };
            ui.container_with_id(AxisKind::Row, "ProgressBar", id, |ui| {
                if norm >= 0.999 {
                    ui.txt("").grow(1.0).h(fh).bg(fill_col).r(inner_r);
                } else if norm <= 0.001 {
                    ui.txt("").grow(1.0).h(fh);
                } else {
                    ui.txt("").grow(norm).h(fh).bg(fill_col).r(inner_r);
                    ui.txt("").grow((1.0 - norm).max(0.001)).h(fh);
                }
            })
        };

        let sem_val = if indeterminate {
            String::from("indeterminate")
        } else {
            let norm = if self.progress.is_finite() {
                self.progress.clamp(0.0, 1.0)
            } else {
                0.0
            };
            format!("{:.0}%", norm * 100.0)
        };
        builder.ui.nodes[builder.node_idx].role = Role::ProgressBar;
        builder.ui.nodes[builder.node_idx].semantic_value = Some(sem_val);
        let mut builder = builder
            .w(180.0)
            .h(outer_h)
            .p(pad)
            .bg(surface_alt)
            .bd(1.0, border)
            .r(outer_r)
            .clip();
        if let Some(ref st) = self.style {
            builder = builder.apply(st);
        }
        if let Some(bg) = self.track_bg {
            builder = builder.bg(bg);
        }
        if let Some((w, c)) = self.track_bd {
            builder = builder.bd(w, c);
        }
        builder
    }
}

impl crate::ui::context::Widget for ProgressBar {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        ProgressBar::show(self, ui)
    }
}

/// Configure-before-build animated vector loading spinner widget.
#[derive(Clone, Copy, Debug)]
pub struct Spinner {
    color: Option<Color>,
    size: f32,
    thickness: Option<f32>,
    speed: f32,
    segments: usize,
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Spinner {
    /// Creates a loading spinner with default `20x20` size, `1.0` speed, and `12` segments.
    pub fn new() -> Self {
        Self {
            color: None,
            size: 20.0,
            thickness: None,
            speed: 1.0,
            segments: 12,
        }
    }

    /// Overrides the base color of the spinner segments (defaults to `theme.primary`).
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the width and height of the spinner in logical points (default `20.0`).
    pub fn size(mut self, size: f32) -> Self {
        if size.is_finite() {
            self.size = size.max(8.0);
        }
        self
    }

    /// Sets the stroke thickness of spinner segments in logical points.
    pub fn thickness(mut self, width: f32) -> Self {
        if width.is_finite() {
            self.thickness = Some(width.max(0.5));
        }
        self
    }

    /// Sets the rotational speed multiplier (default `1.0`; negative reverses direction).
    pub fn speed(mut self, multiplier: f32) -> Self {
        if multiplier.is_finite() {
            self.speed = multiplier;
        }
        self
    }

    /// Sets the number of arc segments (clamped to `4..=32`, default `12`).
    pub fn segments(mut self, count: usize) -> Self {
        self.segments = count.clamp(4, 32);
        self
    }

    /// Emits this spinner into `ui` and returns its [`StyleBuilder`].
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        ui.has_active_indeterminate = true;
        let ordinal = ui
            .container_stack
            .last()
            .map_or(0, |&p| ui.nodes[p].child_count as usize);
        ui.ids.push_u64(ordinal as u64);
        let id = ui.ids.id("__spinner__");
        ui.ids.pop_id();

        let size = self.size;
        let r = 0.375_f32;
        let base_angle = (ui.elapsed_time_s() * 5.2 * f64::from(self.speed)) as f32;
        let col = self.color.unwrap_or(ui.theme.primary);
        let segs = self.segments.clamp(4, 32);
        let seg_width = self
            .thickness
            .map_or(0.11_f32, |t| (t / size).clamp(0.02, 0.45));
        let span = core::f32::consts::TAU * 0.72;
        let mut segments = Vec::with_capacity(segs);
        for i in 0..segs {
            let t0 = base_angle + (i as f32 / segs as f32) * span;
            let t1 = base_angle + ((i + 1) as f32 / segs as f32) * span;
            let alpha = ((i + 1) as f32 / segs as f32 * f32::from(col.a)).round() as u8;
            let seg_col = Color::rgba(col.r, col.g, col.b, alpha.max(40));
            segments.push(StrokeSegment {
                p0: [0.5 + r * t0.cos(), 0.5 + r * t0.sin()],
                p1: [0.5 + r * t1.cos(), 0.5 + r * t1.sin()],
                width: seg_width,
                color: seg_col,
            });
        }

        let mut node = LayoutNode::new_leaf(id, Role::Container, String::from("Spinner"));
        node.style.width = Some(size);
        node.style.height = Some(size);
        node.payload = NodePayload::Segments {
            segments,
            normalized: true,
        };
        node.intrinsic_w = size;
        node.intrinsic_h = size;
        node.content_w = size;
        node.content_h = size;
        let idx = ui.alloc_node(node, true);

        StyleBuilder {
            ui,
            node_idx: idx,
            changed: false,
        }
    }
}

impl crate::ui::context::Widget for Spinner {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Spinner::show(self, ui)
    }
}

impl UiContext {
    /// Determinate (`0.0..=1.0`) or indeterminate (`< 0.0` or non-finite) progress bar.
    pub fn progress_bar(&mut self, progress: f32) -> StyleBuilder<'_> {
        ProgressBar::new(progress).show(self)
    }

    /// Indeterminate animated progress bar convenience helper.
    pub fn progress_bar_indeterminate(&mut self) -> StyleBuilder<'_> {
        ProgressBar::new(-1.0).indeterminate(true).show(self)
    }

    /// Animated vector loading spinner (`20x20` default, scales cleanly to custom `.w()`/`.h()`).
    pub fn spinner(&mut self) -> StyleBuilder<'_> {
        Spinner::new().show(self)
    }

    /// Compact pill badge (or `10x10` status dot when `text` is empty).
    pub fn badge(&mut self, text: &str) -> StyleBuilder<'_> {
        let primary = self.theme.primary;
        let on_primary = self.theme.on_primary;
        if text.is_empty() {
            self.txt("").w(10.0).h(10.0).bg(primary).circle()
        } else {
            self.txt(text)
                .sz(11.0)
                .semibold()
                .px(8.0)
                .py(2.0)
                .bg(primary)
                .fg(on_primary)
                .r(999.0)
        }
    }

    /// Renders and auto-expires an overlay stack of toast notifications using a custom item renderer.
    ///
    /// `render_item` receives `(ui, item, accent_color)` inside a scoped per-toast ID frame and
    /// returns `true` when the toast should be dismissed.
    pub fn toasts_with(
        &mut self,
        queue: &mut ToastQueue,
        mut render_item: impl FnMut(&mut UiContext, &ToastItem, Color) -> bool,
    ) {
        let now = self.elapsed_time_s();
        self.ids.push_id("__toast_stack__");
        let stack_id = self.ids.id("overlay");
        self.ids.pop_id();

        let stack_prev_rect = self.prev_rects.get(&stack_id).copied();
        let hovered_stack = stack_prev_rect
            .is_some_and(|r| self.pointer_pos.is_some_and(|[px, py]| r.contains(px, py)));
        let dt_s = f64::from(self.last_dt_s().max(0.0));

        for item in &mut queue.items {
            match item.created_at_s {
                None => item.created_at_s = Some(now),
                Some(ref mut t0) if hovered_stack && item.duration_s > 0.0 => {
                    // Pause auto-dismiss timer while the user hovers over the toast stack.
                    *t0 = (*t0 + dt_s).min(now);
                }
                _ => {}
            }
        }
        queue.items.retain(|item| {
            item.duration_s <= 0.0
                || item
                    .created_at_s
                    .is_none_or(|t0| now - t0 < item.duration_s)
        });
        if queue.items.is_empty() {
            return;
        }
        if !hovered_stack {
            let mut earliest_rem: Option<f64> = None;
            for item in &queue.items {
                if item.duration_s > 0.0 {
                    let elapsed = item.created_at_s.map_or(0.0, |t0| (now - t0).max(0.0));
                    let rem = (item.duration_s - elapsed).max(0.001);
                    earliest_rem = Some(earliest_rem.map_or(rem, |cur| cur.min(rem)));
                }
            }
            if let Some(rem) = earliest_rem {
                self.request_wake_in(rem);
            }
        }

        let theme = self.theme;
        let vw = self.viewport_w;
        let vh = self.viewport_h;
        let max_w = queue.max_width.unwrap_or(320.0).max(180.0);
        let toast_w = (vw - 32.0).clamp(180.0, max_w);
        let min_top_y = if self.has_csd_titlebar {
            self.csd_titlebar_height.max(12.0) + 8.0
        } else {
            16.0
        };
        let measured_h = stack_prev_rect
            .map(|r| r.h)
            .filter(|&h| h > 1.0)
            .unwrap_or((queue.items.len() as f32) * 52.0 + 16.0);
        let (pos_x, pos_y) = match queue.corner {
            ToastCorner::BottomRight => (
                (vw - toast_w - 16.0).max(8.0),
                (vh - measured_h - 12.0).max(min_top_y),
            ),
            ToastCorner::TopRight => ((vw - toast_w - 16.0).max(8.0), min_top_y),
            ToastCorner::BottomLeft => (16.0, (vh - measured_h - 12.0).max(min_top_y)),
            ToastCorner::TopLeft => (16.0, min_top_y),
        };

        let mut dismiss_ids: Vec<u64> = Vec::new();
        self.ids.push_id("__toast_stack__");
        self.overlay(|ui| {
            for item in &queue.items {
                ui.ids.push_u64(item.id);
                let enter_t = ui
                    .spring("__toast_enter__", 1.0, 320.0, 26.0)
                    .clamp(0.0, 1.0);
                let accent = queue.accent_color(item.level, &theme);
                let mut item_dismissed = false;
                ui.col(|ui| {
                    item_dismissed = render_item(ui, item, accent);
                })
                .opacity(enter_t.max(0.05))
                .translate(0.0, (1.0 - enter_t) * 12.0);
                if item_dismissed {
                    dismiss_ids.push(item.id);
                }
                ui.ids.pop_id();
            }
        })
        .pos(pos_x, pos_y)
        .clamp_viewport()
        .w(toast_w)
        .gap(8.0);
        self.ids.pop_id();

        if !dismiss_ids.is_empty() {
            queue.items.retain(|i| !dismiss_ids.contains(&i.id));
        }
    }

    /// Renders and auto-expires an overlay stack of toast notifications styled by `queue.style`.
    pub fn toasts(&mut self, queue: &mut ToastQueue) {
        const CLOSE_ICON_PATH: &str = "M6 6 L18 18 M18 6 L6 18";
        let style = queue.style.clone();
        let theme = self.theme;
        let card_bg = style.bg.unwrap_or(theme.surface);
        let card_bd_w = style.border_width.unwrap_or(1.0);
        let card_bd_col = style.border_color.unwrap_or(theme.border);
        let card_r = style.radius.unwrap_or(theme.radius);
        let card_p = style.padding.unwrap_or(10.0);
        let card_gap = style.gap.unwrap_or(8.0);
        let msg_fg = style.fg.unwrap_or(theme.text);
        let msg_sz = style.font_size.unwrap_or(13.0);
        let close_fg = style.close_fg.unwrap_or(theme.text_muted);
        let btn_sz = style.close_size.unwrap_or(24.0).max(16.0);
        let icon_sz = (btn_sz * (2.0 / 3.0)).round().clamp(10.0, btn_sz - 4.0);

        self.toasts_with(queue, |ui, item, accent| {
            let mut dismissed = false;
            let mut card = ui
                .row(|ui| {
                    if style.show_accent_bar {
                        ui.txt("").w(4.0).h(20.0).bg(accent).r(2.0);
                    }
                    ui.txt(&item.message).sz(msg_sz).fg(msg_fg).wrap().grow(1.0);
                    match &style.close_style {
                        ToastCloseStyle::Hidden => {}
                        ToastCloseStyle::Text(label) => {
                            let bg = style.close_bg.unwrap_or(Color::TRANSPARENT);
                            let hover_bg = style.close_hover_bg.unwrap_or(theme.surface_alt);
                            let mut btn = ui
                                .btn(label)
                                .sz(12.0)
                                .px(8.0)
                                .py(4.0)
                                .bg(bg)
                                .hover_bg(hover_bg)
                                .fg(close_fg)
                                .r(6.0);
                            if let Some(h) = style.close_size {
                                btn = btn.h(h.max(16.0));
                            }
                            if btn.clicked() {
                                dismissed = true;
                            }
                        }
                        ToastCloseStyle::Ghost
                        | ToastCloseStyle::Boxed
                        | ToastCloseStyle::Circle
                        | ToastCloseStyle::SvgPath(_) => {
                            let (default_bg, default_hover, btn_r, svg_path) = match &style
                                .close_style
                            {
                                ToastCloseStyle::Ghost => {
                                    (Color::TRANSPARENT, theme.surface_alt, 6.0, CLOSE_ICON_PATH)
                                }
                                ToastCloseStyle::Boxed => {
                                    (theme.surface_alt, theme.border, 6.0, CLOSE_ICON_PATH)
                                }
                                ToastCloseStyle::Circle => {
                                    (theme.surface_alt, theme.border, 999.0, CLOSE_ICON_PATH)
                                }
                                ToastCloseStyle::SvgPath(path) => {
                                    (Color::TRANSPARENT, theme.surface_alt, 6.0, path.as_str())
                                }
                                ToastCloseStyle::Hidden | ToastCloseStyle::Text(_) => {
                                    unreachable!()
                                }
                            };
                            let bg = style.close_bg.unwrap_or(default_bg);
                            let hover_bg = style.close_hover_bg.unwrap_or(default_hover);
                            if ui
                                .btn_with("Dismiss", |ui| {
                                    ui.svg_icon(svg_path, icon_sz).fg(close_fg);
                                })
                                .w(btn_sz)
                                .h(btn_sz)
                                .p(0.0)
                                .gap(0.0)
                                .center()
                                .bg(bg)
                                .hover_bg(hover_bg)
                                .r(btn_r)
                                .clicked()
                            {
                                dismissed = true;
                            }
                        }
                    }
                })
                .align_center()
                .p(card_p)
                .gap(card_gap)
                .bg(card_bg)
                .r(card_r);
            if card_bd_w > 0.0 {
                card = card.bd(card_bd_w, card_bd_col);
            }
            if let Some((blur, col)) = style.shadow {
                if blur > 0.0 && col.a > 0 {
                    card = card.shadow(blur, col);
                }
            }
            if style.glass {
                card = card.glass();
            }
            let _ = card;
            dismissed
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::draw::DrawCmd;

    #[test]
    fn progress_bar_custom_fill_track_and_style() {
        let mut ui = UiContext::new();
        let fill_col = Color::from_hex(0x10B981);
        let track_col = Color::from_hex(0x1F2937);
        let border_col = Color::from_hex(0x4B5563);
        let box_style = BoxStyle::new().w(260.0);

        ui.begin_frame(400.0, 200.0, 1.0);
        ui.add(
            ProgressBar::new(0.5)
                .fill(fill_col)
                .track_bg(track_col)
                .track_bd(2.0, border_col)
                .fill_h(14.0)
                .fill_radius(3.0)
                .style(&box_style),
        );
        ui.end_frame();

        let pb_sem = ui
            .semantics()
            .iter()
            .find(|n| n.role == Role::ProgressBar)
            .expect("progress bar semantic node");
        assert_eq!(pb_sem.value.as_deref(), Some("50%"));
        assert!((pb_sem.bounds.w - 260.0).abs() < 0.5);
        assert!((pb_sem.bounds.h - 16.0).abs() < 0.5);

        let has_track = ui.draw_list().base_cmds.iter().any(|cmd| {
            matches!(
                cmd,
                DrawCmd::Rect {
                    bg,
                    border_width,
                    border_color,
                    radius,
                    ..
                } if *bg == track_col
                    && (*border_width - 2.0).abs() < 1e-4
                    && *border_color == border_col
                    && (*radius - 4.0).abs() < 1e-4
            )
        });
        assert!(has_track, "expected custom track rect");

        let has_fill = ui.draw_list().base_cmds.iter().any(|cmd| {
            matches!(
                cmd,
                DrawCmd::Rect {
                    rect,
                    bg,
                    radius,
                    ..
                } if *bg == fill_col
                    && (*radius - 3.0).abs() < 1e-4
                    && (rect.h - 14.0).abs() < 0.5
            )
        });
        assert!(has_fill, "expected custom fill rect");
    }

    #[test]
    fn progress_bar_indeterminate_and_shorthand() {
        let mut ui = UiContext::new();
        let fill_col = Color::from_hex(0xF59E0B);

        ui.begin_frame(400.0, 200.0, 1.0);
        ProgressBar::new(0.4)
            .indeterminate(true)
            .fill(fill_col)
            .show(&mut ui);
        ui.progress_bar(0.25);
        ui.end_frame();

        assert!(ui.has_active_animations());
        let values: Vec<_> = ui
            .semantics()
            .iter()
            .filter(|n| n.role == Role::ProgressBar)
            .map(|n| n.value.clone())
            .collect();
        assert_eq!(
            values,
            vec![
                Some(String::from("indeterminate")),
                Some(String::from("25%")),
            ]
        );
        let has_indet_fill = ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|cmd| matches!(cmd, DrawCmd::Rect { bg, .. } if *bg == fill_col));
        assert!(has_indet_fill);
    }

    #[test]
    fn spinner_custom_color_size_thickness_segments_and_fg_tint() {
        let mut ui = UiContext::new();
        let col = Color::from_hex(0x38BDF8);
        let tint = Color::from_hex(0xEF4444);

        ui.begin_frame(400.0, 200.0, 1.0);
        ui.add(
            Spinner::new()
                .color(col)
                .size(32.0)
                .thickness(4.0)
                .speed(2.0)
                .segments(16),
        );
        Spinner::default().segments(1).show(&mut ui);
        Spinner::new().segments(100).show(&mut ui);
        ui.spinner().fg(tint);
        ui.end_frame();

        let seg_cmds: Vec<_> = ui
            .draw_list()
            .base_cmds
            .iter()
            .filter_map(|cmd| match cmd {
                DrawCmd::Segments { rect, segments, .. } => Some((*rect, segments)),
                _ => None,
            })
            .collect();
        assert_eq!(seg_cmds.len(), 4);

        // Custom spinner: 32x32, 16 segments, thickness 4/32 = 0.125, custom RGB.
        assert!((seg_cmds[0].0.w - 32.0).abs() < 0.5);
        assert!((seg_cmds[0].0.h - 32.0).abs() < 0.5);
        assert_eq!(seg_cmds[0].1.len(), 16);
        assert!((seg_cmds[0].1[0].width - 0.125).abs() < 1e-4);
        assert_eq!(
            (
                seg_cmds[0].1[0].color.r,
                seg_cmds[0].1[0].color.g,
                seg_cmds[0].1[0].color.b
            ),
            (col.r, col.g, col.b)
        );

        // Segment count clamped to 4..=32.
        assert_eq!(seg_cmds[1].1.len(), 4);
        assert_eq!(seg_cmds[2].1.len(), 32);

        // Shorthand ui.spinner().fg(tint) preserves 20x20, 12 segments, and applies fg tint.
        assert!((seg_cmds[3].0.w - 20.0).abs() < 0.5);
        assert_eq!(seg_cmds[3].1.len(), 12);
        assert_eq!(
            (
                seg_cmds[3].1[0].color.r,
                seg_cmds[3].1[0].color.g,
                seg_cmds[3].1[0].color.b
            ),
            (tint.r, tint.g, tint.b)
        );
    }
}
