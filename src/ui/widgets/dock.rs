//! Dockable tabbed panes: a pure-data split/tab tree plus its interactive renderer.

use core::cell::RefCell;

use super::*;
use crate::ui::context::Widget;

/// Application-defined identifier of a dockable tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TabId(pub u64);

/// Split direction of a [`DockNode::Split`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockAxis {
    /// `first` on the left, `second` on the right.
    Horizontal,
    /// `first` on top, `second` below.
    Vertical,
}

/// Drop location relative to a tab leaf.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockZone {
    /// Merge into the leaf as another tab.
    Center,
    /// Split the leaf and place the tab on the left.
    Left,
    /// Split the leaf and place the tab on the right.
    Right,
    /// Split the leaf and place the tab on top.
    Top,
    /// Split the leaf and place the tab at the bottom.
    Bottom,
}

/// Node of a [`DockTree`]: a binary split or a leaf holding tabs.
#[derive(Clone, Debug, PartialEq)]
pub enum DockNode {
    /// Two panes separated by a draggable divider.
    Split {
        /// Split direction.
        axis: DockAxis,
        /// Fraction of space given to `first` (`0.05..=0.95`).
        ratio: f32,
        /// Left or top child.
        first: Box<DockNode>,
        /// Right or bottom child.
        second: Box<DockNode>,
    },
    /// Leaf tab container.
    Tabs {
        /// Tabs in strip order.
        tabs: Vec<TabId>,
        /// Index of the visible tab.
        active: usize,
    },
}

impl DockNode {
    /// Creates a leaf holding `tabs` with the first tab active.
    pub fn leaf(tabs: Vec<TabId>) -> Self {
        Self::Tabs { tabs, active: 0 }
    }

    /// Creates a split node (`ratio` is clamped to `0.05..=0.95`; non-finite becomes `0.5`).
    pub fn split(axis: DockAxis, ratio: f32, first: DockNode, second: DockNode) -> Self {
        Self::Split {
            axis,
            ratio: clamp_ratio(ratio),
            first: Box::new(first),
            second: Box::new(second),
        }
    }

    fn is_empty_leaf(&self) -> bool {
        matches!(self, Self::Tabs { tabs, .. } if tabs.is_empty())
    }

    /// Pre-order path (`0` first, `1` second) of the leaf numbered `index`.
    fn leaf_path(&self, index: usize) -> Option<Vec<u8>> {
        fn walk(n: &DockNode, target: usize, count: &mut usize, path: &mut Vec<u8>) -> bool {
            match n {
                DockNode::Tabs { .. } => {
                    let hit = *count == target;
                    *count = count.saturating_add(1);
                    hit
                }
                DockNode::Split { first, second, .. } => {
                    path.push(0);
                    if walk(first, target, count, path) {
                        return true;
                    }
                    path.pop();
                    path.push(1);
                    if walk(second, target, count, path) {
                        return true;
                    }
                    path.pop();
                    false
                }
            }
        }
        let mut path = Vec::new();
        let mut count = 0usize;
        walk(self, index, &mut count, &mut path).then_some(path)
    }

    /// Path of the leaf containing `tab`.
    fn tab_path(&self, tab: TabId) -> Option<Vec<u8>> {
        fn walk(n: &DockNode, tab: TabId, path: &mut Vec<u8>) -> bool {
            match n {
                DockNode::Tabs { tabs, .. } => tabs.contains(&tab),
                DockNode::Split { first, second, .. } => {
                    for (i, child) in [first, second].into_iter().enumerate() {
                        path.push(i as u8);
                        if walk(child, tab, path) {
                            return true;
                        }
                        path.pop();
                    }
                    false
                }
            }
        }
        let mut path = Vec::new();
        walk(self, tab, &mut path).then_some(path)
    }

    fn at_mut(&mut self, path: &[u8]) -> Option<&mut DockNode> {
        let mut n = self;
        for &step in path {
            n = match n {
                DockNode::Split { first, second, .. } => {
                    if step == 0 {
                        first
                    } else {
                        second
                    }
                }
                DockNode::Tabs { .. } => return None,
            };
        }
        Some(n)
    }

    /// Removes empty leaves and collapses splits left with a single child.
    fn prune(&mut self) {
        if let DockNode::Split { first, second, .. } = self {
            first.prune();
            second.prune();
            let replacement = if first.is_empty_leaf() {
                Some(core::mem::replace(
                    &mut **second,
                    DockNode::leaf(Vec::new()),
                ))
            } else if second.is_empty_leaf() {
                Some(core::mem::replace(&mut **first, DockNode::leaf(Vec::new())))
            } else {
                None
            };
            if let Some(r) = replacement {
                *self = r;
            }
        }
    }
}

fn clamp_ratio(r: f32) -> f32 {
    if r.is_finite() {
        r.clamp(0.05, 0.95)
    } else {
        0.5
    }
}

fn leaf_remove(node: &mut DockNode, tab: TabId) -> bool {
    let DockNode::Tabs { tabs, active } = node else {
        return false;
    };
    let Some(pos) = tabs.iter().position(|&t| t == tab) else {
        return false;
    };
    tabs.remove(pos);
    if pos < *active {
        *active -= 1;
    }
    if *active >= tabs.len() {
        *active = tabs.len().saturating_sub(1);
    }
    true
}

fn leaf_push(node: &mut DockNode, new_tabs: Vec<TabId>) -> bool {
    let DockNode::Tabs { tabs, active } = node else {
        return false;
    };
    if new_tabs.is_empty() {
        return false;
    }
    tabs.extend(new_tabs);
    *active = tabs.len() - 1;
    true
}

/// Replaces the leaf `node` with a split that places a new leaf of `tabs` on the `zone` side.
fn split_node(node: &mut DockNode, zone: DockZone, tabs: Vec<TabId>) -> bool {
    let (axis, new_first) = match zone {
        DockZone::Center => return leaf_push(node, tabs),
        DockZone::Left => (DockAxis::Horizontal, true),
        DockZone::Right => (DockAxis::Horizontal, false),
        DockZone::Top => (DockAxis::Vertical, true),
        DockZone::Bottom => (DockAxis::Vertical, false),
    };
    if tabs.is_empty() || !matches!(node, DockNode::Tabs { .. }) {
        return false;
    }
    let old = core::mem::replace(node, DockNode::leaf(Vec::new()));
    let fresh = DockNode::leaf(tabs);
    *node = if new_first {
        DockNode::split(axis, 0.5, fresh, old)
    } else {
        DockNode::split(axis, 0.5, old, fresh)
    };
    true
}

/// Pure-data docking layout: a binary split tree whose leaves hold tab lists.
///
/// Leaves are addressed by pre-order index (`0..leaf_count()`), which changes after structural
/// edits. An empty tree is a single leaf with no tabs.
#[derive(Clone, Debug, PartialEq)]
pub struct DockTree {
    /// Root node.
    pub root: DockNode,
}

impl Default for DockTree {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

impl DockTree {
    /// Creates a tree with a single leaf holding `tabs`.
    pub fn new(tabs: Vec<TabId>) -> Self {
        Self {
            root: DockNode::leaf(tabs),
        }
    }

    /// Creates a tree from an explicit root node (empty leaves are pruned).
    pub fn from_root(root: DockNode) -> Self {
        let mut t = Self { root };
        t.root.prune();
        t
    }

    /// Returns the number of tab leaves.
    pub fn leaf_count(&self) -> usize {
        fn count(n: &DockNode) -> usize {
            match n {
                DockNode::Tabs { .. } => 1,
                DockNode::Split { first, second, .. } => count(first).saturating_add(count(second)),
            }
        }
        count(&self.root)
    }

    /// Returns `(tabs, active)` of the leaf numbered `leaf`.
    pub fn leaf(&self, leaf: usize) -> Option<(&[TabId], usize)> {
        let path = self.root.leaf_path(leaf)?;
        let mut n = &self.root;
        for step in path {
            n = match n {
                DockNode::Split { first, second, .. } => {
                    if step == 0 {
                        first
                    } else {
                        second
                    }
                }
                DockNode::Tabs { .. } => return None,
            };
        }
        match n {
            DockNode::Tabs { tabs, active } => Some((tabs.as_slice(), *active)),
            DockNode::Split { .. } => None,
        }
    }

    /// Returns the leaf index containing `tab`.
    pub fn leaf_of(&self, tab: TabId) -> Option<usize> {
        (0..self.leaf_count()).find(|&i| self.leaf(i).is_some_and(|(t, _)| t.contains(&tab)))
    }

    /// Returns whether any leaf holds `tab`.
    pub fn contains(&self, tab: TabId) -> bool {
        self.root.tab_path(tab).is_some()
    }

    /// Returns every tab in pre-order leaf order.
    pub fn tabs(&self) -> Vec<TabId> {
        fn walk(n: &DockNode, out: &mut Vec<TabId>) {
            match n {
                DockNode::Tabs { tabs, .. } => out.extend_from_slice(tabs),
                DockNode::Split { first, second, .. } => {
                    walk(first, out);
                    walk(second, out);
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.root, &mut out);
        out
    }

    /// Makes `tab` the visible tab of its leaf. Returns `false` if absent or already active.
    pub fn activate(&mut self, tab: TabId) -> bool {
        let Some(path) = self.root.tab_path(tab) else {
            return false;
        };
        match self.root.at_mut(&path) {
            Some(DockNode::Tabs { tabs, active }) => {
                let Some(pos) = tabs.iter().position(|&t| t == tab) else {
                    return false;
                };
                let changed = *active != pos;
                *active = pos;
                changed
            }
            _ => false,
        }
    }

    /// Appends a new `tab` to leaf `leaf` and activates it. Returns `false` if the tab already
    /// exists or the leaf is missing.
    pub fn add_tab(&mut self, leaf: usize, tab: TabId) -> bool {
        self.split_leaf(leaf, DockZone::Center, vec![tab])
    }

    /// Inserts new `tabs` at `zone` of leaf `leaf`: [`DockZone::Center`] appends them, an edge
    /// zone splits the leaf. Returns `false` if any tab already exists or the leaf is missing.
    pub fn split_leaf(&mut self, leaf: usize, zone: DockZone, tabs: Vec<TabId>) -> bool {
        if tabs.is_empty() || tabs.iter().any(|&t| self.contains(t)) {
            return false;
        }
        let Some(path) = self.root.leaf_path(leaf) else {
            return false;
        };
        self.root
            .at_mut(&path)
            .is_some_and(|n| split_node(n, zone, tabs))
    }

    /// Moves `tab` to `zone` of leaf `leaf` (merge on [`DockZone::Center`], split on an edge),
    /// pruning the source leaf if it becomes empty. Returns `false` when nothing changed.
    pub fn move_tab(&mut self, tab: TabId, leaf: usize, zone: DockZone) -> bool {
        let (Some(src), Some(dst)) = (self.root.tab_path(tab), self.root.leaf_path(leaf)) else {
            return false;
        };
        if src == dst {
            if zone == DockZone::Center {
                return self.activate(tab);
            }
            let Some(node) = self.root.at_mut(&dst) else {
                return false;
            };
            if !matches!(node, DockNode::Tabs { tabs, .. } if tabs.len() > 1) {
                return false;
            }
            leaf_remove(node, tab);
            return split_node(node, zone, vec![tab]);
        }
        // `dst` is a leaf outside `src`, so editing it never shifts the `src` path.
        let inserted = self
            .root
            .at_mut(&dst)
            .is_some_and(|n| split_node(n, zone, vec![tab]));
        if !inserted {
            return false;
        }
        if let Some(n) = self.root.at_mut(&src) {
            leaf_remove(n, tab);
        }
        self.root.prune();
        true
    }

    /// Removes `tab`, pruning empty leaves and collapsing single-child splits.
    pub fn close_tab(&mut self, tab: TabId) -> bool {
        let Some(path) = self.root.tab_path(tab) else {
            return false;
        };
        let removed = self.root.at_mut(&path).is_some_and(|n| leaf_remove(n, tab));
        if removed {
            self.root.prune();
        }
        removed
    }
}

/// Classifies a point inside a leaf `rect` into a drop zone (outer `edge` fraction per side).
fn zone_at(rect: Rect, x: f32, y: f32, edge: f32) -> DockZone {
    if rect.w <= 0.0 || rect.h <= 0.0 {
        return DockZone::Center;
    }
    let fx = ((x - rect.x) / rect.w).clamp(0.0, 1.0);
    let fy = ((y - rect.y) / rect.h).clamp(0.0, 1.0);
    let edge = edge.clamp(0.0, 0.5);
    let candidates = [
        (fx, DockZone::Left),
        (1.0 - fx, DockZone::Right),
        (fy, DockZone::Top),
        (1.0 - fy, DockZone::Bottom),
    ];
    let mut best = (f32::INFINITY, DockZone::Center);
    for (d, z) in candidates {
        if d < edge && d < best.0 {
            best = (d, z);
        }
    }
    best.1
}

/// Sub-rectangle of a leaf highlighted while hovering `zone`.
fn zone_rect(rect: Rect, zone: DockZone) -> Rect {
    let (hw, hh) = (rect.w * 0.5, rect.h * 0.5);
    match zone {
        DockZone::Center => rect,
        DockZone::Left => Rect::new(rect.x, rect.y, hw, rect.h),
        DockZone::Right => Rect::new(rect.x + hw, rect.y, hw, rect.h),
        DockZone::Top => Rect::new(rect.x, rect.y, rect.w, hh),
        DockZone::Bottom => Rect::new(rect.x, rect.y + hh, rect.w, hh),
    }
}

/// Visual overrides for [`DockArea`]. `None` fields inherit from the active [`Theme`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DockStyle {
    /// Tab strip styling (active/inactive colors, padding, radius, close button, bar).
    pub tabs: TabsStyle,
    /// Pane content background (defaults to `theme.surface`).
    pub content_bg: Option<Color>,
    /// Pane content padding in logical points (defaults to `8.0`).
    pub content_padding: Option<f32>,
    /// Pane border `(width, color)` (defaults to `(1.0, theme.border)`).
    pub pane_border: Option<(f32, Color)>,
    /// Pane corner radius in logical points (defaults to `theme.radius`).
    pub pane_radius: Option<f32>,
    /// Split divider thickness in logical points (defaults to `6.0`).
    pub divider_size: Option<f32>,
    /// Idle split divider color (defaults to `theme.border`).
    pub divider_color: Option<Color>,
    /// Hovered split divider color (defaults to `theme.primary`).
    pub divider_hover_color: Option<Color>,
    /// Drop-zone preview fill while dragging a tab (defaults to translucent `theme.primary`).
    pub drop_highlight: Option<Color>,
    /// Fraction of each pane side treated as an edge split zone (defaults to `0.25`).
    pub edge_fraction: Option<f32>,
}

impl DockStyle {
    /// Creates an empty [`DockStyle`] inheriting all values from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the tab strip styling.
    pub fn tabs(mut self, style: TabsStyle) -> Self {
        self.tabs = style;
        self
    }

    /// Overrides the pane content background color.
    pub fn content_bg(mut self, color: Color) -> Self {
        self.content_bg = Some(color);
        self
    }

    /// Overrides the pane content padding in logical points.
    pub fn content_padding(mut self, px: f32) -> Self {
        self.content_padding = Some(px.max(0.0));
        self
    }

    /// Overrides the pane border `(width, color)`.
    pub fn pane_border(mut self, width: f32, color: Color) -> Self {
        self.pane_border = Some((width.max(0.0), color));
        self
    }

    /// Overrides the pane corner radius in logical points.
    pub fn pane_radius(mut self, radius: f32) -> Self {
        self.pane_radius = Some(radius.max(0.0));
        self
    }

    /// Overrides the split divider thickness in logical points.
    pub fn divider_size(mut self, px: f32) -> Self {
        self.divider_size = Some(px.max(1.0));
        self
    }

    /// Overrides the idle split divider color.
    pub fn divider_color(mut self, color: Color) -> Self {
        self.divider_color = Some(color);
        self
    }

    /// Overrides the hovered split divider color.
    pub fn divider_hover_color(mut self, color: Color) -> Self {
        self.divider_hover_color = Some(color);
        self
    }

    /// Overrides the drop-zone preview fill color.
    pub fn drop_highlight(mut self, color: Color) -> Self {
        self.drop_highlight = Some(color);
        self
    }

    /// Overrides the edge split zone fraction (`0.0..=0.5`).
    pub fn edge_fraction(mut self, frac: f32) -> Self {
        self.edge_fraction = Some(frac.clamp(0.0, 0.5));
        self
    }
}

/// Interactive response returned by [`DockArea::show`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DockResponse {
    /// `true` if the tree layout, active tabs, or split ratios changed this frame.
    pub changed: bool,
    /// Tab removed via its close button this frame (already pruned from the tree).
    pub closed: Option<TabId>,
}

#[derive(Clone, Copy)]
enum DockAction {
    Activate(TabId),
    Close(TabId),
    Move(TabId, usize, DockZone),
}

struct DockCtx<'c> {
    title: &'c mut dyn FnMut(TabId) -> String,
    content: &'c mut dyn FnMut(&mut UiContext, TabId),
    style: &'c DockStyle,
    closable: bool,
    kind: String,
    leaf_counter: usize,
    actions: Vec<DockAction>,
    ratio_changed: bool,
}

/// Docking workspace rendering a [`DockTree`] as nested [`SplitPane`]s with draggable, closable
/// tab strips.
///
/// Drag a tab onto another pane's center (or tab strip) to merge it there, or onto a
/// Left/Right/Top/Bottom edge zone to split that pane. `title(tab)` supplies tab captions and
/// `content(ui, tab)` renders the active tab of each pane. The area fills its parent container.
pub struct DockArea<'a, T, C>
where
    T: FnMut(TabId) -> String,
    C: FnMut(&mut UiContext, TabId),
{
    id_label: &'a str,
    tree: &'a mut DockTree,
    title: T,
    content: C,
    style: DockStyle,
    closable: bool,
}

impl<'a, T, C> DockArea<'a, T, C>
where
    T: FnMut(TabId) -> String,
    C: FnMut(&mut UiContext, TabId),
{
    /// Creates a dock area over `tree` with tab captions from `title` and bodies from `content`.
    pub fn new(id_label: &'a str, tree: &'a mut DockTree, title: T, content: C) -> Self {
        Self {
            id_label,
            tree,
            title,
            content,
            style: DockStyle::default(),
            closable: true,
        }
    }

    /// Applies a [`DockStyle`] override bundle.
    pub fn style(mut self, style: DockStyle) -> Self {
        self.style = style;
        self
    }

    /// Enables or disables per-tab close buttons (defaults to `true`).
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Emits the dock area, applies tab activation, close, and drag-drop edits to the tree, and
    /// returns a [`DockResponse`].
    pub fn show(self, ui: &mut UiContext) -> DockResponse {
        let DockArea {
            id_label,
            tree,
            mut title,
            mut content,
            style,
            closable,
        } = self;
        let area_id = ui.ids.id(id_label);
        let ctx = RefCell::new(DockCtx {
            title: &mut title,
            content: &mut content,
            style: &style,
            closable,
            kind: format!("__lumenic_dock_tab_{:016x}__", area_id.0),
            leaf_counter: 0,
            actions: Vec::new(),
            ratio_changed: false,
        });
        let b = ui.container_with_id(AxisKind::Col, id_label, area_id, |ui| {
            render_node(ui, &mut tree.root, &ctx);
        });
        fill_parent(b);

        let DockCtx {
            actions,
            ratio_changed,
            ..
        } = ctx.into_inner();
        let mut resp = DockResponse {
            changed: ratio_changed,
            closed: None,
        };
        for action in actions {
            let did = match action {
                DockAction::Activate(t) => tree.activate(t),
                DockAction::Close(t) => {
                    let ok = tree.close_tab(t);
                    if ok {
                        resp.closed = Some(t);
                    }
                    ok
                }
                DockAction::Move(t, leaf, zone) => tree.move_tab(t, leaf, zone),
            };
            resp.changed |= did;
        }
        if resp.changed {
            ui.mark_dirty();
        }
        resp
    }
}

impl<T, C> Widget for DockArea<'_, T, C>
where
    T: FnMut(TabId) -> String,
    C: FnMut(&mut UiContext, TabId),
{
    type Response<'u> = DockResponse;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        DockArea::show(self, ui)
    }
}

fn fill_parent(b: StyleBuilder<'_>) {
    let _ = b.grow(1.0).w_frac(1.0);
}

fn render_node(ui: &mut UiContext, node: &mut DockNode, ctx: &RefCell<DockCtx<'_>>) {
    match node {
        DockNode::Split {
            axis,
            ratio,
            first,
            second,
        } => {
            let (div_sz, div_col, div_hover) = {
                let c = ctx.borrow();
                (
                    c.style.divider_size.unwrap_or(6.0),
                    c.style.divider_color,
                    c.style.divider_hover_color,
                )
            };
            let mut pane = match axis {
                DockAxis::Horizontal => SplitPane::horizontal("__dock_split__", ratio),
                DockAxis::Vertical => SplitPane::vertical("__dock_split__", ratio),
            }
            .divider_size(div_sz);
            if let Some(c) = div_col {
                pane = pane.divider_color(c);
            }
            if let Some(c) = div_hover {
                pane = pane.divider_hover_color(c);
            }
            let b = pane.show(
                ui,
                |ui| render_node(ui, first, ctx),
                |ui| render_node(ui, second, ctx),
            );
            if b.changed {
                ctx.borrow_mut().ratio_changed = true;
            }
            fill_parent(b);
        }
        DockNode::Tabs { tabs, active } => render_leaf(ui, tabs, *active, ctx),
    }
}

fn close_icon(ui: &mut UiContext, color: Color) {
    let cid = ui.ids.id("__dock_x__");
    let mut n = LayoutNode::new_leaf(cid, Role::Container, String::new());
    n.style.width = Some(10.0);
    n.style.height = Some(10.0);
    n.payload = NodePayload::Segments {
        segments: vec![
            StrokeSegment {
                p0: [0.2, 0.2],
                p1: [0.8, 0.8],
                width: 0.16,
                color,
            },
            StrokeSegment {
                p0: [0.8, 0.2],
                p1: [0.2, 0.8],
                width: 0.16,
                color,
            },
        ],
        normalized: true,
    };
    n.intrinsic_w = 10.0;
    n.intrinsic_h = 10.0;
    n.content_w = 10.0;
    n.content_h = 10.0;
    ui.alloc_node(n, true);
}

fn render_leaf(ui: &mut UiContext, tabs: &[TabId], active: usize, ctx: &RefCell<DockCtx<'_>>) {
    let mut c = ctx.borrow_mut();
    let leaf_index = c.leaf_counter;
    c.leaf_counter = c.leaf_counter.saturating_add(1);
    let theme = ui.theme;
    let st = c.style.clone();
    let ts = &st.tabs;
    let kind = c.kind.clone();
    let closable = c.closable;

    let leaf_label = "__dock_leaf__";
    let leaf_id = ui.ids.id(leaf_label);
    let strip_id = ui.ids.id("__dock_strip__");
    let leaf_rect = ui.prev_rects.get(&leaf_id).copied();
    let strip_rect = ui.prev_rects.get(&strip_id).copied();
    let edge = st.edge_fraction.unwrap_or(0.25);
    let zone_for = |x: f32, y: f32| -> DockZone {
        match leaf_rect {
            Some(r) if !strip_rect.is_some_and(|s| s.contains(x, y)) => zone_at(r, x, y, edge),
            _ => DockZone::Center,
        }
    };
    let drop_pos = ui.dropped_drag.as_ref().map(|(p, _)| *p);
    let hover_zone = ui
        .pointer_pos
        .filter(|_| ui.active_drag().is_some_and(|p| p.kind == kind))
        .map(|[x, y]| zone_for(x, y));

    let active_bg = ts.active_bg.unwrap_or(theme.surface_alt);
    let inactive_bg = ts.inactive_bg.unwrap_or(Color::TRANSPARENT);
    let active_fg = ts.active_fg.unwrap_or(theme.text);
    let inactive_fg = ts.inactive_fg.unwrap_or(theme.text_muted);
    let indicator_col = ts.indicator_color.unwrap_or(theme.primary);
    let indicator_h = ts.indicator_height.unwrap_or(2.0).max(0.0);
    let [pad_x, pad_y] = ts.tab_padding.unwrap_or([12.0, 7.0]);
    let tab_r = ts.tab_radius.unwrap_or(0.0).max(0.0);
    let close_hover_bg = ts.close_hover_bg.unwrap_or(theme.border);
    let (bar_bw, bar_bc) = ts.bar_border.unwrap_or((1.0, theme.border));
    let content_bg = st.content_bg.unwrap_or(theme.surface);
    let content_pad = st.content_padding.unwrap_or(8.0);
    let (pane_bw, pane_bc) = st.pane_border.unwrap_or((1.0, theme.border));
    let pane_r = st.pane_radius.unwrap_or(theme.radius);
    let primary = theme.primary;
    let highlight = st
        .drop_highlight
        .unwrap_or(Color::rgba(primary.r, primary.g, primary.b, 60));

    let active_tab = tabs.get(active.min(tabs.len().saturating_sub(1))).copied();
    let enabled = ui.is_scope_enabled();

    let dropped = ui.drop_target(leaf_label, &kind, |ui, _over| {
        let strip = ui.container_with_id(AxisKind::Row, "__dock_strip__", strip_id, |ui| {
            for (i, &tab) in tabs.iter().enumerate() {
                let is_active = i == active.min(tabs.len().saturating_sub(1));
                let caption = (c.title)(tab);
                ui.ids.push_u64(tab.0);
                let src_label = "__dock_tab__";
                let src_id = ui.ids.id(src_label);
                if enabled && (ui.clicked_id == Some(src_id) || ui.activated_id == Some(src_id)) {
                    c.actions.push(DockAction::Activate(tab));
                }
                let fg = if is_active { active_fg } else { inactive_fg };
                let data = tab.0.to_string();
                let mut close_clicked = false;
                let mut b = ui.drag_source(src_label, &kind, &data, &caption, |ui| {
                    let _ = ui
                        .row(|ui| {
                            ui.txt(&caption).fg(fg);
                            if closable {
                                let close_fg = ts.close_fg.unwrap_or(fg);
                                close_clicked = ui
                                    .btn_with("__dock_close__", |ui| close_icon(ui, close_fg))
                                    .w(16.0)
                                    .h(16.0)
                                    .p(0.0)
                                    .center()
                                    .bg(Color::TRANSPARENT)
                                    .hover_bg(close_hover_bg)
                                    .r(4.0)
                                    .clicked();
                            }
                        })
                        .gap(6.0)
                        .align_center();
                });
                if close_clicked && enabled {
                    c.actions.push(DockAction::Close(tab));
                }
                {
                    let n = &mut b.ui.nodes[b.node_idx];
                    n.role = Role::Tab;
                    n.label = caption;
                    n.focusable = enabled;
                    n.semantic_value =
                        Some(String::from(if is_active { "selected" } else { "false" }));
                }
                b = b
                    .px(pad_x)
                    .py(pad_y)
                    .bg(if is_active { active_bg } else { inactive_bg })
                    .r(tab_r)
                    .bd_bottom(if is_active { indicator_h } else { 0.0 }, indicator_col);
                if let Some(h) = ts.hover_bg {
                    b = b.hover_bg(h);
                }
                let _ = b;
                ui.ids.pop_id();
            }
        });
        let strip_idx = strip.node_idx;
        strip.ui.nodes[strip_idx].role = Role::TabList;
        let mut strip = strip.gap(2.0);
        if let Some(bg) = ts.bar_bg {
            strip = strip.bg(bg);
        }
        if bar_bw > 0.0 {
            let _ = strip.bd_bottom(bar_bw, bar_bc);
        }

        let body = ui.col(|ui| {
            if let Some(tab) = active_tab {
                ui.ids.push_u64(tab.0);
                (c.content)(ui, tab);
                ui.ids.pop_id();
            }
        });
        let _ = body.grow(1.0).p(content_pad).clip();

        if let (Some(zone), Some(r)) = (hover_zone, leaf_rect) {
            let z = zone_rect(r, zone);
            let _ = ui
                .overlay(|_| {})
                .pos(z.x, z.y)
                .w(z.w)
                .h(z.h)
                .bg(highlight)
                .r(pane_r)
                .passthrough();
        }
    });

    if let (Some(payload), Some([x, y])) = (dropped, drop_pos) {
        if let Ok(raw) = payload.data.parse::<u64>() {
            c.actions
                .push(DockAction::Move(TabId(raw), leaf_index, zone_for(x, y)));
        }
    }

    if let Some(idx) = ui.nodes.iter().rposition(|n| n.id == leaf_id) {
        let b = StyleBuilder {
            ui,
            node_idx: idx,
            changed: false,
        };
        let _ = b
            .grow(1.0)
            .bg(content_bg)
            .bd(pane_bw, pane_bc)
            .r(pane_r)
            .clip();
    }
}

#[cfg(test)]
mod tests {
    use super::{DockArea, DockAxis, DockNode, DockTree, DockZone, TabId};
    use crate::ui::context::UiContext;
    use crate::ui::draw::{DrawCmd, Role};
    use crate::ui::types::{Color, PointerButton, Rect};

    fn t(n: u64) -> TabId {
        TabId(n)
    }

    #[test]
    fn dock_tree_move_to_edge_splits_and_center_merges() {
        let mut tree = DockTree::new(vec![t(1), t(2), t(3)]);
        assert_eq!(tree.leaf_count(), 1);

        // Drag tab 2 to the right edge of its own leaf: split into two leaves.
        assert!(tree.move_tab(t(2), 0, DockZone::Right));
        assert_eq!(tree.leaf_count(), 2);
        assert_eq!(tree.leaf(0), Some((&[t(1), t(3)][..], 0)));
        assert_eq!(tree.leaf(1), Some((&[t(2)][..], 0)));
        assert!(matches!(
            tree.root,
            DockNode::Split {
                axis: DockAxis::Horizontal,
                ..
            }
        ));

        // Drag tab 3 to the bottom of leaf 1: nested vertical split.
        assert!(tree.move_tab(t(3), 1, DockZone::Bottom));
        assert_eq!(tree.leaf_count(), 3);
        assert_eq!(tree.leaf_of(t(3)), Some(2));

        // Merge tab 3 into leaf 0's center: its leaf empties and the vertical split collapses.
        assert!(tree.move_tab(t(3), 0, DockZone::Center));
        assert_eq!(tree.leaf_count(), 2);
        assert_eq!(tree.leaf(0), Some((&[t(1), t(3)][..], 1)));
        assert_eq!(tree.leaf(1), Some((&[t(2)][..], 0)));

        // Single-tab leaf onto its own edge is a no-op.
        assert!(!tree.move_tab(t(2), 1, DockZone::Left));
        // Unknown tabs and duplicate inserts are rejected.
        assert!(!tree.move_tab(t(99), 0, DockZone::Center));
        assert!(!tree.add_tab(0, t(2)));
        assert!(tree.add_tab(1, t(4)));
        assert_eq!(tree.leaf(1), Some((&[t(2), t(4)][..], 1)));
        assert!(tree.split_leaf(0, DockZone::Top, vec![t(5)]));
        assert_eq!(tree.leaf_of(t(5)), Some(0));
        assert_eq!(tree.tabs(), vec![t(5), t(1), t(3), t(2), t(4)]);
    }

    #[test]
    fn dock_tree_close_prunes_empty_leaves_and_collapses_splits() {
        let mut tree = DockTree::from_root(DockNode::split(
            DockAxis::Horizontal,
            0.3,
            DockNode::leaf(vec![t(1)]),
            DockNode::split(
                DockAxis::Vertical,
                0.5,
                DockNode::leaf(vec![t(2), t(3)]),
                DockNode::leaf(vec![t(4)]),
            ),
        ));
        assert_eq!(tree.leaf_count(), 3);

        // Closing the active tab keeps a valid active index.
        assert!(tree.activate(t(3)));
        assert!(tree.close_tab(t(3)));
        assert_eq!(tree.leaf(1), Some((&[t(2)][..], 0)));

        // Closing the last tab of a leaf collapses its parent split into the sibling.
        assert!(tree.close_tab(t(4)));
        assert_eq!(tree.leaf_count(), 2);
        assert!(matches!(
            &tree.root,
            DockNode::Split { axis: DockAxis::Horizontal, second, .. }
                if matches!(**second, DockNode::Tabs { .. })
        ));
        assert!(tree.close_tab(t(1)));
        assert_eq!(tree.root, DockNode::leaf(vec![t(2)]));
        assert!(tree.close_tab(t(2)));
        assert_eq!(tree.root, DockNode::leaf(Vec::new()));
        assert!(!tree.close_tab(t(2)));

        // Empty leaves given to from_root are pruned.
        let pruned = DockTree::from_root(DockNode::split(
            DockAxis::Vertical,
            0.5,
            DockNode::leaf(Vec::new()),
            DockNode::leaf(vec![t(7)]),
        ));
        assert_eq!(pruned.root, DockNode::leaf(vec![t(7)]));
    }

    #[test]
    fn dock_zone_classification() {
        let r = Rect::new(0.0, 0.0, 200.0, 100.0);
        assert_eq!(super::zone_at(r, 100.0, 50.0, 0.25), DockZone::Center);
        assert_eq!(super::zone_at(r, 10.0, 50.0, 0.25), DockZone::Left);
        assert_eq!(super::zone_at(r, 195.0, 50.0, 0.25), DockZone::Right);
        assert_eq!(super::zone_at(r, 100.0, 5.0, 0.25), DockZone::Top);
        assert_eq!(super::zone_at(r, 100.0, 95.0, 0.25), DockZone::Bottom);
    }

    fn titles(tab: TabId) -> String {
        format!("Tab{}", tab.0)
    }

    fn frame(ui: &mut UiContext, tree: &mut DockTree) -> super::DockResponse {
        ui.begin_frame(800.0, 600.0, 1.0);
        let mut resp = super::DockResponse::default();
        ui.col(|ui| {
            resp = DockArea::new("dock", tree, titles, |ui, tab| {
                ui.txt(&format!("Body{}", tab.0));
            })
            .show(ui);
        })
        .w(800.0)
        .h(600.0);
        ui.end_frame();
        resp
    }

    fn tab_rect(ui: &UiContext, label: &str) -> Rect {
        ui.semantics()
            .iter()
            .find(|n| n.role == Role::Tab && n.label == label)
            .unwrap_or_else(|| panic!("tab {label}"))
            .bounds
    }

    fn drag(ui: &mut UiContext, tree: &mut DockTree, from: [f32; 2], to: [f32; 2]) -> bool {
        ui.on_pointer_move(from[0], from[1]);
        ui.on_pointer_down(PointerButton::Left);
        frame(ui, tree);
        ui.on_pointer_move(to[0], to[1]);
        assert!(ui.active_drag().is_some(), "drag must start");
        frame(ui, tree);
        let p = ui.theme().primary;
        let hl = Color::rgba(p.r, p.g, p.b, 60);
        assert!(
            ui.draw_list()
                .overlay_cmds
                .iter()
                .any(|c| matches!(c, DrawCmd::Rect { bg, .. } if *bg == hl)),
            "drop zone preview drawn while dragging"
        );
        ui.on_pointer_up(PointerButton::Left);
        frame(ui, tree).changed
    }

    #[test]
    fn dock_area_drag_tab_to_edge_splits_then_to_center_merges_and_close_prunes() {
        let mut ui = UiContext::new();
        let mut tree = DockTree::new(vec![t(1), t(2)]);
        frame(&mut ui, &mut tree);
        frame(&mut ui, &mut tree);
        assert!(ui.semantics().iter().any(|n| n.label == "Body1"));
        let pane = ui
            .semantics()
            .iter()
            .find(|n| n.label == "__dock_leaf__")
            .map(|n| n.bounds)
            .or_else(|| ui.prev_rect_by_label("__dock_leaf__"))
            .expect("leaf rect");
        assert!(
            pane.w > 700.0 && pane.h > 500.0,
            "leaf fills area: {pane:?}"
        );

        // Clicking Tab2 activates it.
        let r2 = tab_rect(&ui, "Tab2");
        ui.on_pointer_move(r2.x + 5.0, r2.y + 5.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        assert!(frame(&mut ui, &mut tree).changed);
        frame(&mut ui, &mut tree);
        assert!(ui.semantics().iter().any(|n| n.label == "Body2"));

        // Drag Tab2 to the right edge: splits horizontally.
        let r2 = tab_rect(&ui, "Tab2");
        let to = [pane.x + pane.w - 10.0, pane.y + pane.h * 0.5];
        assert!(drag(&mut ui, &mut tree, [r2.x + 5.0, r2.y + 5.0], to));
        assert_eq!(tree.leaf_count(), 2);
        assert_eq!(tree.leaf_of(t(2)), Some(1));
        frame(&mut ui, &mut tree);
        let r1 = tab_rect(&ui, "Tab1");
        let r2 = tab_rect(&ui, "Tab2");
        assert!(
            r2.x > r1.x + 300.0,
            "Tab2 moved to the right pane: {r1:?} {r2:?}"
        );

        // Drag Tab1 onto the center of the right pane: merges and the split collapses.
        let to = [pane.x + pane.w * 0.75, pane.y + pane.h * 0.5];
        assert!(drag(&mut ui, &mut tree, [r1.x + 5.0, r1.y + 5.0], to));
        assert_eq!(tree.leaf_count(), 1);
        assert_eq!(tree.leaf(0), Some((&[t(2), t(1)][..], 1)));

        // Close Tab1 via its close button.
        frame(&mut ui, &mut tree);
        let close = ui
            .semantics()
            .iter()
            .filter(|n| n.label == "__dock_close__")
            .map(|n| n.bounds)
            .max_by(|a, b| a.x.total_cmp(&b.x))
            .expect("close button");
        ui.on_pointer_move(close.x + close.w * 0.5, close.y + close.h * 0.5);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        let resp = frame(&mut ui, &mut tree);
        assert_eq!(resp.closed, Some(t(1)));
        assert_eq!(tree.tabs(), vec![t(2)]);
    }
}
