//! Virtualized hierarchical tree over a flat pre-order node slice.

use std::collections::{HashMap, HashSet};

use super::*;
use crate::sys::id::WidgetId;
use crate::ui::context::Widget;

/// One node of a flat pre-order tree passed to [`VirtualTree`].
///
/// A node's descendants are the contiguous items that follow it with a strictly greater `depth`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VirtualTreeItem<'a> {
    /// Application-defined stable identifier (unique within the slice).
    pub id: u64,
    /// Nesting depth (`0` for roots).
    pub depth: u16,
    /// Displayed row text.
    pub label: &'a str,
    /// Whether the row renders an expand/collapse chevron.
    pub has_children: bool,
}

impl<'a> VirtualTreeItem<'a> {
    /// Creates a tree item.
    pub const fn new(id: u64, depth: u16, label: &'a str, has_children: bool) -> Self {
        Self {
            id,
            depth,
            label,
            has_children,
        }
    }
}

/// Persistent expansion, selection, and keyboard cursor state for a [`VirtualTree`].
///
/// Caches per-item structure (subtree ends, parents, id lookup) and the visible row list. Each
/// frame hashes `(id, depth, has_children)` of every item (a cheap `O(N)` scan, well under 1 ms
/// for 100k items); the structure cache rebuilds only when that fingerprint changes (or after
/// [`Self::invalidate`]), and the visible list rebuilds in `O(V)` (`V` = visible rows) only after
/// expansion changes. Emitted rows and layout nodes stay `O(window)`.
#[derive(Clone, Debug, Default)]
pub struct VirtualTreeState {
    expanded: HashSet<u64>,
    selected: HashSet<u64>,
    anchor: Option<u64>,
    cursor: Option<u64>,
    revision: u64,
    cache: TreeCache,
}

#[derive(Clone, Debug, Default)]
struct TreeCache {
    items_key: Option<(usize, u64)>,
    subtree_end: Vec<usize>,
    parent: Vec<Option<usize>>,
    index_of: HashMap<u64, usize>,
    visible_revision: Option<u64>,
    visible: Vec<usize>,
    rendered: Vec<(WidgetId, u64)>,
}

impl VirtualTreeState {
    /// Creates an empty state with every node collapsed and nothing selected.
    pub fn new() -> Self {
        Self::default()
    }

    /// Forces the structure cache to rebuild on the next frame (call after mutating items in place).
    pub fn invalidate(&mut self) {
        self.cache.items_key = None;
        self.cache.visible_revision = None;
    }

    /// Returns whether the node `id` is expanded.
    pub fn is_expanded(&self, id: u64) -> bool {
        self.expanded.contains(&id)
    }

    /// Expands or collapses the node `id`.
    pub fn set_expanded(&mut self, id: u64, open: bool) {
        let changed = if open {
            self.expanded.insert(id)
        } else {
            self.expanded.remove(&id)
        };
        if changed {
            self.revision = self.revision.wrapping_add(1);
        }
    }

    /// Toggles expansion of the node `id`.
    pub fn toggle_expanded(&mut self, id: u64) {
        let open = !self.is_expanded(id);
        self.set_expanded(id, open);
    }

    /// Expands every item in `items` that has children.
    pub fn expand_all(&mut self, items: &[VirtualTreeItem<'_>]) {
        self.expanded
            .extend(items.iter().filter(|it| it.has_children).map(|it| it.id));
        self.revision = self.revision.wrapping_add(1);
    }

    /// Collapses every node.
    pub fn collapse_all(&mut self) {
        if !self.expanded.is_empty() {
            self.expanded.clear();
            self.revision = self.revision.wrapping_add(1);
        }
    }

    /// Returns the set of selected node ids.
    pub fn selected(&self) -> &HashSet<u64> {
        &self.selected
    }

    /// Returns whether the node `id` is selected.
    pub fn is_selected(&self, id: u64) -> bool {
        self.selected.contains(&id)
    }

    /// Replaces the selection with the single node `id` and moves the cursor and anchor to it.
    pub fn select_only(&mut self, id: u64) {
        self.selected.clear();
        self.selected.insert(id);
        self.anchor = Some(id);
        self.cursor = Some(id);
    }

    /// Clears the selection (the cursor is kept).
    pub fn clear_selection(&mut self) {
        self.selected.clear();
    }

    /// Returns the keyboard cursor node id, if any.
    pub fn cursor(&self) -> Option<u64> {
        self.cursor
    }

    /// Returns the range-selection anchor node id, if any.
    pub fn anchor(&self) -> Option<u64> {
        self.anchor
    }

    /// Returns item indices of the currently visible rows in display order (valid after a frame).
    pub fn visible_rows(&self) -> &[usize] {
        &self.cache.visible
    }

    /// Returns the number of visible rows (valid after a frame).
    pub fn visible_len(&self) -> usize {
        self.cache.visible.len()
    }

    /// Rebuilds caches as needed for `items`.
    fn sync(&mut self, items: &[VirtualTreeItem<'_>]) {
        // Structural fingerprint over (id, depth, has_children): a per-frame rebuilt `Vec` often
        // reuses the same address and length, so pointer identity alone would miss edits.
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for it in items {
            let shape = u64::from(it.depth) | (u64::from(it.has_children) << 16);
            h = (h ^ it.id).wrapping_mul(0x0000_0100_0000_01b3);
            h = (h ^ shape).wrapping_mul(0x0000_0100_0000_01b3);
        }
        let key = (items.len(), h);
        if self.cache.items_key != Some(key) {
            self.rebuild_structure(items);
            self.cache.items_key = Some(key);
            self.cache.visible_revision = None;
        }
        if self.cache.visible_revision != Some(self.revision) {
            self.rebuild_visible(items);
            self.cache.visible_revision = Some(self.revision);
        }
    }

    fn rebuild_structure(&mut self, items: &[VirtualTreeItem<'_>]) {
        let n = items.len();
        let c = &mut self.cache;
        c.subtree_end.clear();
        c.subtree_end.resize(n, n);
        c.parent.clear();
        c.parent.resize(n, None);
        c.index_of.clear();
        c.index_of.reserve(n);
        let mut stack: Vec<usize> = Vec::new();
        for (i, it) in items.iter().enumerate() {
            while let Some(&top) = stack.last() {
                if items[top].depth >= it.depth {
                    c.subtree_end[top] = i;
                    stack.pop();
                } else {
                    break;
                }
            }
            c.parent[i] = stack.last().copied();
            stack.push(i);
            c.index_of.entry(it.id).or_insert(i);
        }
    }

    fn rebuild_visible(&mut self, items: &[VirtualTreeItem<'_>]) {
        let c = &mut self.cache;
        c.visible.clear();
        let mut i = 0usize;
        while i < items.len() {
            c.visible.push(i);
            let it = &items[i];
            i = if it.has_children && self.expanded.contains(&it.id) {
                i.saturating_add(1)
            } else {
                c.subtree_end[i].max(i.saturating_add(1))
            };
        }
    }

    /// Returns the display position of item index `idx`, if visible (`O(log V)`).
    fn visible_pos(&self, idx: usize) -> Option<usize> {
        self.cache.visible.binary_search(&idx).ok()
    }

    fn select_range(&mut self, items: &[VirtualTreeItem<'_>], to_pos: usize) {
        let anchor_pos = self
            .anchor
            .and_then(|a| self.cache.index_of.get(&a).copied())
            .and_then(|i| self.visible_pos(i))
            .unwrap_or(to_pos);
        let (lo, hi) = if anchor_pos <= to_pos {
            (anchor_pos, to_pos)
        } else {
            (to_pos, anchor_pos)
        };
        self.selected.clear();
        let end = hi.saturating_add(1).min(self.cache.visible.len());
        for p in lo..end {
            let idx = self.cache.visible[p];
            self.selected.insert(items[idx].id);
        }
    }
}

/// Derives a scope-independent child id for row `item` of the tree `tree` (`salt` separates roles).
fn tree_child_id(tree: WidgetId, item: u64, salt: u64) -> WidgetId {
    let mut x = tree.0 ^ item.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt;
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    WidgetId(x)
}

const ROW_SALT: u64 = 0x5654_5f52_4f57;
const CHEV_SALT: u64 = 0x5654_5f43_4856;

/// Virtualized tree view rendering only on-screen rows of a flat pre-order node slice.
///
/// Handles 100k+ nodes: each frame emits `O(window)` rows plus top/bottom spacers. Keyboard (when
/// a row is focused): `Up`/`Down` move, `Home`/`End` jump, `Right` expands or moves to the first
/// child, `Left` collapses or moves to the parent, `Enter`/`Space` toggles expansion. `Shift`
/// extends a range selection from the anchor, `Ctrl` moves the cursor without changing the
/// selection. Mouse: click selects, `Ctrl`-click toggles, `Shift`-click selects a range, chevron
/// click or double-click toggles expansion.
pub struct VirtualTree<'a> {
    id_label: &'a str,
    items: &'a [VirtualTreeItem<'a>],
    state: &'a mut VirtualTreeState,
    style: TreeStyle,
    row_height: f32,
    multi_select: bool,
    enabled: bool,
}

impl<'a> VirtualTree<'a> {
    /// Creates a virtual tree over the pre-order `items`, persisting interaction in `state`.
    pub fn new(
        id_label: &'a str,
        items: &'a [VirtualTreeItem<'a>],
        state: &'a mut VirtualTreeState,
    ) -> Self {
        Self {
            id_label,
            items,
            state,
            style: TreeStyle::default(),
            row_height: 26.0,
            multi_select: true,
            enabled: true,
        }
    }

    /// Applies a [`TreeStyle`] override bundle.
    pub fn style(mut self, style: TreeStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets the fixed row height in logical points (defaults to `26.0`).
    pub fn row_height(mut self, h: f32) -> Self {
        self.row_height = if h.is_finite() { h.max(1.0) } else { 26.0 };
        self
    }

    /// Enables or disables `Ctrl`/`Shift` multi-selection (defaults to `true`).
    pub fn multi_select(mut self, on: bool) -> Self {
        self.multi_select = on;
        self
    }

    /// Sets whether the tree is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits the tree and returns the scroll container [`StyleBuilder`] (`.changed()` is `true`
    /// when selection, cursor, or expansion changed this frame).
    pub fn show(self, ui: &mut UiContext) -> StyleBuilder<'_> {
        let VirtualTree {
            id_label,
            items,
            state,
            style,
            row_height: rh,
            multi_select,
            enabled,
        } = self;
        let tree_id = ui.ids.id(id_label);
        let enabled = enabled && ui.is_scope_enabled();
        state.sync(items);
        if let Some(c) = state.cursor {
            if !state.cache.index_of.contains_key(&c) {
                state.cursor = None;
            }
        }

        let mut changed = false;
        let mods = ui.last_modifiers;
        let multi_ctrl = multi_select && mods.ctrl;
        let multi_shift = multi_select && mods.shift;

        if enabled {
            // Pointer input against the rows rendered last frame.
            let mut toggle: Option<u64> = None;
            let mut pick: Option<u64> = None;
            for &(rid, item_id) in &state.cache.rendered {
                let cid = tree_child_id(tree_id, item_id, CHEV_SALT);
                if ui.clicked_id == Some(cid) {
                    toggle = Some(item_id);
                } else if ui.double_clicked_id == Some(rid) {
                    toggle = Some(item_id);
                    pick = Some(item_id);
                } else if ui.clicked_id == Some(rid) {
                    pick = Some(item_id);
                }
            }
            if let Some(id) = toggle {
                let has_children = state
                    .cache
                    .index_of
                    .get(&id)
                    .is_some_and(|&i| items[i].has_children);
                if has_children {
                    state.toggle_expanded(id);
                    state.sync(items);
                    changed = true;
                }
                ui.consume_click();
            }
            if let Some(id) = pick {
                let pos = state
                    .cache
                    .index_of
                    .get(&id)
                    .and_then(|&i| state.visible_pos(i));
                if let Some(pos) = pos {
                    if multi_shift {
                        state.select_range(items, pos);
                    } else if multi_ctrl {
                        if !state.selected.remove(&id) {
                            state.selected.insert(id);
                        }
                        state.anchor = Some(id);
                    } else {
                        state.selected.clear();
                        state.selected.insert(id);
                        state.anchor = Some(id);
                    }
                    state.cursor = Some(id);
                    changed = true;
                }
                ui.consume_click();
            }

            // Keyboard input when any row of this tree holds focus.
            let focused_item = ui.focused_id.and_then(|f| {
                let cursor_hit = state
                    .cursor
                    .filter(|&c| tree_child_id(tree_id, c, ROW_SALT) == f);
                cursor_hit.or_else(|| {
                    state
                        .cache
                        .rendered
                        .iter()
                        .find(|(rid, _)| *rid == f)
                        .map(|&(_, id)| id)
                })
            });
            if let Some(fid) = focused_item {
                if state.cursor != Some(fid) {
                    state.cursor = Some(fid);
                }
                if let Some(key) = ui.last_key_pressed {
                    if handle_key(state, items, key, multi_ctrl, multi_shift) {
                        changed = true;
                        if let Some(c) = state.cursor {
                            ui.focused_id = Some(tree_child_id(tree_id, c, ROW_SALT));
                            ui.focus_visible = true;
                            scroll_cursor_into_view(ui, state, tree_id, id_label, rh);
                        }
                    }
                }
            }
        }

        let theme = ui.theme;
        let primary = theme.primary;
        let selected_bg = style
            .selected_bg
            .unwrap_or(Color::rgba(primary.r, primary.g, primary.b, 38));
        let hover_bg = style.hover_bg.unwrap_or(theme.surface_alt);
        let chevron_col = style.chevron_color.unwrap_or(theme.text_muted);
        let [pad_x, pad_y] = style.row_padding.unwrap_or([8.0, 2.0]);
        let row_radius = style.row_radius.unwrap_or(6.0).max(0.0);
        let indent_px = style.indent_px.unwrap_or(16.0).max(0.0);
        let fg = style.fg.unwrap_or(theme.text);
        let selected_fg = style.selected_fg.or(style.fg).unwrap_or(theme.text);

        let mut rendered = core::mem::take(&mut state.cache.rendered);
        rendered.clear();
        let visible = &state.cache.visible;
        let expanded = &state.expanded;
        let selected = &state.selected;
        let mut builder = ui.vlist(id_label, visible.len(), rh, |ui, pos| {
            let Some(&idx) = visible.get(pos) else {
                return;
            };
            let it = &items[idx];
            let rid = tree_child_id(tree_id, it.id, ROW_SALT);
            rendered.push((rid, it.id));
            let is_sel = selected.contains(&it.id);
            let is_open = it.has_children && expanded.contains(&it.id);
            let indent = f32::from(it.depth) * indent_px;
            let _ = ui.ids.register_interactive(rid);
            let row = ui.container_with_id(AxisKind::Row, it.label, rid, |ui| {
                if it.has_children {
                    let cid = tree_child_id(tree_id, it.id, CHEV_SALT);
                    let _ = ui.ids.register_interactive(cid);
                    let chev = ui.container_with_id(AxisKind::Row, "__vt_chev__", cid, |ui| {
                        emit_chevron_icon(
                            ui,
                            "__vt_chev_icon__",
                            if is_open {
                                ChevronDir::Down
                            } else {
                                ChevronDir::Right
                            },
                            12.0,
                            chevron_col,
                        );
                    });
                    let n = &mut chev.ui.nodes[chev.node_idx];
                    n.role = Role::Button;
                    n.hit_testable = enabled;
                    n.enabled = enabled;
                } else {
                    ui.txt("").w(12.0).h(12.0);
                }
                ui.txt(it.label)
                    .fg(if is_sel { selected_fg } else { fg })
                    .grow(1.0)
                    .ellipsis();
            });
            let idx_node = row.node_idx;
            {
                let n = &mut row.ui.nodes[idx_node];
                n.role = Role::TreeItem;
                n.focusable = enabled;
                n.hit_testable = enabled;
                n.enabled = enabled;
                n.semantic_value = Some(String::from(match (is_sel, it.has_children, is_open) {
                    (true, true, true) => "selected expanded",
                    (true, true, false) => "selected collapsed",
                    (true, false, _) => "selected",
                    (false, true, true) => "expanded",
                    (false, true, false) => "collapsed",
                    (false, false, _) => "false",
                }));
            }
            let _ = row
                .grow(1.0)
                .align_center()
                .pl(pad_x + indent)
                .pr(pad_x)
                .py(pad_y)
                .gap(6.0)
                .bg(if is_sel {
                    selected_bg
                } else {
                    Color::TRANSPARENT
                })
                .hover_bg(hover_bg)
                .r(row_radius);
        });
        state.cache.rendered = rendered;
        builder.ui.nodes[builder.node_idx].role = Role::Tree;
        builder.changed = changed;
        builder
    }
}

impl Widget for VirtualTree<'_> {
    type Response<'u> = StyleBuilder<'u>;
    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        VirtualTree::show(self, ui)
    }
}

/// Applies one navigation key to `state`; returns `true` if anything changed.
fn handle_key(
    state: &mut VirtualTreeState,
    items: &[VirtualTreeItem<'_>],
    key: Key,
    ctrl: bool,
    shift: bool,
) -> bool {
    let len = state.cache.visible.len();
    if len == 0 {
        return false;
    }
    let cur_idx = state
        .cursor
        .and_then(|c| state.cache.index_of.get(&c).copied());
    let cur_pos = cur_idx.and_then(|i| state.visible_pos(i));
    let last = len - 1;
    let target_pos = match key {
        Key::Up => Some(cur_pos.map_or(0, |p| p.saturating_sub(1))),
        Key::Down => Some(cur_pos.map_or(0, |p| p.saturating_add(1).min(last))),
        Key::Home => Some(0),
        Key::End => Some(last),
        Key::Right => {
            let (Some(i), Some(p)) = (cur_idx, cur_pos) else {
                return false;
            };
            let it = &items[i];
            if !it.has_children {
                return false;
            }
            if !state.is_expanded(it.id) {
                state.set_expanded(it.id, true);
                state.sync(items);
                return true;
            }
            let next = p.saturating_add(1);
            match state.cache.visible.get(next) {
                Some(&ni) if state.cache.parent[ni] == Some(i) => Some(next),
                _ => return false,
            }
        }
        Key::Left => {
            let (Some(i), Some(_)) = (cur_idx, cur_pos) else {
                return false;
            };
            let it = &items[i];
            if it.has_children && state.is_expanded(it.id) {
                state.set_expanded(it.id, false);
                state.sync(items);
                return true;
            }
            match state.cache.parent[i].and_then(|pi| state.visible_pos(pi)) {
                Some(pp) => Some(pp),
                None => return false,
            }
        }
        Key::Enter | Key::Space => {
            let Some(i) = cur_idx else {
                return false;
            };
            if ctrl && key == Key::Space {
                let id = items[i].id;
                if !state.selected.remove(&id) {
                    state.selected.insert(id);
                }
                state.anchor = Some(id);
                return true;
            }
            if items[i].has_children {
                state.toggle_expanded(items[i].id);
                state.sync(items);
                return true;
            }
            return false;
        }
        _ => None,
    };
    let Some(tp) = target_pos else {
        return false;
    };
    let target_id = items[state.cache.visible[tp]].id;
    if state.cursor == Some(target_id) && !shift {
        return false;
    }
    state.cursor = Some(target_id);
    if shift {
        state.select_range(items, tp);
    } else if !ctrl {
        state.selected.clear();
        state.selected.insert(target_id);
        state.anchor = Some(target_id);
    }
    true
}

/// Scrolls the tree so the cursor row lies inside the viewport.
fn scroll_cursor_into_view(
    ui: &mut UiContext,
    state: &VirtualTreeState,
    tree_id: WidgetId,
    id_label: &str,
    rh: f32,
) {
    let Some(pos) = state
        .cursor
        .and_then(|c| state.cache.index_of.get(&c).copied())
        .and_then(|i| state.visible_pos(i))
    else {
        return;
    };
    let Some(view_h) = ui
        .prev_rects
        .get(&tree_id)
        .map(|r| r.h)
        .filter(|h| *h > 1.0)
    else {
        return;
    };
    let top = pos as f32 * rh;
    let bottom = top + rh;
    let off = ui.scroll_offset(id_label);
    if top < off {
        ui.scroll_to(id_label, top);
    } else if bottom > off + view_h {
        ui.scroll_to(id_label, bottom - view_h);
    }
}

#[cfg(test)]
mod tests {
    use super::{VirtualTree, VirtualTreeItem, VirtualTreeState};
    use crate::ui::context::UiContext;
    use crate::ui::draw::Role;
    use crate::ui::types::{Key, Modifiers, PointerButton};

    /// 1000 roots, each with 99 leaf children: 100k nodes.
    fn big_items(names: &[String]) -> Vec<VirtualTreeItem<'_>> {
        let mut out = Vec::with_capacity(100_000);
        for r in 0..1000u64 {
            out.push(VirtualTreeItem::new(r * 100, 0, &names[0], true));
            for c in 1..100u64 {
                out.push(VirtualTreeItem::new(r * 100 + c, 1, &names[1], false));
            }
        }
        out
    }

    fn frame(ui: &mut UiContext, items: &[VirtualTreeItem<'_>], st: &mut VirtualTreeState) {
        ui.begin_frame(400.0, 300.0, 1.0);
        VirtualTree::new("big_tree", items, st).show(ui).h(260.0);
        ui.end_frame();
    }

    fn tree_rows(ui: &UiContext) -> usize {
        ui.semantics()
            .iter()
            .filter(|n| n.role == Role::TreeItem)
            .count()
    }

    #[test]
    fn virtual_tree_100k_renders_only_a_window_and_collapse_hides_descendants() {
        let names = [String::from("Folder"), String::from("File")];
        let items = big_items(&names);
        assert_eq!(items.len(), 100_000);
        let mut st = VirtualTreeState::new();
        st.expand_all(&items);
        let mut ui = UiContext::new();
        frame(&mut ui, &items, &mut st);
        frame(&mut ui, &items, &mut st);
        assert_eq!(st.visible_len(), 100_000);
        let rows = tree_rows(&ui);
        assert!(rows > 0 && rows < 30, "rows={rows}");

        st.set_expanded(0, false);
        frame(&mut ui, &items, &mut st);
        assert_eq!(st.visible_len(), 100_000 - 99);
        assert_eq!(
            st.visible_rows()[1],
            100,
            "second root follows the collapsed first"
        );

        st.collapse_all();
        frame(&mut ui, &items, &mut st);
        assert_eq!(st.visible_len(), 1000);

        // Scrolling deep keeps the emitted window small.
        st.expand_all(&items);
        frame(&mut ui, &items, &mut st);
        ui.scroll_to("big_tree", 26.0 * 50_000.0);
        frame(&mut ui, &items, &mut st);
        let rows = tree_rows(&ui);
        assert!(rows > 0 && rows < 30, "rows after scroll={rows}");
        assert!(ui.semantics().iter().any(|n| n.role == Role::Tree));
    }

    #[test]
    fn virtual_tree_keyboard_navigation_and_multi_select() {
        let names = [String::from("Folder"), String::from("File")];
        let items = big_items(&names);
        let mut st = VirtualTreeState::new();
        let mut ui = UiContext::new();
        frame(&mut ui, &items, &mut st);
        frame(&mut ui, &items, &mut st);

        // Click the first row to select and focus it.
        let first = ui
            .semantics()
            .iter()
            .find(|n| n.role == Role::TreeItem)
            .expect("first row")
            .bounds;
        ui.on_pointer_move(first.x + first.w * 0.6, first.y + first.h * 0.5);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        frame(&mut ui, &items, &mut st);
        assert_eq!(st.cursor(), Some(0));
        assert!(st.is_selected(0));

        let key = |ui: &mut UiContext, st: &mut VirtualTreeState, k: Key, m: Modifiers| {
            ui.on_key_down(k, m);
            frame(ui, &items, st);
        };
        let none = Modifiers::default();

        key(&mut ui, &mut st, Key::Down, none);
        assert_eq!(st.cursor(), Some(100));
        key(&mut ui, &mut st, Key::Up, none);
        assert_eq!(st.cursor(), Some(0));

        // Right expands, Right again moves to the first child.
        key(&mut ui, &mut st, Key::Right, none);
        assert!(st.is_expanded(0));
        assert_eq!(st.visible_len(), 1000 + 99);
        key(&mut ui, &mut st, Key::Right, none);
        assert_eq!(st.cursor(), Some(1));

        // Shift+Down extends the selection from the anchor.
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        key(&mut ui, &mut st, Key::Down, shift);
        key(&mut ui, &mut st, Key::Down, shift);
        assert_eq!(st.cursor(), Some(3));
        assert_eq!(st.selected().len(), 3);

        // Left on a leaf moves to its parent, Left again collapses it.
        key(&mut ui, &mut st, Key::Left, none);
        assert_eq!(st.cursor(), Some(0));
        key(&mut ui, &mut st, Key::Left, none);
        assert!(!st.is_expanded(0));
        assert_eq!(st.visible_len(), 1000);

        // End jumps to the last root and scrolls it into view.
        key(&mut ui, &mut st, Key::End, none);
        assert_eq!(st.cursor(), Some(999 * 100));
        frame(&mut ui, &items, &mut st);
        assert!(ui.scroll_offset("big_tree") > 1000.0);
        assert!(ui
            .semantics()
            .iter()
            .any(|n| n.role == Role::TreeItem && n.id == ui.focused_id().expect("focus")));
        key(&mut ui, &mut st, Key::Home, none);
        assert_eq!(st.cursor(), Some(0));
        assert_eq!(st.selected().len(), 1);
    }

    #[test]
    fn virtual_tree_ctrl_click_toggles_and_chevron_click_expands() {
        let names = [String::from("Folder"), String::from("File")];
        let items = big_items(&names);
        let mut st = VirtualTreeState::new();
        let mut ui = UiContext::new();
        frame(&mut ui, &items, &mut st);
        frame(&mut ui, &items, &mut st);

        let rows: Vec<_> = ui
            .semantics()
            .iter()
            .filter(|n| n.role == Role::TreeItem)
            .map(|n| n.bounds)
            .collect();
        let click = |ui: &mut UiContext, x: f32, y: f32| {
            ui.on_pointer_move(x, y);
            ui.on_pointer_down(PointerButton::Left);
            ui.on_pointer_up(PointerButton::Left);
        };
        click(&mut ui, rows[0].x + rows[0].w * 0.6, rows[0].y + 4.0);
        frame(&mut ui, &items, &mut st);
        ui.on_key_down(
            Key::Char('x'),
            Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
        );
        click(&mut ui, rows[2].x + rows[2].w * 0.6, rows[2].y + 4.0);
        frame(&mut ui, &items, &mut st);
        assert!(st.is_selected(0) && st.is_selected(200));
        assert_eq!(st.selected().len(), 2);

        // Chevron sits at the left padding edge of the row.
        let chev = ui
            .semantics()
            .iter()
            .find(|n| n.label == "__vt_chev__")
            .expect("chevron")
            .bounds;
        click(&mut ui, chev.x + chev.w * 0.5, chev.y + chev.h * 0.5);
        frame(&mut ui, &items, &mut st);
        assert!(st.is_expanded(0));
    }

    #[test]
    fn virtual_tree_detects_structure_edits_in_a_reused_vec() {
        let mut ui = UiContext::new();
        let mut state = VirtualTreeState::new();
        state.set_expanded(1, false);
        let mut items = vec![
            VirtualTreeItem::new(1, 0, "a", true),
            VirtualTreeItem::new(2, 1, "a/x", false),
            VirtualTreeItem::new(3, 0, "b", false),
        ];
        let frame =
            |ui: &mut UiContext, items: &[VirtualTreeItem<'_>], st: &mut VirtualTreeState| {
                ui.begin_frame(300.0, 200.0, 1.0);
                let _ = VirtualTree::new("vt", items, st).show(ui);
                ui.end_frame();
            };
        frame(&mut ui, &items, &mut state);
        assert_eq!(state.visible_len(), 2);
        // Same allocation and length, but node 2 is re-parented to the root.
        items[1].depth = 0;
        frame(&mut ui, &items, &mut state);
        assert_eq!(state.visible_len(), 3);
    }
}
