//! Floating overlay widgets: [`Popover`], [`Drawer`], and [`CommandPalette`].

use super::*;
use crate::sys::id::WidgetId;
use crate::ui::context::{BoxStyle, Widget};
use crate::ui::draw::{OwnedSpan, SpanKind};

const DEFAULT_BACKDROP: Color = Color::rgba(0, 0, 0, 145);
const DEFAULT_SHADOW: (f32, Color) = (18.0, Color::rgba(0, 0, 0, 140));
const DRAWER_DEFAULT_SIZE: f32 = 320.0;
const DRAWER_STIFFNESS: f32 = 320.0;
const DRAWER_DAMPING: f32 = 30.0;
const FUZZY_MAX_CHARS: usize = 1024;

macro_rules! option_setters {
    ($($(#[$doc:meta])* $name:ident: $ty:ty;)*) => {
        $(
            $(#[$doc])*
            pub fn $name(mut self, value: $ty) -> Self {
                self.$name = Some(value);
                self
            }
        )*
    };
}

fn closed_overlay_placeholder<'u>(
    ui: &'u mut UiContext,
    id: WidgetId,
    label: &str,
    role: Role,
) -> StyleBuilder<'u> {
    let mut dummy = LayoutNode::new_leaf(id, role, String::from(label));
    dummy.kind = AxisKind::Col;
    dummy.enabled = false;
    dummy.is_overlay = true;
    let node_idx = ui.alloc_node(dummy, false);
    StyleBuilder {
        ui,
        node_idx,
        changed: false,
    }
}

fn csd_top_inset(ui: &UiContext) -> f32 {
    if ui.has_csd_titlebar {
        ui.csd_titlebar_height.max(40.0)
    } else {
        0.0
    }
}

fn apply_border_shadow<'u>(
    mut b: StyleBuilder<'u>,
    border: (f32, Color),
    shadow: (f32, Color),
) -> StyleBuilder<'u> {
    if border.0 > 0.0 {
        b = b.bd(border.0, border.1);
    }
    if shadow.0 > 0.0 {
        b = b.shadow(shadow.0, shadow.1);
    }
    b
}

/// Preferred side and alignment of a [`Popover`] panel relative to its anchor rect.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopoverPlacement {
    /// Below the anchor, left edges aligned.
    #[default]
    BottomStart,
    /// Below the anchor, right edges aligned.
    BottomEnd,
    /// Above the anchor, left edges aligned.
    TopStart,
    /// Above the anchor, right edges aligned.
    TopEnd,
    /// Right of the anchor, top edges aligned.
    RightStart,
    /// Left of the anchor, top edges aligned.
    LeftStart,
}

impl PopoverPlacement {
    /// Returns the mirrored placement on the opposite side of the anchor (alignment kept).
    pub fn flipped(self) -> Self {
        match self {
            Self::BottomStart => Self::TopStart,
            Self::BottomEnd => Self::TopEnd,
            Self::TopStart => Self::BottomStart,
            Self::TopEnd => Self::BottomEnd,
            Self::RightStart => Self::LeftStart,
            Self::LeftStart => Self::RightStart,
        }
    }

    fn origin(self, anchor: Rect, size: [f32; 2], offset: f32) -> [f32; 2] {
        match self {
            Self::BottomStart => [anchor.x, anchor.y + anchor.h + offset],
            Self::BottomEnd => [anchor.x + anchor.w - size[0], anchor.y + anchor.h + offset],
            Self::TopStart => [anchor.x, anchor.y - offset - size[1]],
            Self::TopEnd => [anchor.x + anchor.w - size[0], anchor.y - offset - size[1]],
            Self::RightStart => [anchor.x + anchor.w + offset, anchor.y],
            Self::LeftStart => [anchor.x - offset - size[0], anchor.y],
        }
    }

    fn main_axis_overflow(
        self,
        origin: [f32; 2],
        size: [f32; 2],
        viewport: [f32; 2],
        margin: f32,
    ) -> f32 {
        let v = match self {
            Self::BottomStart | Self::BottomEnd => origin[1] + size[1] - (viewport[1] - margin),
            Self::TopStart | Self::TopEnd => margin - origin[1],
            Self::RightStart => origin[0] + size[0] - (viewport[0] - margin),
            Self::LeftStart => margin - origin[0],
        };
        v.max(0.0)
    }

    /// Resolves the top-left origin of a `size` panel around `anchor` inside `viewport`.
    ///
    /// Flips to [`Self::flipped`] when the preferred side overflows its main axis and the opposite
    /// side overflows less, then clamps both axes inside `margin`. Returns the placement actually
    /// used and the panel origin in logical points.
    pub fn resolve(
        self,
        anchor: Rect,
        size: [f32; 2],
        viewport: [f32; 2],
        offset: f32,
        margin: f32,
    ) -> (Self, [f32; 2]) {
        let mut placement = self;
        let mut origin = self.origin(anchor, size, offset);
        let overflow = self.main_axis_overflow(origin, size, viewport, margin);
        if overflow > 0.0 {
            let alt = self.flipped();
            let alt_origin = alt.origin(anchor, size, offset);
            if alt.main_axis_overflow(alt_origin, size, viewport, margin) < overflow {
                placement = alt;
                origin = alt_origin;
            }
        }
        let max_x = (viewport[0] - margin - size[0]).max(margin);
        let max_y = (viewport[1] - margin - size[1]).max(margin);
        origin[0] = origin[0].min(max_x).max(margin);
        origin[1] = origin[1].min(max_y).max(margin);
        (placement, origin)
    }
}

/// Visual styling overrides for [`Popover`] panels.
///
/// Any field left as `None` inherits from the active [`Theme`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PopoverStyle {
    /// Panel background color (defaults to `theme.surface`).
    pub bg: Option<Color>,
    /// Panel border `(width, color)` (defaults to `(1.0, theme.border)`).
    pub border: Option<(f32, Color)>,
    /// Panel corner radius (defaults to `theme.radius`).
    pub radius: Option<f32>,
    /// Inner padding in logical points (defaults to `10.0`).
    pub padding: Option<f32>,
    /// Gap between child widgets (defaults to `6.0`).
    pub gap: Option<f32>,
    /// Fixed panel width (defaults to content width).
    pub width: Option<f32>,
    /// Minimum panel width.
    pub min_width: Option<f32>,
    /// Drop shadow `(blur, color)` (defaults to `(14.0, rgba(0, 0, 0, 125))`).
    pub shadow: Option<(f32, Color)>,
    /// Distance between anchor and panel in logical points (defaults to `4.0`).
    pub offset: Option<f32>,
    /// Minimum distance kept from viewport edges when clamping (defaults to `8.0`).
    pub margin: Option<f32>,
    /// Final [`BoxStyle`] overrides applied to the panel container.
    pub panel: Option<BoxStyle>,
}

impl PopoverStyle {
    /// Creates an empty [`PopoverStyle`] inheriting all values from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    option_setters! {
        /// Overrides the panel background color.
        bg: Color;
        /// Overrides the panel corner radius.
        radius: f32;
        /// Overrides the panel inner padding.
        padding: f32;
        /// Overrides the gap between child widgets.
        gap: f32;
        /// Sets a fixed panel width.
        width: f32;
        /// Sets a minimum panel width.
        min_width: f32;
        /// Overrides the anchor-to-panel distance.
        offset: f32;
        /// Overrides the viewport edge margin used for clamping.
        margin: f32;
        /// Applies final [`BoxStyle`] overrides to the panel container.
        panel: BoxStyle;
    }

    /// Overrides the panel border width and color (`0.0` width disables the border).
    pub fn bd(mut self, width: f32, color: Color) -> Self {
        self.border = Some((width, color));
        self
    }

    /// Overrides the panel drop shadow (`0.0` blur disables the shadow).
    pub fn shadow(mut self, blur: f32, color: Color) -> Self {
        self.shadow = Some((blur, color));
        self
    }
}

/// Configure-before-build floating panel anchored to a trigger [`Rect`].
///
/// Flips to the opposite side when the preferred [`PopoverPlacement`] would overflow the viewport,
/// clamps inside the viewport, and dismisses on `Escape` or on presses outside both the panel and
/// the anchor (so a trigger button can toggle `open` itself).
pub struct Popover<'a> {
    id_label: &'a str,
    open: &'a mut bool,
    anchor: Rect,
    placement: PopoverPlacement,
    style: PopoverStyle,
    dismiss_on_outside_click: bool,
    dismiss_on_escape: bool,
}

impl<'a> Popover<'a> {
    /// Creates a popover identified by `id_label`, bound to `open`, anchored to `anchor`
    /// (typically `resp.prev_rect()` of the trigger widget).
    pub fn new(id_label: &'a str, open: &'a mut bool, anchor: Rect) -> Self {
        Self {
            id_label,
            open,
            anchor,
            placement: PopoverPlacement::default(),
            style: PopoverStyle::default(),
            dismiss_on_outside_click: true,
            dismiss_on_escape: true,
        }
    }

    /// Sets the preferred placement (defaults to [`PopoverPlacement::BottomStart`]).
    pub fn placement(mut self, placement: PopoverPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Applies [`PopoverStyle`] overrides.
    pub fn style(mut self, style: PopoverStyle) -> Self {
        self.style = style;
        self
    }

    /// Controls whether presses outside the panel and anchor close it (defaults to `true`).
    pub fn dismiss_on_outside_click(mut self, dismiss: bool) -> Self {
        self.dismiss_on_outside_click = dismiss;
        self
    }

    /// Controls whether `Escape` closes the popover (defaults to `true`).
    pub fn dismiss_on_escape(mut self, dismiss: bool) -> Self {
        self.dismiss_on_escape = dismiss;
        self
    }

    /// Emits the popover when open and returns a [`StyleBuilder`] targeting the panel.
    pub fn show<'u, F: FnOnce(&mut UiContext)>(
        self,
        ui: &'u mut UiContext,
        content: F,
    ) -> StyleBuilder<'u> {
        let pop_id = ui.ids.id(self.id_label);
        let dismissed = (self.dismiss_on_escape && ui.dismiss_overlay_id == Some(pop_id))
            || (self.dismiss_on_outside_click && ui.outside_click_dismiss_id == Some(pop_id));
        if dismissed {
            *self.open = false;
        }
        if !*self.open {
            return closed_overlay_placeholder(ui, pop_id, self.id_label, Role::Container);
        }

        let theme = ui.theme;
        let st = self.style;
        let offset = st.offset.unwrap_or(4.0);
        let margin = st.margin.unwrap_or(8.0);
        let prev = ui.prev_rects.get(&pop_id).copied();
        if prev.is_none() {
            // First frame has no measured size: lay out again once the panel height is known.
            ui.mark_dirty();
        }
        let est_w = st.width.unwrap_or_else(|| {
            prev.map_or(self.anchor.w, |r| r.w)
                .max(st.min_width.unwrap_or(0.0))
        });
        let size = [est_w, prev.map_or(0.0, |r| r.h)];
        let (_, [x, y]) = self.placement.resolve(
            self.anchor,
            size,
            [ui.viewport_w, ui.viewport_h],
            offset,
            margin,
        );

        ui.register_overlay(OverlayEntry {
            id: pop_id,
            kind: OverlayKind::Popup,
            bounds: prev.unwrap_or(Rect::ZERO),
            trigger_rect: self.anchor,
            trap_focus: false,
            dismiss_on_outside_click: self.dismiss_on_outside_click,
            dismiss_on_escape: self.dismiss_on_escape,
        });
        let b = ui.build_container_overlay_with_id(self.id_label, pop_id, content);
        b.ui.nodes[b.node_idx].hit_testable = true;
        let mut b = b
            .pos(x, y)
            .clamp_viewport()
            .p(st.padding.unwrap_or(10.0))
            .gap(st.gap.unwrap_or(6.0))
            .bg(st.bg.unwrap_or(theme.surface))
            .r(st.radius.unwrap_or(theme.radius));
        if let Some(w) = st.width {
            b = b.w(w);
        }
        if let Some(mw) = st.min_width {
            b = b.min_w(mw);
        }
        b = apply_border_shadow(
            b,
            st.border.unwrap_or((1.0, theme.border)),
            st.shadow.unwrap_or((14.0, Color::rgba(0, 0, 0, 125))),
        );
        if let Some(ref panel) = st.panel {
            b = b.apply(panel);
        }
        b
    }
}

/// Viewport edge a [`Drawer`] is docked to and slides in from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerSide {
    /// Full-height sheet docked to the left edge.
    #[default]
    Left,
    /// Full-height sheet docked to the right edge.
    Right,
    /// Full-width sheet docked to the top edge (below a CSD titlebar).
    Top,
    /// Full-width sheet docked to the bottom edge.
    Bottom,
}

/// Visual and motion styling overrides for [`Drawer`].
///
/// Any field left as `None` inherits from the active [`Theme`] or the documented default.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawerStyle {
    /// Sheet width (`Left`/`Right`) or height (`Top`/`Bottom`) in logical points (defaults to `320.0`).
    pub size: Option<f32>,
    /// Sheet background color (defaults to `theme.surface`).
    pub bg: Option<Color>,
    /// Inner-edge border `(width, color)` (defaults to `(1.0, theme.border)`).
    pub border: Option<(f32, Color)>,
    /// Radius applied to the two inner (non-docked) corners (defaults to `0.0`).
    pub radius: Option<f32>,
    /// Inner padding in logical points (defaults to `16.0`).
    pub padding: Option<f32>,
    /// Gap between child widgets (defaults to `12.0`).
    pub gap: Option<f32>,
    /// Drop shadow `(blur, color)` (defaults to `(18.0, rgba(0, 0, 0, 140))`).
    pub shadow: Option<(f32, Color)>,
    /// Full-viewport backdrop scrim color (defaults to `rgba(0, 0, 0, 145)`).
    pub backdrop: Option<Color>,
    /// Slide spring stiffness (defaults to `320.0`).
    pub stiffness: Option<f32>,
    /// Slide spring damping (defaults to `30.0`).
    pub damping: Option<f32>,
    /// Final [`BoxStyle`] overrides applied to the sheet container.
    pub panel: Option<BoxStyle>,
}

impl DrawerStyle {
    /// Creates an empty [`DrawerStyle`] inheriting all values from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    option_setters! {
        /// Overrides the sheet width or height along its slide axis.
        size: f32;
        /// Overrides the sheet background color.
        bg: Color;
        /// Overrides the radius of the two inner corners.
        radius: f32;
        /// Overrides the sheet inner padding.
        padding: f32;
        /// Overrides the gap between child widgets.
        gap: f32;
        /// Overrides the backdrop scrim color.
        backdrop: Color;
        /// Overrides the slide spring stiffness.
        stiffness: f32;
        /// Overrides the slide spring damping.
        damping: f32;
        /// Applies final [`BoxStyle`] overrides to the sheet container.
        panel: BoxStyle;
    }

    /// Overrides the inner-edge border width and color (`0.0` width disables the border).
    pub fn bd(mut self, width: f32, color: Color) -> Self {
        self.border = Some((width, color));
        self
    }

    /// Overrides the sheet drop shadow (`0.0` blur disables the shadow).
    pub fn shadow(mut self, blur: f32, color: Color) -> Self {
        self.shadow = Some((blur, color));
        self
    }
}

/// Configure-before-build edge-docked slide-over sheet with a dismissable backdrop.
///
/// Slides in and out on a spring, traps `Tab` focus inside the sheet by default, and closes on
/// `Escape` or backdrop click unless disabled. Content keeps rendering during the slide-out.
pub struct Drawer<'a> {
    id_label: &'a str,
    open: &'a mut bool,
    side: DrawerSide,
    style: DrawerStyle,
    dismiss_on_backdrop: bool,
    dismiss_on_escape: bool,
    trap_focus: bool,
}

impl<'a> Drawer<'a> {
    /// Creates a drawer identified by `id_label` and bound to `open`.
    pub fn new(id_label: &'a str, open: &'a mut bool) -> Self {
        Self {
            id_label,
            open,
            side: DrawerSide::default(),
            style: DrawerStyle::default(),
            dismiss_on_backdrop: true,
            dismiss_on_escape: true,
            trap_focus: true,
        }
    }

    /// Sets the docked viewport edge (defaults to [`DrawerSide::Left`]).
    pub fn side(mut self, side: DrawerSide) -> Self {
        self.side = side;
        self
    }

    /// Applies [`DrawerStyle`] overrides.
    pub fn style(mut self, style: DrawerStyle) -> Self {
        self.style = style;
        self
    }

    /// Controls whether clicking the backdrop closes the drawer (defaults to `true`).
    pub fn dismiss_on_backdrop(mut self, dismiss: bool) -> Self {
        self.dismiss_on_backdrop = dismiss;
        self
    }

    /// Controls whether `Escape` closes the drawer (defaults to `true`).
    pub fn dismiss_on_escape(mut self, dismiss: bool) -> Self {
        self.dismiss_on_escape = dismiss;
        self
    }

    /// Controls whether `Tab` focus stays trapped inside the open drawer (defaults to `true`).
    pub fn trap_focus(mut self, trap: bool) -> Self {
        self.trap_focus = trap;
        self
    }

    /// Emits the drawer while open or sliding out and returns a [`StyleBuilder`] targeting the sheet.
    pub fn show<'u, F: FnOnce(&mut UiContext)>(
        self,
        ui: &'u mut UiContext,
        content: F,
    ) -> StyleBuilder<'u> {
        let drawer_id = ui.ids.id(self.id_label);
        ui.ids.push_u64(drawer_id.0);
        let backdrop_id = ui.ids.id("__drawer_backdrop__");
        ui.ids.pop_id();
        if *self.open {
            let escaped = self.dismiss_on_escape && ui.dismiss_overlay_id == Some(drawer_id);
            let backdrop_clicked = self.dismiss_on_backdrop && ui.clicked_id == Some(backdrop_id);
            if escaped || backdrop_clicked {
                *self.open = false;
            }
        }
        let open = *self.open;
        let st = self.style;
        let stiffness = st.stiffness.unwrap_or(DRAWER_STIFFNESS).max(1.0);
        let damping = st.damping.unwrap_or(DRAWER_DAMPING).max(0.0);

        ui.ids.push_u64(drawer_id.0);
        // Seed the spring closed on first use so a drawer created already open still slides in.
        let _ = ui.spring("__drawer_t__", 0.0, stiffness, damping);
        let t = ui
            .spring(
                "__drawer_t__",
                if open { 1.0 } else { 0.0 },
                stiffness,
                damping,
            )
            .clamp(0.0, 1.0);
        ui.ids.pop_id();
        if !open && t <= 0.001 {
            return closed_overlay_placeholder(ui, drawer_id, self.id_label, Role::Modal);
        }

        let theme = ui.theme;
        let top_y = csd_top_inset(ui);
        let vw = ui.viewport_w;
        let vh = ui.viewport_h;
        let avail_h = (vh - top_y).max(0.0);
        let horizontal = matches!(self.side, DrawerSide::Left | DrawerSide::Right);
        let extent = if horizontal { vw } else { avail_h };
        let raw_size = st.size.unwrap_or(DRAWER_DEFAULT_SIZE);
        let size = if raw_size.is_finite() {
            raw_size.clamp(0.0, extent.max(0.0))
        } else {
            DRAWER_DEFAULT_SIZE.min(extent.max(0.0))
        };
        let hidden = size * (1.0 - t);
        let (x, y, w, h) = match self.side {
            DrawerSide::Left => (-hidden, top_y, size, avail_h),
            DrawerSide::Right => (vw - size + hidden, top_y, size, avail_h),
            DrawerSide::Top => (0.0, top_y - hidden, vw, size),
            DrawerSide::Bottom => (0.0, vh - size + hidden, vw, size),
        };

        if open {
            ui.register_overlay(OverlayEntry {
                id: drawer_id,
                kind: OverlayKind::Modal,
                bounds: ui.prev_rects.get(&drawer_id).copied().unwrap_or(Rect::ZERO),
                trigger_rect: Rect::ZERO,
                trap_focus: self.trap_focus,
                dismiss_on_outside_click: false,
                dismiss_on_escape: self.dismiss_on_escape,
            });
        }

        ui.ids.push_u64(drawer_id.0);
        let _ = ui.ids.register_interactive(backdrop_id);
        let scrim = ui.build_container_overlay_with_id("DrawerBackdrop", backdrop_id, |_| {});
        scrim.ui.nodes[scrim.node_idx].hit_testable = open;
        let _ = scrim
            .pos(0.0, top_y)
            .w(vw)
            .h(avail_h)
            .bg(st.backdrop.unwrap_or(DEFAULT_BACKDROP))
            .opacity(t);
        ui.ids.pop_id();

        let first_node = ui.nodes.len();
        let sheet = ui.build_container_overlay_with_id(self.id_label, drawer_id, content);
        let idx = sheet.node_idx;
        if !open {
            // Sliding out: still drawn, but clicks and focus must not reach the closing content.
            sheet.ui.make_inert_from(first_node);
        }
        sheet.ui.nodes[idx].role = Role::Modal;
        sheet.ui.nodes[idx].hit_testable = open;
        let mut b = sheet
            .pos(x, y)
            .w(w)
            .h(h)
            .p(st.padding.unwrap_or(16.0))
            .gap(st.gap.unwrap_or(12.0))
            .bg(st.bg.unwrap_or(theme.surface))
            .clip();
        let (bw, bc) = st.border.unwrap_or((1.0, theme.border));
        if bw > 0.0 {
            b = match self.side {
                DrawerSide::Left => b.bd_right(bw, bc),
                DrawerSide::Right => b.bd_left(bw, bc),
                DrawerSide::Top => b.bd_bottom(bw, bc),
                DrawerSide::Bottom => b.bd_top(bw, bc),
            };
        }
        let r = st.radius.unwrap_or(0.0);
        if r > 0.0 {
            b = match self.side {
                DrawerSide::Left => b.r_corners(0.0, r, r, 0.0),
                DrawerSide::Right => b.r_corners(r, 0.0, 0.0, r),
                DrawerSide::Top => b.r_corners(0.0, 0.0, r, r),
                DrawerSide::Bottom => b.r_corners(r, r, 0.0, 0.0),
            };
        }
        b = apply_border_shadow(
            b,
            (0.0, Color::TRANSPARENT),
            st.shadow.unwrap_or(DEFAULT_SHADOW),
        );
        if let Some(ref panel) = st.panel {
            b = b.apply(panel);
        }
        b
    }
}

/// Result of [`fuzzy_match`]: a relevance score and the matched character positions.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FuzzyMatch {
    /// Relevance score; higher is better. Empty queries score `0`.
    pub score: i32,
    /// Ascending byte offsets into the candidate of each matched character.
    pub indices: Vec<usize>,
}

const FUZZY_MATCH: i32 = 16;
const FUZZY_BOUNDARY: i32 = 20;
const FUZZY_FIRST_CHAR: i32 = 16;
const FUZZY_CONSECUTIVE: i32 = 24;
const FUZZY_GAP: i32 = 1;
const FUZZY_LEADING_CAP: i32 = 12;
const FUZZY_NONE: i32 = i32::MIN / 4;

fn fold_char(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn boundary_bonus(prev: Option<char>, cur: char) -> i32 {
    match prev {
        None => FUZZY_BOUNDARY + FUZZY_FIRST_CHAR,
        Some(p) if !p.is_alphanumeric() && cur.is_alphanumeric() => FUZZY_BOUNDARY,
        Some(p) if p.is_lowercase() && cur.is_uppercase() => FUZZY_BOUNDARY,
        _ => 0,
    }
}

/// Case-insensitive subsequence fuzzy match of `query` against `candidate`.
///
/// Whitespace in `query` is ignored. Returns `None` when `query` is not a subsequence. The score
/// rewards matches at word starts (after separators or camelCase humps, with an extra bonus at the
/// first character) and runs of consecutive matches, and subtracts a small penalty per skipped
/// character. Only the first 1024 candidate characters are considered.
pub fn fuzzy_match(query: &str, candidate: &str) -> Option<FuzzyMatch> {
    let q: Vec<char> = query
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(fold_char)
        .collect();
    if q.is_empty() {
        return Some(FuzzyMatch::default());
    }
    let cand: Vec<(usize, char)> = candidate.char_indices().take(FUZZY_MAX_CHARS).collect();
    let n = q.len();
    let m = cand.len();
    if n > m {
        return None;
    }
    let folded: Vec<char> = cand.iter().map(|&(_, c)| fold_char(c)).collect();
    let bonus: Vec<i32> = (0..m)
        .map(|j| boundary_bonus(j.checked_sub(1).map(|p| cand[p].1), cand[j].1))
        .collect();

    let cells = n.checked_mul(m)?;
    let mut score = vec![FUZZY_NONE; cells];
    let mut parent = vec![usize::MAX; cells];
    for (i, &qc) in q.iter().enumerate() {
        let row = i * m;
        // Running max of `score[i - 1][k] + k` over `k <= j - 2` turns the linear gap penalty
        // `score[i - 1][k] - (j - k - 1)` into an O(1) lookup per cell.
        let mut gap_best = FUZZY_NONE;
        let mut gap_k = usize::MAX;
        for j in 0..m {
            if i > 0 && j >= 2 {
                let k = j - 2;
                let v = score[row - m + k];
                if v > FUZZY_NONE {
                    let lifted = v + k as i32 * FUZZY_GAP;
                    if lifted > gap_best {
                        gap_best = lifted;
                        gap_k = k;
                    }
                }
            }
            if folded[j] != qc {
                continue;
            }
            let base = FUZZY_MATCH + bonus[j];
            if i == 0 {
                score[j] = base - (j as i32).min(FUZZY_LEADING_CAP) * FUZZY_GAP;
                continue;
            }
            let mut best = FUZZY_NONE;
            let mut par = usize::MAX;
            if j >= 1 {
                let v = score[row - m + j - 1];
                if v > FUZZY_NONE {
                    best = v + FUZZY_CONSECUTIVE;
                    par = j - 1;
                }
            }
            if gap_k != usize::MAX {
                let v = gap_best - (j as i32 - 1) * FUZZY_GAP;
                if v > best {
                    best = v;
                    par = gap_k;
                }
            }
            if par != usize::MAX {
                score[row + j] = best + base;
                parent[row + j] = par;
            }
        }
    }

    let last = (n - 1) * m;
    let (end_j, best) = (0..m)
        .map(|j| (j, score[last + j]))
        .filter(|&(_, s)| s > FUZZY_NONE)
        .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))?;
    let mut indices = vec![0usize; n];
    let mut j = end_j;
    for i in (0..n).rev() {
        indices[i] = cand[j].0;
        if i > 0 {
            j = parent[i * m + j];
        }
    }
    Some(FuzzyMatch {
        score: best,
        indices,
    })
}

/// One selectable entry in a [`CommandPalette`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandItem<'a> {
    /// Display label matched against the search query.
    pub label: &'a str,
    /// Optional category badge shown after the label.
    pub category: Option<&'a str>,
    /// Optional right-aligned shortcut hint (display only).
    pub shortcut: Option<&'a str>,
}

impl<'a> CommandItem<'a> {
    /// Creates a command entry with `label` and no category or shortcut.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            category: None,
            shortcut: None,
        }
    }

    /// Sets the category badge text.
    pub fn category(mut self, category: &'a str) -> Self {
        self.category = Some(category);
        self
    }

    /// Sets the right-aligned shortcut hint text (for example `"Ctrl+O"`).
    pub fn shortcut(mut self, shortcut: &'a str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }
}

/// Visual styling overrides for [`CommandPalette`].
///
/// Any field left as `None` inherits from the active [`Theme`] or the documented default.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandPaletteStyle {
    /// Card width (defaults to `viewport_w - 32` clamped to `240.0..=560.0`).
    pub width: Option<f32>,
    /// Distance from the top of the viewport (below a CSD titlebar) to the card (defaults to `80.0`).
    pub top: Option<f32>,
    /// Maximum height of the scrollable results list (defaults to `320.0`).
    pub max_height: Option<f32>,
    /// Card background color (defaults to `theme.surface`).
    pub bg: Option<Color>,
    /// Card border `(width, color)` (defaults to `(1.0, theme.border)`).
    pub border: Option<(f32, Color)>,
    /// Card corner radius (defaults to `theme.radius`).
    pub radius: Option<f32>,
    /// Card inner padding (defaults to `8.0`).
    pub padding: Option<f32>,
    /// Gap between the search input and results list (defaults to `8.0`).
    pub gap: Option<f32>,
    /// Card drop shadow `(blur, color)` (defaults to `(18.0, rgba(0, 0, 0, 140))`).
    pub shadow: Option<(f32, Color)>,
    /// Full-viewport backdrop scrim color (defaults to `rgba(0, 0, 0, 145)`).
    pub backdrop: Option<Color>,
    /// Result row background (defaults to `theme.surface`).
    pub item_bg: Option<Color>,
    /// Result row text color (defaults to `theme.text`).
    pub item_fg: Option<Color>,
    /// Result row hover background (defaults to `theme.surface_alt`).
    pub item_hover_bg: Option<Color>,
    /// Keyboard-highlighted row background (defaults to `theme.border`).
    pub highlight_bg: Option<Color>,
    /// Matched character color (defaults to `theme.primary`).
    pub match_fg: Option<Color>,
    /// Renders matched characters in bold (defaults to `true`).
    pub match_bold: Option<bool>,
    /// Result row corner radius (defaults to `6.0`).
    pub item_radius: Option<f32>,
    /// Result row `[horizontal, vertical]` padding (defaults to `[10.0, 6.0]`).
    pub item_padding: Option<[f32; 2]>,
    /// Category badge background (defaults to `theme.surface_alt`).
    pub category_bg: Option<Color>,
    /// Category badge text color (defaults to `theme.text_muted`).
    pub category_fg: Option<Color>,
    /// Shortcut hint text color (defaults to `theme.text_muted`).
    pub shortcut_fg: Option<Color>,
    /// Empty-results message color (defaults to `theme.text_muted`).
    pub empty_fg: Option<Color>,
    /// [`BoxStyle`] overrides applied to the search input.
    pub input: Option<BoxStyle>,
    /// Final [`BoxStyle`] overrides applied to the card container.
    pub card: Option<BoxStyle>,
}

impl CommandPaletteStyle {
    /// Creates an empty [`CommandPaletteStyle`] inheriting all values from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    option_setters! {
        /// Overrides the card width.
        width: f32;
        /// Overrides the card distance from the top of the viewport.
        top: f32;
        /// Overrides the maximum results list height.
        max_height: f32;
        /// Overrides the card background color.
        bg: Color;
        /// Overrides the card corner radius.
        radius: f32;
        /// Overrides the card inner padding.
        padding: f32;
        /// Overrides the gap between search input and results.
        gap: f32;
        /// Overrides the backdrop scrim color.
        backdrop: Color;
        /// Overrides the result row background.
        item_bg: Color;
        /// Overrides the result row text color.
        item_fg: Color;
        /// Overrides the result row hover background.
        item_hover_bg: Color;
        /// Overrides the keyboard-highlighted row background.
        highlight_bg: Color;
        /// Overrides the matched character color.
        match_fg: Color;
        /// Controls whether matched characters render bold.
        match_bold: bool;
        /// Overrides the result row corner radius.
        item_radius: f32;
        /// Overrides the result row `[horizontal, vertical]` padding.
        item_padding: [f32; 2];
        /// Overrides the category badge background.
        category_bg: Color;
        /// Overrides the category badge text color.
        category_fg: Color;
        /// Overrides the shortcut hint text color.
        shortcut_fg: Color;
        /// Overrides the empty-results message color.
        empty_fg: Color;
        /// Applies [`BoxStyle`] overrides to the search input.
        input: BoxStyle;
        /// Applies final [`BoxStyle`] overrides to the card container.
        card: BoxStyle;
    }

    /// Overrides the card border width and color (`0.0` width disables the border).
    pub fn bd(mut self, width: f32, color: Color) -> Self {
        self.border = Some((width, color));
        self
    }

    /// Overrides the card drop shadow (`0.0` blur disables the shadow).
    pub fn shadow(mut self, blur: f32, color: Color) -> Self {
        self.shadow = Some((blur, color));
        self
    }
}

/// FNV-1a fingerprint of everything that affects ranking, so unchanged frames skip re-matching.
fn rank_key(query: &str, items: &[CommandItem<'_>], limit: usize) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |bytes: &[u8]| {
        for &b in bytes {
            h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
        }
        h = (h ^ 0xff).wrapping_mul(0x0000_0100_0000_01b3);
    };
    eat(query.as_bytes());
    eat(&(limit as u64).to_le_bytes());
    for it in items {
        eat(it.label.as_bytes());
    }
    h
}

fn rank_commands(query: &str, items: &[CommandItem<'_>], limit: usize) -> Vec<(usize, FuzzyMatch)> {
    let mut ranked: Vec<(usize, FuzzyMatch)> = items
        .iter()
        .enumerate()
        .filter_map(|(i, it)| fuzzy_match(query, it.label).map(|m| (i, m)))
        .collect();
    if query.chars().any(|c| !c.is_whitespace()) {
        ranked.sort_by(|a, b| {
            b.1.score
                .cmp(&a.1.score)
                .then_with(|| items[a.0].label.len().cmp(&items[b.0].label.len()))
                .then(a.0.cmp(&b.0))
        });
    }
    ranked.truncate(limit);
    ranked
}

fn highlight_spans(label: &str, indices: &[usize], match_fg: Color, bold: bool) -> Vec<OwnedSpan> {
    let mut spans: Vec<OwnedSpan> = Vec::new();
    let mut next = indices.iter().copied().peekable();
    for (off, ch) in label.char_indices() {
        let matched = next.peek() == Some(&off);
        if matched {
            let _ = next.next();
        }
        let kind = if matched && bold {
            SpanKind::Bold
        } else {
            SpanKind::Text
        };
        let color = matched.then_some(match_fg);
        match spans.last_mut() {
            Some(last) if last.kind == kind && last.color == color => last.text.push(ch),
            _ => spans.push(OwnedSpan {
                kind,
                text: String::from(ch),
                link_id: None,
                color,
            }),
        }
    }
    spans
}

/// Configure-before-build modal command launcher with fuzzy search.
///
/// Opening auto-focuses the search input and resets the query. Results are ranked by
/// [`fuzzy_match`] with matched characters highlighted; `Up`/`Down` move the highlight, `Enter`
/// or a click commits, and `Escape` or a backdrop click closes. [`CommandPalette::show`] returns
/// the original index into `items` of the committed command and sets `open` to `false`.
pub struct CommandPalette<'a> {
    id_label: &'a str,
    open: &'a mut bool,
    items: &'a [CommandItem<'a>],
    placeholder: &'a str,
    empty_text: &'a str,
    max_results: usize,
    style: CommandPaletteStyle,
}

impl<'a> CommandPalette<'a> {
    /// Creates a command palette identified by `id_label`, bound to `open`, listing `items`.
    pub fn new(id_label: &'a str, open: &'a mut bool, items: &'a [CommandItem<'a>]) -> Self {
        Self {
            id_label,
            open,
            items,
            placeholder: "Type a command",
            empty_text: "No matching commands",
            max_results: 50,
            style: CommandPaletteStyle::default(),
        }
    }

    /// Sets the search input placeholder text (defaults to `"Type a command"`).
    pub fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = text;
        self
    }

    /// Sets the message shown when no command matches (defaults to `"No matching commands"`).
    pub fn empty_text(mut self, text: &'a str) -> Self {
        self.empty_text = text;
        self
    }

    /// Caps the number of rendered results (defaults to `50`, minimum `1`).
    pub fn max_results(mut self, max: usize) -> Self {
        self.max_results = max.max(1);
        self
    }

    /// Applies [`CommandPaletteStyle`] overrides.
    pub fn style(mut self, style: CommandPaletteStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the palette when open and returns the committed original item index, if any.
    pub fn show(self, ui: &mut UiContext) -> Option<usize> {
        let pal_id = ui.ids.id(self.id_label);
        ui.ids.push_u64(pal_id.0);
        let card_id = ui.ids.id("__palette_card__");
        let backdrop_id = ui.ids.id("__palette_backdrop__");
        ui.ids.push_u64(card_id.0);
        let input_id = ui.ids.id("__palette_query__");
        ui.ids.pop_id();
        ui.ids.pop_id();

        if *self.open
            && (ui.dismiss_overlay_id == Some(card_id) || ui.clicked_id == Some(backdrop_id))
        {
            *self.open = false;
            if ui.focused_id == Some(input_id) {
                ui.clear_focus();
            }
        }
        if !*self.open {
            return None;
        }

        let just_opened = !ui.prev_overlays.iter().any(|e| e.id == card_id);
        let mut query = ui.widget_text_states.remove(&pal_id).unwrap_or_default();
        ui.touch_state(pal_id);
        let mut hl = ui.combobox_highlight.get(&pal_id).copied().unwrap_or(0);
        let prev_query = if just_opened {
            query.set_text("");
            hl = 0;
            String::new()
        } else {
            query.text()
        };
        let mut nav: i64 = 0;
        let mut enter = false;
        if !just_opened && ui.focused_id == Some(input_id) {
            for &(key, mods) in &ui.pending_key_events {
                if mods.ctrl || mods.alt || mods.super_key {
                    continue;
                }
                match key {
                    Key::Down => nav += 1,
                    Key::Up => nav -= 1,
                    Key::Enter => enter = true,
                    _ => {}
                }
            }
        }

        let theme = ui.theme;
        let st = self.style;
        let top_y = csd_top_inset(ui);
        let vw = ui.viewport_w;
        let card_w = st
            .width
            .unwrap_or_else(|| (vw - 32.0).clamp(240.0, 560.0))
            .min((vw - 16.0).max(0.0));
        let card_x = ((vw - card_w) * 0.5).max(0.0);
        let card_y = top_y + st.top.unwrap_or(80.0);
        let max_h = st.max_height.unwrap_or(320.0);
        let item_bg = st.item_bg.unwrap_or(theme.surface);
        let item_fg = st.item_fg.unwrap_or(theme.text);
        let hover_bg = st.item_hover_bg.unwrap_or(theme.surface_alt);
        let highlight_bg = st.highlight_bg.unwrap_or(theme.border);
        let match_fg = st.match_fg.unwrap_or(theme.primary);
        let match_bold = st.match_bold.unwrap_or(true);
        let item_r = st.item_radius.unwrap_or(6.0);
        let item_pad = st.item_padding.unwrap_or([10.0, 6.0]);
        let cat_bg = st.category_bg.unwrap_or(theme.surface_alt);
        let cat_fg = st.category_fg.unwrap_or(theme.text_muted);
        let sc_fg = st.shortcut_fg.unwrap_or(theme.text_muted);
        let empty_fg = st.empty_fg.unwrap_or(theme.text_muted);
        let small_sz = theme.font_size * 0.8;
        let items = self.items;
        let placeholder = self.placeholder;
        let empty_text = self.empty_text;
        let max_results = self.max_results;
        let input_style = st.input.clone();

        ui.ids.push_u64(pal_id.0);
        ui.register_overlay(OverlayEntry {
            id: card_id,
            kind: OverlayKind::Modal,
            bounds: ui.prev_rects.get(&card_id).copied().unwrap_or(Rect::ZERO),
            trigger_rect: Rect::ZERO,
            trap_focus: true,
            dismiss_on_outside_click: false,
            dismiss_on_escape: true,
        });

        let avail_h = (ui.viewport_h - top_y).max(0.0);
        let _ = ui.ids.register_interactive(backdrop_id);
        let scrim = ui.build_container_overlay_with_id("PaletteBackdrop", backdrop_id, |_| {});
        scrim.ui.nodes[scrim.node_idx].hit_testable = true;
        let _ = scrim
            .pos(0.0, top_y)
            .w(vw)
            .h(avail_h)
            .bg(st.backdrop.unwrap_or(DEFAULT_BACKDROP));

        let mut committed: Option<usize> = None;
        let card = ui.build_container_overlay_with_id(self.id_label, card_id, |ui| {
            let mut input =
                TextInput::new("__palette_query__", &mut query).placeholder(placeholder);
            if let Some(ref bs) = input_style {
                input = input.style(bs);
            }
            let resp = input.show(ui);
            let real_input_id = resp.id();
            if ui.focused_id != Some(real_input_id) {
                ui.set_focus(Some(real_input_id));
            }

            let q = query.text();
            if q != prev_query {
                hl = 0;
            }
            let key = rank_key(&q, items, max_results);
            ui.touch_state(pal_id);
            // Cloning at most `max_results` entries is cheap; re-matching every item is not.
            let ranked = match ui.palette_rank_cache.get(&pal_id) {
                Some((k, r)) if *k == key => r.clone(),
                _ => {
                    let r = rank_commands(&q, items, max_results);
                    ui.palette_rank_cache.insert(pal_id, (key, r.clone()));
                    r
                }
            };
            if ranked.is_empty() {
                hl = 0;
                let _ = ui
                    .txt(empty_text)
                    .fg(empty_fg)
                    .px(item_pad[0])
                    .py(item_pad[1]);
                return;
            }
            let count = ranked.len();
            hl = hl.min(count - 1);
            if nav != 0 {
                hl = (hl as i64 + nav).rem_euclid(count as i64) as usize;
            }
            if enter {
                committed = Some(ranked[hl].0);
            }
            ui.scroll("__palette_list__", |ui| {
                for (row, (orig, m)) in ranked.iter().enumerate() {
                    let item = &items[*orig];
                    ui.ids.push_u64(*orig as u64);
                    let is_hl = row == hl;
                    let spans = highlight_spans(item.label, &m.indices, match_fg, match_bold);
                    let resp = ui
                        .btn_with(item.label, |ui| {
                            let _ = ui.rich_owned(spans).fg(item_fg).grow(1.0);
                            if let Some(cat) = item.category {
                                let _ = ui
                                    .txt(cat)
                                    .sz(small_sz)
                                    .fg(cat_fg)
                                    .bg(cat_bg)
                                    .px(6.0)
                                    .py(2.0)
                                    .r(4.0);
                            }
                            if let Some(sc) = item.shortcut {
                                let _ = ui.txt(sc).mono().sz(small_sz).fg(sc_fg);
                            }
                        })
                        .bg(if is_hl { highlight_bg } else { item_bg })
                        .hover_bg(if is_hl { highlight_bg } else { hover_bg })
                        .fg(item_fg)
                        .r(item_r)
                        .px(item_pad[0])
                        .py(item_pad[1]);
                    let row_id = resp.id();
                    if resp.clicked() {
                        committed = Some(*orig);
                    }
                    // Rows stay out of the Tab order so focus remains on the search input.
                    if let Some(idx) = ui.nodes.iter().rposition(|n| n.id == row_id) {
                        ui.nodes[idx].focusable = false;
                    }
                    if is_hl && nav != 0 {
                        ui.scroll_into_view_target = Some(row_id);
                    }
                    ui.ids.pop_id();
                }
            })
            .max_h(max_h)
            .gap(2.0);
        });
        card.ui.nodes[card.node_idx].role = Role::Modal;
        card.ui.nodes[card.node_idx].hit_testable = true;
        let mut b = card
            .pos(card_x, card_y)
            .w(card_w)
            .p(st.padding.unwrap_or(8.0))
            .gap(st.gap.unwrap_or(8.0))
            .bg(st.bg.unwrap_or(theme.surface))
            .r(st.radius.unwrap_or(theme.radius));
        b = apply_border_shadow(
            b,
            st.border.unwrap_or((1.0, theme.border)),
            st.shadow.unwrap_or(DEFAULT_SHADOW),
        );
        if let Some(ref c) = st.card {
            b = b.apply(c);
        }
        let _ = b;
        ui.ids.pop_id();

        if committed.is_some() {
            *self.open = false;
            ui.pending_overlays.retain(|e| e.id != card_id);
            ui.combobox_highlight.remove(&pal_id);
            if ui.focused_id == Some(input_id) {
                ui.clear_focus();
            }
            ui.mark_dirty();
        } else {
            ui.widget_text_states.insert(pal_id, query);
            ui.combobox_highlight.insert(pal_id, hl);
        }
        committed
    }
}

impl Widget for CommandPalette<'_> {
    type Response<'u> = Option<usize>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        CommandPalette::show(self, ui)
    }
}

impl UiContext {
    /// Shorthand for [`Popover::new`] with default placement and style.
    pub fn popover<F: FnOnce(&mut UiContext)>(
        &mut self,
        id_label: &str,
        open: &mut bool,
        anchor: Rect,
        content: F,
    ) -> StyleBuilder<'_> {
        Popover::new(id_label, open, anchor).show(self, content)
    }

    /// Shorthand for [`Drawer::new`] docked on `side` with default style.
    pub fn drawer<F: FnOnce(&mut UiContext)>(
        &mut self,
        id_label: &str,
        open: &mut bool,
        side: DrawerSide,
        content: F,
    ) -> StyleBuilder<'_> {
        Drawer::new(id_label, open).side(side).show(self, content)
    }

    /// Shorthand for [`CommandPalette::new`]; returns the committed item index.
    pub fn command_palette(
        &mut self,
        id_label: &str,
        open: &mut bool,
        items: &[CommandItem<'_>],
    ) -> Option<usize> {
        CommandPalette::new(id_label, open, items).show(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::types::PointerButton;

    fn bounds_of(ui: &UiContext, label: &str) -> Option<Rect> {
        ui.semantics()
            .iter()
            .find(|n| n.label == label)
            .map(|n| n.bounds)
    }

    fn click(ui: &mut UiContext, x: f32, y: f32) {
        ui.on_pointer_move(x, y);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
    }

    #[test]
    fn popover_placement_resolve_flips_and_clamps() {
        let vp = [400.0, 300.0];
        let anchor = Rect::new(20.0, 250.0, 80.0, 30.0);
        let (p, o) = PopoverPlacement::BottomStart.resolve(anchor, [160.0, 100.0], vp, 4.0, 8.0);
        assert_eq!(p, PopoverPlacement::TopStart);
        assert!((o[1] - (250.0 - 4.0 - 100.0)).abs() < 0.01, "{o:?}");

        let right_edge = Rect::new(360.0, 40.0, 30.0, 20.0);
        let (p, o) = PopoverPlacement::RightStart.resolve(right_edge, [120.0, 60.0], vp, 4.0, 8.0);
        assert_eq!(p, PopoverPlacement::LeftStart);
        assert!((o[0] - (360.0 - 4.0 - 120.0)).abs() < 0.01, "{o:?}");

        // No room on either side: keeps the preferred side and clamps inside the margin.
        let (p, o) = PopoverPlacement::BottomEnd.resolve(
            Rect::new(0.0, 140.0, 20.0, 20.0),
            [200.0, 280.0],
            vp,
            4.0,
            8.0,
        );
        assert_eq!(p, PopoverPlacement::BottomEnd);
        assert!(o[0] >= 8.0 && o[1] >= 8.0, "{o:?}");
    }

    #[test]
    fn popover_flips_above_anchor_near_viewport_bottom() {
        let mut ui = UiContext::new();
        let mut open = true;
        let anchor = Rect::new(20.0, 250.0, 80.0, 30.0);
        for _ in 0..2 {
            ui.begin_frame(400.0, 300.0, 1.0);
            let _ = Popover::new("flip_pop", &mut open, anchor)
                .style(PopoverStyle::new().width(160.0))
                .show(&mut ui, |ui| {
                    let _ = ui.btn("Pop Item").h(100.0);
                });
            ui.end_frame();
        }
        let b = bounds_of(&ui, "flip_pop").expect("popover panel");
        assert!(b.h > 100.0, "{b:?}");
        assert!(
            b.y + b.h <= anchor.y + 0.5,
            "popover did not flip above: {b:?}"
        );
        assert!((b.w - 160.0).abs() < 0.5, "{b:?}");
    }

    #[test]
    fn popover_outside_click_dismisses_but_trigger_and_panel_do_not() {
        let mut ui = UiContext::new();
        let mut open = false;
        let run = |ui: &mut UiContext, open: &mut bool| {
            ui.begin_frame(500.0, 400.0, 1.0);
            let resp = ui.btn("Toggle");
            let anchor = resp.prev_rect().unwrap_or(Rect::ZERO);
            if resp.clicked() {
                *open = !*open;
            }
            let _ = Popover::new("click_pop", open, anchor).show(ui, |ui| {
                ui.txt("Popover body");
            });
            ui.end_frame();
        };
        run(&mut ui, &mut open);
        let trig = bounds_of(&ui, "Toggle").expect("trigger");
        click(&mut ui, trig.x + 5.0, trig.y + 5.0);
        run(&mut ui, &mut open);
        assert!(open);
        run(&mut ui, &mut open);

        let panel = bounds_of(&ui, "click_pop").expect("panel");
        assert!(panel.y >= trig.y + trig.h, "{panel:?} {trig:?}");
        click(&mut ui, panel.x + 3.0, panel.y + 3.0);
        run(&mut ui, &mut open);
        assert!(open, "press inside panel dismissed popover");

        // Trigger toggles closed instead of dismiss-then-reopen.
        click(&mut ui, trig.x + 5.0, trig.y + 5.0);
        run(&mut ui, &mut open);
        assert!(!open, "trigger click did not close popover");

        click(&mut ui, trig.x + 5.0, trig.y + 5.0);
        run(&mut ui, &mut open);
        assert!(open);
        run(&mut ui, &mut open);
        click(&mut ui, 480.0, 380.0);
        run(&mut ui, &mut open);
        assert!(!open, "outside click did not dismiss popover");
    }

    #[test]
    fn drawer_traps_focus_and_dismisses_on_escape_and_backdrop() {
        let mut ui = UiContext::new();
        let mut open = true;
        let run = |ui: &mut UiContext, open: &mut bool| {
            ui.begin_frame(800.0, 600.0, 1.0);
            let _ = ui.btn("Outside");
            let _ = Drawer::new("side_drawer", open)
                .side(DrawerSide::Right)
                .style(DrawerStyle::new().size(300.0))
                .show(ui, |ui| {
                    let _ = ui.btn("Inside A");
                    let _ = ui.btn("Inside B");
                });
            ui.end_frame();
        };
        for _ in 0..60 {
            run(&mut ui, &mut open);
            ui.step_physics(0.05);
        }
        run(&mut ui, &mut open);
        let sheet = bounds_of(&ui, "side_drawer").expect("drawer sheet");
        assert!(
            (sheet.x - 500.0).abs() < 1.0 && (sheet.w - 300.0).abs() < 0.5,
            "{sheet:?}"
        );

        let id_of = |ui: &UiContext, label: &str| {
            ui.semantics()
                .iter()
                .find(|n| n.label == label)
                .map(|n| n.id)
        };
        let inside = [id_of(&ui, "Inside A"), id_of(&ui, "Inside B")];
        let outside = id_of(&ui, "Outside");
        assert!(inside.iter().all(Option::is_some) && outside.is_some());
        for _ in 0..4 {
            ui.on_key_down(Key::Tab, Modifiers::default());
            run(&mut ui, &mut open);
            let f = ui.focused_id();
            assert!(
                f.is_some() && inside.contains(&f),
                "focus escaped drawer: {f:?}"
            );
        }

        ui.on_key_down(Key::Escape, Modifiers::default());
        run(&mut ui, &mut open);
        assert!(!open, "Escape did not close drawer");
        for _ in 0..60 {
            ui.step_physics(0.05);
            run(&mut ui, &mut open);
        }
        assert!(
            bounds_of(&ui, "Inside A").is_none(),
            "drawer content lingered after close"
        );

        open = true;
        for _ in 0..60 {
            run(&mut ui, &mut open);
            ui.step_physics(0.05);
        }
        run(&mut ui, &mut open);
        click(&mut ui, 100.0, 300.0);
        run(&mut ui, &mut open);
        assert!(!open, "backdrop click did not close drawer");
    }

    #[test]
    fn fuzzy_match_ranks_word_boundaries_and_consecutive_runs() {
        assert!(fuzzy_match("xyz", "Open File").is_none());
        assert_eq!(fuzzy_match("", "Anything").map(|m| m.score), Some(0));
        let m = fuzzy_match("of", "Open File").expect("match");
        assert_eq!(m.indices, vec![0, 5]);

        let items = [
            CommandItem::new("Toggle Overflow"),
            CommandItem::new("Close Folder"),
            CommandItem::new("Open File"),
            CommandItem::new("Go Forward"),
            CommandItem::new("Reload"),
        ];
        let ranked: Vec<usize> = rank_commands("of", &items, 50)
            .iter()
            .map(|r| r.0)
            .collect();
        assert_eq!(ranked.first(), Some(&2), "{ranked:?}");
        assert_eq!(ranked.last(), Some(&0), "{ranked:?}");
        assert!(!ranked.contains(&4));

        let items = [
            CommandItem::new("Select Theme"),
            CommandItem::new("Settings"),
        ];
        let ranked: Vec<usize> = rank_commands("set", &items, 50)
            .iter()
            .map(|r| r.0)
            .collect();
        assert_eq!(ranked, vec![1, 0]);

        let cam = fuzzy_match("gd", "goToDefinition").expect("camel");
        let flat = fuzzy_match("gd", "gold").expect("flat");
        assert!(cam.score > flat.score, "{cam:?} {flat:?}");

        let empty: Vec<usize> = rank_commands("", &items, 50).iter().map(|r| r.0).collect();
        assert_eq!(empty, vec![0, 1]);
    }

    #[test]
    fn command_palette_down_enter_commits_original_index() {
        let mut ui = UiContext::new();
        let mut open = true;
        let items = [
            CommandItem::new("Open File")
                .category("File")
                .shortcut("Ctrl+O"),
            CommandItem::new("Save File").shortcut("Ctrl+S"),
            CommandItem::new("Close Window"),
        ];
        let run = |ui: &mut UiContext, open: &mut bool| -> Option<usize> {
            ui.begin_frame(800.0, 600.0, 1.0);
            let r = ui.add(CommandPalette::new("cmds", open, &items));
            ui.end_frame();
            r
        };
        assert_eq!(run(&mut ui, &mut open), None);
        assert!(ui.is_text_input_focused() || ui.focused_id().is_some());

        ui.on_key_down(Key::Char('f'), Modifiers::default());
        assert_eq!(run(&mut ui, &mut open), None);
        assert!(bounds_of(&ui, "Open File").is_some());
        assert!(bounds_of(&ui, "Save File").is_some());
        assert!(
            bounds_of(&ui, "Close Window").is_none(),
            "non-match rendered"
        );

        ui.on_key_down(Key::Down, Modifiers::default());
        assert_eq!(run(&mut ui, &mut open), None);
        ui.on_key_down(Key::Enter, Modifiers::default());
        assert_eq!(run(&mut ui, &mut open), Some(1));
        assert!(!open);
        assert_eq!(run(&mut ui, &mut open), None);
        assert!(bounds_of(&ui, "Open File").is_none());

        // Reopening resets the query; Escape closes without committing.
        open = true;
        assert_eq!(run(&mut ui, &mut open), None);
        assert!(
            bounds_of(&ui, "Close Window").is_some(),
            "query not reset on reopen"
        );
        ui.on_key_down(Key::Escape, Modifiers::default());
        assert_eq!(run(&mut ui, &mut open), None);
        assert!(!open);
    }

    #[test]
    fn closing_drawer_content_is_inert_while_sliding_out() {
        let mut ui = UiContext::new();
        let mut open = true;
        let mut clicks = 0;
        let mut run = |ui: &mut UiContext, open: &mut bool| {
            ui.begin_frame(800.0, 600.0, 1.0);
            let _ = Drawer::new("inert_drawer", open)
                .side(DrawerSide::Right)
                .show(ui, |ui| {
                    if ui.btn("Inside").clicked() {
                        clicks += 1;
                    }
                });
            ui.end_frame();
        };
        for _ in 0..60 {
            run(&mut ui, &mut open);
            ui.step_physics(0.05);
        }
        let inside = bounds_of(&ui, "Inside").expect("button");
        open = false;
        run(&mut ui, &mut open);
        let node = ui
            .semantics()
            .iter()
            .find(|n| n.label == "Inside")
            .expect("still drawn while sliding out")
            .clone();
        assert!(!node.focusable);
        click(&mut ui, inside.x + 4.0, inside.y + 4.0);
        run(&mut ui, &mut open);
        drop(run);
        assert_eq!(clicks, 0, "closing drawer content must not receive clicks");
    }

    #[test]
    fn command_palette_reuses_ranking_until_query_changes() {
        let items = [CommandItem::new("Open File"), CommandItem::new("Save File")];
        let mut ui = UiContext::new();
        let mut open = true;
        let mut run = |ui: &mut UiContext| {
            ui.begin_frame(800.0, 600.0, 1.0);
            let _ = CommandPalette::new("pal_cache", &mut open, &items).show(ui);
            ui.end_frame();
        };
        run(&mut ui);
        run(&mut ui);
        let key = |ui: &UiContext| {
            ui.palette_rank_cache
                .values()
                .next()
                .map(|(k, r)| (*k, r.len()))
        };
        let first = key(&ui).expect("cached ranking");
        assert_eq!(first.1, 2);
        run(&mut ui);
        assert_eq!(key(&ui), Some(first));
        ui.on_key_down(Key::Char('s'), Modifiers::default());
        run(&mut ui);
        run(&mut ui);
        let after = key(&ui).expect("cached ranking");
        assert_ne!(after.0, first.0);
        assert_eq!(after.1, 1);
    }
}
