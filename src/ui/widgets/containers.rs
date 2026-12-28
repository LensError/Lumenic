use super::*;
use crate::ui::context::{BoxStyle, Widget};

/// Visual styling overrides for [`Tabs`] and [`SegmentedControl`].
///
/// Any field left as `None` inherits from the active [`Theme`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TabsStyle {
    /// Background color for the active tab or segment.
    pub active_bg: Option<Color>,
    /// Background color for inactive tabs or segments.
    pub inactive_bg: Option<Color>,
    /// Hover background color for tab or segment buttons.
    pub hover_bg: Option<Color>,
    /// Text foreground color for the active tab or segment.
    pub active_fg: Option<Color>,
    /// Text foreground color for inactive tabs or segments.
    pub inactive_fg: Option<Color>,
    /// Bottom indicator underline color on the active tab (regular [`Tabs`]).
    pub indicator_color: Option<Color>,
    /// Bottom indicator thickness in logical points on the active tab (defaults to `2.0`).
    pub indicator_height: Option<f32>,
    /// `[horizontal, vertical]` inner padding in logical points for each tab button.
    pub tab_padding: Option<[f32; 2]>,
    /// Corner radius in logical points for each tab button.
    pub tab_radius: Option<f32>,
    /// Foreground color for the close button icon on closable tabs.
    pub close_fg: Option<Color>,
    /// Hover background color for the close button on closable tabs.
    pub close_hover_bg: Option<Color>,
    /// Background color for the outer tab bar or segmented pill container.
    pub bar_bg: Option<Color>,
    /// Border `(width, color)` for the tab bar (bottom border on [`Tabs`], full border on [`SegmentedControl`]).
    pub bar_border: Option<(f32, Color)>,
}

impl TabsStyle {
    /// Creates an empty [`TabsStyle`] inheriting all values from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the active tab or segment background color.
    pub fn active_bg(mut self, color: Color) -> Self {
        self.active_bg = Some(color);
        self
    }

    /// Overrides the inactive tab or segment background color.
    pub fn inactive_bg(mut self, color: Color) -> Self {
        self.inactive_bg = Some(color);
        self
    }

    /// Overrides the hover background color for tab buttons.
    pub fn hover_bg(mut self, color: Color) -> Self {
        self.hover_bg = Some(color);
        self
    }

    /// Overrides the active tab or segment text color.
    pub fn active_fg(mut self, color: Color) -> Self {
        self.active_fg = Some(color);
        self
    }

    /// Overrides the inactive tab or segment text color.
    pub fn inactive_fg(mut self, color: Color) -> Self {
        self.inactive_fg = Some(color);
        self
    }

    /// Overrides the active tab bottom indicator color.
    pub fn indicator_color(mut self, color: Color) -> Self {
        self.indicator_color = Some(color);
        self
    }

    /// Overrides the active tab bottom indicator thickness in logical points.
    pub fn indicator_height(mut self, height: f32) -> Self {
        self.indicator_height = Some(height.max(0.0));
        self
    }

    /// Overrides `[horizontal, vertical]` padding in logical points for each tab button.
    pub fn tab_padding(mut self, px: f32, py: f32) -> Self {
        self.tab_padding = Some([px.max(0.0), py.max(0.0)]);
        self
    }

    /// Overrides the corner radius in logical points for each tab button.
    pub fn tab_radius(mut self, radius: f32) -> Self {
        self.tab_radius = Some(radius.max(0.0));
        self
    }

    /// Overrides the close icon color on closable tabs.
    pub fn close_fg(mut self, color: Color) -> Self {
        self.close_fg = Some(color);
        self
    }

    /// Overrides the close button hover background on closable tabs.
    pub fn close_hover_bg(mut self, color: Color) -> Self {
        self.close_hover_bg = Some(color);
        self
    }

    /// Overrides the outer tab bar background color.
    pub fn bar_bg(mut self, color: Color) -> Self {
        self.bar_bg = Some(color);
        self
    }

    /// Overrides the outer tab bar border `(width, color)`.
    pub fn bar_border(mut self, width: f32, color: Color) -> Self {
        self.bar_border = Some((width.max(0.0), color));
        self
    }
}

/// Interactive response returned by [`Tabs::show`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TabResponse {
    /// `true` if the selected tab index changed on this frame.
    pub changed: bool,
    /// Index of the tab whose close button was clicked on this frame, if any.
    pub closed: Option<usize>,
}

/// Configure-before-build horizontal tab bar widget with keyboard navigation and optional close buttons.
pub struct Tabs<'a> {
    id_label: &'a str,
    selected: &'a mut usize,
    labels: &'a [&'a str],
    closable: bool,
    style: TabsStyle,
    enabled: bool,
}

impl<'a> Tabs<'a> {
    /// Creates a tab bar bound to `selected` over `labels`.
    pub fn new(id_label: &'a str, selected: &'a mut usize, labels: &'a [&'a str]) -> Self {
        Self {
            id_label,
            selected,
            labels,
            closable: false,
            style: TabsStyle::default(),
            enabled: true,
        }
    }

    /// Enables or disables per-tab close buttons (defaults to `false`).
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Applies a [`TabsStyle`] override bundle.
    pub fn style(mut self, style: TabsStyle) -> Self {
        self.style = style;
        self
    }

    /// Overrides the active tab background color.
    pub fn active_bg(mut self, color: Color) -> Self {
        self.style.active_bg = Some(color);
        self
    }

    /// Overrides the inactive tab background color.
    pub fn inactive_bg(mut self, color: Color) -> Self {
        self.style.inactive_bg = Some(color);
        self
    }

    /// Overrides the active tab bottom indicator color.
    pub fn indicator_color(mut self, color: Color) -> Self {
        self.style.indicator_color = Some(color);
        self
    }

    /// Sets whether this tab bar is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this tab bar into `ui` and returns its [`TabResponse`].
    pub fn show(self, ui: &mut UiContext) -> TabResponse {
        let mut closed = None;
        let b = ui.tabs_impl(
            self.id_label,
            self.selected,
            self.labels,
            false,
            self.closable.then_some(&mut closed),
            &self.style,
        );
        let b = if !self.enabled { b.enabled(false) } else { b };
        TabResponse {
            changed: b.changed(),
            closed: if self.enabled { closed } else { None },
        }
    }
}

impl Widget for Tabs<'_> {
    type Response<'u> = TabResponse;

    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        Tabs::show(self, ui)
    }
}

/// Configure-before-build pill-style segmented control switcher with keyboard navigation.
pub struct SegmentedControl<'a> {
    id_label: &'a str,
    selected: &'a mut usize,
    labels: &'a [&'a str],
    style: TabsStyle,
    enabled: bool,
}

impl<'a> SegmentedControl<'a> {
    /// Creates a segmented control bound to `selected` over `labels`.
    pub fn new(id_label: &'a str, selected: &'a mut usize, labels: &'a [&'a str]) -> Self {
        Self {
            id_label,
            selected,
            labels,
            style: TabsStyle::default(),
            enabled: true,
        }
    }

    /// Applies a [`TabsStyle`] override bundle.
    pub fn style(mut self, style: TabsStyle) -> Self {
        self.style = style;
        self
    }

    /// Overrides the active segment background color.
    pub fn active_bg(mut self, color: Color) -> Self {
        self.style.active_bg = Some(color);
        self
    }

    /// Overrides the inactive segment background color.
    pub fn inactive_bg(mut self, color: Color) -> Self {
        self.style.inactive_bg = Some(color);
        self
    }

    /// Overrides the active segment foreground text color.
    pub fn active_fg(mut self, color: Color) -> Self {
        self.style.active_fg = Some(color);
        self
    }

    /// Overrides the inactive segment foreground text color.
    pub fn inactive_fg(mut self, color: Color) -> Self {
        self.style.inactive_fg = Some(color);
        self
    }

    /// Sets whether this segmented control is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this segmented control into `ui` and returns its [`StyleBuilder`].
    pub fn show<'u>(self, ui: &'u mut UiContext) -> StyleBuilder<'u> {
        let b = ui.tabs_impl(
            self.id_label,
            self.selected,
            self.labels,
            true,
            None,
            &self.style,
        );
        if !self.enabled {
            b.enabled(false)
        } else {
            b
        }
    }
}

impl Widget for SegmentedControl<'_> {
    type Response<'u> = StyleBuilder<'u>;

    fn show<'u>(self, ui: &'u mut UiContext) -> Self::Response<'u> {
        SegmentedControl::show(self, ui)
    }
}

/// Visual styling overrides for [`CollapsingHeader`], [`Accordion`],
/// [`UiContext::collapsing_header_styled`], and [`UiContext::accordion_styled`].
///
/// Any field left as `None` inherits from the active [`Theme`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CollapsingStyle {
    /// Header button background color (defaults to `theme.surface_alt`).
    pub header_bg: Option<Color>,
    /// Header button hover background color (defaults to `theme.border`).
    pub header_hover_bg: Option<Color>,
    /// Header label text color (defaults to `theme.text`).
    pub header_fg: Option<Color>,
    /// Expand/collapse chevron icon color (defaults to `theme.text_muted`).
    pub chevron_color: Option<Color>,
    /// Header button `[horizontal, vertical]` padding in logical points (defaults to `[10.0, 7.0]`).
    pub header_padding: Option<[f32; 2]>,
    /// Left indentation of the expanded body container in logical points (defaults to `12.0`).
    pub body_indent: Option<f32>,
    /// Optional [`BoxStyle`] overrides applied to the outer section card container.
    pub card_style: Option<BoxStyle>,
}

impl CollapsingStyle {
    /// Creates an empty [`CollapsingStyle`] inheriting all values from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the header button background color.
    pub fn header_bg(mut self, color: Color) -> Self {
        self.header_bg = Some(color);
        self
    }

    /// Overrides the header button hover background color.
    pub fn header_hover_bg(mut self, color: Color) -> Self {
        self.header_hover_bg = Some(color);
        self
    }

    /// Overrides the header label text color.
    pub fn header_fg(mut self, color: Color) -> Self {
        self.header_fg = Some(color);
        self
    }

    /// Overrides the chevron indicator icon color.
    pub fn chevron_color(mut self, color: Color) -> Self {
        self.chevron_color = Some(color);
        self
    }

    /// Overrides `[horizontal, vertical]` padding in logical points for the header button.
    pub fn header_padding(mut self, px: f32, py: f32) -> Self {
        self.header_padding = Some([px.max(0.0), py.max(0.0)]);
        self
    }

    /// Overrides the expanded body left indentation in logical points.
    pub fn body_indent(mut self, indent: f32) -> Self {
        self.body_indent = Some(indent.max(0.0));
        self
    }

    /// Applies [`BoxStyle`] overrides to the outer section card container.
    pub fn card_style(mut self, style: BoxStyle) -> Self {
        self.card_style = Some(style);
        self
    }
}

/// Configure-before-build collapsible section header with chevron indicator and child body.
pub struct CollapsingHeader<'a> {
    id: &'a str,
    label: &'a str,
    open: &'a mut bool,
    style: CollapsingStyle,
    enabled: bool,
}

impl<'a> CollapsingHeader<'a> {
    /// Creates a collapsible header identified by `id`, displaying `label`, and bound to `open`.
    pub fn new(id: &'a str, label: &'a str, open: &'a mut bool) -> Self {
        Self {
            id,
            label,
            open,
            style: CollapsingStyle::default(),
            enabled: true,
        }
    }

    /// Applies a [`CollapsingStyle`] override bundle.
    pub fn style(mut self, style: CollapsingStyle) -> Self {
        self.style = style;
        self
    }

    /// Overrides the header button background color.
    pub fn header_bg(mut self, color: Color) -> Self {
        self.style.header_bg = Some(color);
        self
    }

    /// Overrides the chevron indicator icon color.
    pub fn chevron_color(mut self, color: Color) -> Self {
        self.style.chevron_color = Some(color);
        self
    }

    /// Sets whether this collapsible header is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this collapsible header and (when open) invokes `body`.
    pub fn show<'u, F: FnOnce(&mut UiContext)>(
        self,
        ui: &'u mut UiContext,
        body: F,
    ) -> StyleBuilder<'u> {
        let b = ui.collapsing_header_inner(self.id, self.label, self.open, true, &self.style, body);
        if !self.enabled {
            b.enabled(false)
        } else {
            b
        }
    }
}

/// Configure-before-build exclusive single-open accordion stack.
pub struct Accordion<'a> {
    id_label: &'a str,
    open_idx: &'a mut Option<usize>,
    headers: &'a [&'a str],
    style: CollapsingStyle,
    gap: f32,
    enabled: bool,
}

impl<'a> Accordion<'a> {
    /// Creates an accordion bound to `open_idx` over `headers`.
    pub fn new(id_label: &'a str, open_idx: &'a mut Option<usize>, headers: &'a [&'a str]) -> Self {
        Self {
            id_label,
            open_idx,
            headers,
            style: CollapsingStyle::default(),
            gap: 6.0,
            enabled: true,
        }
    }

    /// Applies a [`CollapsingStyle`] override bundle to every section.
    pub fn style(mut self, style: CollapsingStyle) -> Self {
        self.style = style;
        self
    }

    /// Overrides the header button background color for every section.
    pub fn header_bg(mut self, color: Color) -> Self {
        self.style.header_bg = Some(color);
        self
    }

    /// Overrides the chevron icon color for every section.
    pub fn chevron_color(mut self, color: Color) -> Self {
        self.style.chevron_color = Some(color);
        self
    }

    /// Sets the vertical gap between accordion sections in logical points (defaults to `6.0`).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Sets whether this accordion is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this accordion into `ui`, invoking `body_fn(ui, index)` for the open section.
    pub fn show<'u>(
        self,
        ui: &'u mut UiContext,
        body_fn: impl FnMut(&mut UiContext, usize),
    ) -> StyleBuilder<'u> {
        let b = ui
            .accordion_styled(
                self.id_label,
                self.open_idx,
                self.headers,
                &self.style,
                body_fn,
            )
            .gap(self.gap);
        if !self.enabled {
            b.enabled(false)
        } else {
            b
        }
    }
}

/// Visual styling overrides for [`TreeNode`] and [`UiContext::tree_node_styled`].
///
/// Any field left as `None` inherits from the active [`Theme`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeStyle {
    /// Per-level indentation width in logical points (defaults to `16.0`).
    pub indent_px: Option<f32>,
    /// Row background color when selected (defaults to translucent `theme.primary`).
    pub selected_bg: Option<Color>,
    /// Row hover background color (defaults to `theme.surface_alt`).
    pub hover_bg: Option<Color>,
    /// Expand/collapse chevron icon color (defaults to `theme.text_muted`).
    pub chevron_color: Option<Color>,
    /// Row `[horizontal, vertical]` padding in logical points (defaults to `[8.0, 5.0]`).
    pub row_padding: Option<[f32; 2]>,
    /// Row label text color when unselected (defaults to `theme.text`).
    pub fg: Option<Color>,
    /// Row label text color when selected (defaults to `fg` / `theme.text`).
    pub selected_fg: Option<Color>,
    /// Row corner radius in logical points (defaults to `6.0`).
    pub row_radius: Option<f32>,
}

impl TreeStyle {
    /// Creates an empty [`TreeStyle`] inheriting all values from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the per-level indentation width in logical points.
    pub fn indent_px(mut self, px: f32) -> Self {
        self.indent_px = Some(px.max(0.0));
        self
    }

    /// Overrides the selected row background color.
    pub fn selected_bg(mut self, color: Color) -> Self {
        self.selected_bg = Some(color);
        self
    }

    /// Overrides the hovered row background color.
    pub fn hover_bg(mut self, color: Color) -> Self {
        self.hover_bg = Some(color);
        self
    }

    /// Overrides the chevron indicator icon color.
    pub fn chevron_color(mut self, color: Color) -> Self {
        self.chevron_color = Some(color);
        self
    }

    /// Overrides `[horizontal, vertical]` padding in logical points for the row.
    pub fn row_padding(mut self, px: f32, py: f32) -> Self {
        self.row_padding = Some([px.max(0.0), py.max(0.0)]);
        self
    }

    /// Overrides the unselected row label text color.
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Overrides the selected row label text color.
    pub fn selected_fg(mut self, color: Color) -> Self {
        self.selected_fg = Some(color);
        self
    }

    /// Overrides the row corner radius in logical points.
    pub fn row_radius(mut self, radius: f32) -> Self {
        self.row_radius = Some(radius.max(0.0));
        self
    }
}

/// Configure-before-build hierarchical tree node widget.
pub struct TreeNode<'a> {
    id: Option<&'a str>,
    label: &'a str,
    expanded: Option<&'a mut bool>,
    has_children: Option<bool>,
    selected: bool,
    indent: Option<usize>,
    style: TreeStyle,
    enabled: bool,
}

impl<'a> TreeNode<'a> {
    /// Creates a tree node displaying `label` (defaults to a leaf node unless [`Self::expanded`] is set).
    pub fn new(label: &'a str) -> Self {
        Self {
            id: None,
            label,
            expanded: None,
            has_children: None,
            selected: false,
            indent: None,
            style: TreeStyle::default(),
            enabled: true,
        }
    }

    /// Sets an explicit widget ID label distinct from the displayed text.
    pub fn id(mut self, id: &'a str) -> Self {
        self.id = Some(id);
        self
    }

    /// Binds expand/collapse state for a branch node and enables chevron toggling by default.
    pub fn expanded(mut self, open: &'a mut bool) -> Self {
        self.expanded = Some(open);
        self
    }

    /// Explicitly overrides whether this node renders an expand/collapse chevron.
    pub fn has_children(mut self, has_children: bool) -> Self {
        self.has_children = Some(has_children);
        self
    }

    /// Marks whether this tree node row is selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Overrides the nesting indentation level (defaults to the current `tree_view` depth).
    pub fn indent(mut self, depth: usize) -> Self {
        self.indent = Some(depth);
        self
    }

    /// Applies a [`TreeStyle`] override bundle.
    pub fn style(mut self, style: TreeStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets whether this tree node is interactive.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Emits this tree node into `ui` and invokes `body` when expanded.
    pub fn show<'u, F: FnOnce(&mut UiContext)>(
        self,
        ui: &'u mut UiContext,
        body: F,
    ) -> StyleBuilder<'u> {
        let id_label = self.id.unwrap_or(self.label);
        let has_children = self.has_children.unwrap_or(self.expanded.is_some());
        let b = ui.tree_node_inner(
            id_label,
            self.label,
            self.expanded,
            has_children,
            self.selected,
            self.indent,
            &self.style,
            body,
        );
        if !self.enabled {
            b.enabled(false)
        } else {
            b
        }
    }
}

/// Visual styling overrides for [`MenuBar`], [`UiContext::menu_bar_styled`],
/// [`UiContext::menu_bar_item_styled`], [`UiContext::menu_item_styled`],
/// [`UiContext::submenu_styled`], and [`UiContext::menu_separator_styled`].
#[derive(Clone, Debug, PartialEq)]
pub struct MenuStyle {
    /// Menu bar background color (defaults to `theme.surface`).
    pub bar_bg: Option<Color>,
    /// Menu bar bottom border `(width, color)` (defaults to `(1.0, theme.border)`).
    pub bar_border: Option<(f32, Color)>,
    /// Top-level dropdown popup width in logical points (defaults to `200.0`).
    pub popup_width: Option<f32>,
    /// Nested submenu popup width in logical points (defaults to `180.0`).
    pub submenu_width: Option<f32>,
    /// Popup menu background color (defaults to `theme.surface`).
    pub popup_bg: Option<Color>,
    /// Popup menu border `(width, color)` (defaults to `(1.0, theme.border)`).
    pub popup_border: Option<(f32, Color)>,
    /// Popup menu corner radius in logical points (defaults to `theme.radius`).
    pub popup_radius: Option<f32>,
    /// Popup menu inner padding in logical points (defaults to `6.0`).
    pub popup_padding: Option<f32>,
    /// Popup menu drop shadow `(blur_radius, color)`. `None` disables the shadow.
    pub popup_shadow: Option<(f32, Color)>,
    /// Menu bar trigger and item hover/open background color (defaults to `theme.surface_alt`).
    pub item_hover_bg: Option<Color>,
    /// Menu bar trigger and item label text color (defaults to `theme.text`).
    pub item_fg: Option<Color>,
    /// Keyboard shortcut hint text color (defaults to `theme.text_muted`).
    pub shortcut_fg: Option<Color>,
    /// Submenu chevron indicator icon color (defaults to `theme.text_muted`).
    pub chevron_color: Option<Color>,
    /// Menu separator line color (defaults to `theme.border`).
    pub separator_color: Option<Color>,
}

impl Default for MenuStyle {
    fn default() -> Self {
        Self {
            bar_bg: None,
            bar_border: None,
            popup_width: None,
            submenu_width: None,
            popup_bg: None,
            popup_border: None,
            popup_radius: None,
            popup_padding: None,
            popup_shadow: Some((14.0, Color::rgba(0, 0, 0, 125))),
            item_hover_bg: None,
            item_fg: None,
            shortcut_fg: None,
            chevron_color: None,
            separator_color: None,
        }
    }
}

impl MenuStyle {
    /// Creates a default [`MenuStyle`] inheriting colors and radius from the active [`Theme`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the menu bar background color.
    pub fn bar_bg(mut self, color: Color) -> Self {
        self.bar_bg = Some(color);
        self
    }

    /// Overrides the menu bar bottom border `(width, color)`.
    pub fn bar_border(mut self, width: f32, color: Color) -> Self {
        self.bar_border = Some((width.max(0.0), color));
        self
    }

    /// Overrides the top-level dropdown popup width in logical points.
    pub fn popup_width(mut self, width: f32) -> Self {
        self.popup_width = Some(width.max(60.0));
        self
    }

    /// Overrides the nested submenu popup width in logical points.
    pub fn submenu_width(mut self, width: f32) -> Self {
        self.submenu_width = Some(width.max(60.0));
        self
    }

    /// Overrides the popup menu background color.
    pub fn popup_bg(mut self, color: Color) -> Self {
        self.popup_bg = Some(color);
        self
    }

    /// Overrides the popup menu border `(width, color)`.
    pub fn popup_border(mut self, width: f32, color: Color) -> Self {
        self.popup_border = Some((width.max(0.0), color));
        self
    }

    /// Overrides the popup menu corner radius in logical points.
    pub fn popup_radius(mut self, radius: f32) -> Self {
        self.popup_radius = Some(radius.max(0.0));
        self
    }

    /// Overrides the popup menu inner padding in logical points.
    pub fn popup_padding(mut self, padding: f32) -> Self {
        self.popup_padding = Some(padding.max(0.0));
        self
    }

    /// Overrides the popup menu drop shadow `(blur_radius, color)`.
    pub fn popup_shadow(mut self, blur: f32, color: Color) -> Self {
        self.popup_shadow = Some((blur.max(0.0), color));
        self
    }

    /// Disables the popup menu drop shadow.
    pub fn no_shadow(mut self) -> Self {
        self.popup_shadow = None;
        self
    }

    /// Overrides the hover/open background color for menu triggers and items.
    pub fn item_hover_bg(mut self, color: Color) -> Self {
        self.item_hover_bg = Some(color);
        self
    }

    /// Overrides the foreground text color for menu triggers and items.
    pub fn item_fg(mut self, color: Color) -> Self {
        self.item_fg = Some(color);
        self
    }

    /// Overrides the shortcut hint text color.
    pub fn shortcut_fg(mut self, color: Color) -> Self {
        self.shortcut_fg = Some(color);
        self
    }

    /// Overrides the submenu chevron indicator icon color.
    pub fn chevron_color(mut self, color: Color) -> Self {
        self.chevron_color = Some(color);
        self
    }

    /// Overrides the menu separator line color.
    pub fn separator_color(mut self, color: Color) -> Self {
        self.separator_color = Some(color);
        self
    }
}

/// Configure-before-build desktop menu bar that threads a shared [`MenuStyle`] through all
/// top-level menus, items, submenus, and separators via [`MenuBarScope`] and [`MenuScope`].
pub struct MenuBar<'a> {
    id_label: &'a str,
    style: MenuStyle,
}

impl<'a> MenuBar<'a> {
    /// Creates a menu bar identified by `id_label`.
    pub fn new(id_label: &'a str) -> Self {
        Self {
            id_label,
            style: MenuStyle::default(),
        }
    }

    /// Applies visual style overrides to the bar and all nested menus and items.
    pub fn style(mut self, style: MenuStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits this menu bar into `ui`, invoking `f` with a [`MenuBarScope`] carrying its style.
    pub fn show<'u, F>(self, ui: &'u mut UiContext, f: F) -> StyleBuilder<'u>
    where
        F: FnOnce(&mut MenuBarScope<'_, '_>),
    {
        let style = self.style;
        ui.menu_bar_styled(self.id_label, &style, |ui| {
            let mut scope = MenuBarScope { ui, style: &style };
            f(&mut scope);
        })
    }
}

/// Scoped builder passed to [`MenuBar::show`] for emitting top-level menus with a shared [`MenuStyle`].
pub struct MenuBarScope<'u, 's> {
    ui: &'u mut UiContext,
    style: &'s MenuStyle,
}

impl<'u, 's> MenuBarScope<'u, 's> {
    /// Returns mutable access to the underlying [`UiContext`].
    pub fn ui(&mut self) -> &mut UiContext {
        self.ui
    }

    /// Returns the shared [`MenuStyle`] active for this menu bar.
    pub fn style(&self) -> &MenuStyle {
        self.style
    }

    /// Emits a top-level menu trigger and styled dropdown popup.
    pub fn menu<F>(&mut self, label: &str, f: F) -> StyleBuilder<'_>
    where
        F: FnOnce(&mut MenuScope<'_, '_>),
    {
        let style = self.style;
        self.ui.menu_bar_item_styled(label, style, |ui| {
            let mut scope = MenuScope { ui, style };
            f(&mut scope);
        })
    }
}

/// Scoped builder passed to [`MenuBarScope::menu`] and [`MenuScope::submenu`] for emitting
/// styled menu items, nested submenus, and separators without repeating `&MenuStyle`.
pub struct MenuScope<'u, 's> {
    ui: &'u mut UiContext,
    style: &'s MenuStyle,
}

impl<'u, 's> MenuScope<'u, 's> {
    /// Returns mutable access to the underlying [`UiContext`].
    pub fn ui(&mut self) -> &mut UiContext {
        self.ui
    }

    /// Returns the shared [`MenuStyle`] active for this menu popup.
    pub fn style(&self) -> &MenuStyle {
        self.style
    }

    /// Emits a styled menu action row. Returns `true` when clicked/activated.
    pub fn item(&mut self, label: &str, shortcut: Option<&str>) -> bool {
        self.ui.menu_item_styled(label, shortcut, self.style)
    }

    /// Emits a styled nested submenu row.
    pub fn submenu<F>(&mut self, label: &str, f: F)
    where
        F: FnOnce(&mut MenuScope<'_, '_>),
    {
        let style = self.style;
        self.ui.submenu_styled(label, style, |ui| {
            let mut scope = MenuScope { ui, style };
            f(&mut scope);
        });
    }

    /// Emits a themed horizontal menu separator line.
    pub fn separator(&mut self) -> StyleBuilder<'_> {
        self.ui.menu_separator_styled(self.style)
    }
}

/// Configure-before-build global overlay modal dialog.
pub struct Modal<'a> {
    id_label: &'a str,
    open: &'a mut bool,
    backdrop_color: Option<Color>,
    dismiss_on_backdrop: bool,
    dismiss_on_escape: bool,
    trap_focus: bool,
    card_style: Option<BoxStyle>,
}

impl<'a> Modal<'a> {
    /// Creates a modal dialog identified by `id_label` and bound to `open`.
    pub fn new(id_label: &'a str, open: &'a mut bool) -> Self {
        Self {
            id_label,
            open,
            backdrop_color: None,
            dismiss_on_backdrop: true,
            dismiss_on_escape: true,
            trap_focus: true,
            card_style: None,
        }
    }

    /// Overrides the full-viewport backdrop scrim color (defaults to `Color::rgba(0, 0, 0, 145)`).
    pub fn backdrop_color(mut self, color: Color) -> Self {
        self.backdrop_color = Some(color);
        self
    }

    /// Controls whether clicking the backdrop closes the modal (defaults to `true`).
    pub fn dismiss_on_backdrop(mut self, dismiss: bool) -> Self {
        self.dismiss_on_backdrop = dismiss;
        self
    }

    /// Controls whether pressing `Escape` closes the modal (defaults to `true`).
    pub fn dismiss_on_escape(mut self, dismiss: bool) -> Self {
        self.dismiss_on_escape = dismiss;
        self
    }

    /// Controls whether keyboard Tab focus stays trapped inside the modal (defaults to `true`).
    pub fn trap_focus(mut self, trap: bool) -> Self {
        self.trap_focus = trap;
        self
    }

    /// Applies [`BoxStyle`] overrides to the modal card container.
    pub fn card_style(mut self, style: BoxStyle) -> Self {
        self.card_style = Some(style);
        self
    }

    /// Emits this modal overlay into `ui` and returns a [`StyleBuilder`] targeting the modal card.
    pub fn show<'u, F: FnOnce(&mut UiContext)>(
        self,
        ui: &'u mut UiContext,
        content: F,
    ) -> StyleBuilder<'u> {
        let modal_id = ui.ids.id(self.id_label);
        ui.ids.push_u64(modal_id.0);
        let backdrop_id = ui.ids.id("__modal_backdrop__");
        let card_id = ui.ids.id("__modal_card__");
        ui.ids.pop_id();
        let dismissed = self.dismiss_on_escape
            && (ui.overlay_should_dismiss(card_id) || ui.overlay_should_dismiss(modal_id));
        if !*self.open || dismissed {
            if dismissed {
                *self.open = false;
            }
            let mut dummy =
                LayoutNode::new_leaf(modal_id, Role::Modal, String::from(self.id_label));
            dummy.kind = AxisKind::Col;
            dummy.enabled = false;
            dummy.is_overlay = true;
            let dummy_idx = ui.alloc_node(dummy, false);
            return StyleBuilder {
                ui,
                node_idx: dummy_idx,
                changed: false,
            };
        }

        ui.ids.push_u64(modal_id.0);
        let _ = ui.ids.register_interactive(backdrop_id);
        let backdrop_clicked = ui.clicked_id == Some(backdrop_id);
        let backdrop_dismiss = self.dismiss_on_backdrop && backdrop_clicked;

        let prev_card_rect = ui.prev_rects.get(&card_id).copied();
        let scroll_dy = ui.frame_scroll_delta[1];
        let pointer_in_card = ui.active_scroll_y_id == Some(card_id)
            || (ui.active_scroll_y_id.is_none()
                && ui
                    .pointer_pos
                    .zip(prev_card_rect)
                    .is_some_and(|([px, py], r)| r.contains(px, py)));
        let scroll_state = ui.scroll_states.entry(card_id).or_default();
        if pointer_in_card && scroll_dy != 0.0 {
            scroll_state.target_y =
                (scroll_state.target_y - scroll_dy * 32.0).clamp(0.0, scroll_state.max_y);
            scroll_state.spring.target = scroll_state.target_y;
        }
        let offset_y = scroll_state.spring.value;

        let surface = ui.theme.surface;
        let border = ui.theme.border;
        let radius = ui.theme.radius;
        let backdrop_bg = self.backdrop_color.unwrap_or(Color::rgba(0, 0, 0, 145));
        let card_style = self.card_style;
        let id_label = self.id_label;

        let top_y = if ui.has_csd_titlebar {
            ui.csd_titlebar_height.max(40.0)
        } else {
            0.0
        };
        let vw = ui.viewport_w;
        let avail_h = (ui.viewport_h - top_y).max(0.0);
        let modal_w = (vw - 32.0).clamp(160.0, 440.0);
        let mut card_node_idx = 0usize;

        if !backdrop_dismiss {
            ui.register_overlay(OverlayEntry {
                id: card_id,
                kind: OverlayKind::Modal,
                bounds: prev_card_rect.unwrap_or(Rect::ZERO),
                trigger_rect: Rect::ZERO,
                trap_focus: self.trap_focus,
                dismiss_on_outside_click: false,
                dismiss_on_escape: self.dismiss_on_escape,
            });
        }

        ui.overlay(|ui| {
            ui.zstack(|ui| {
                let mut backdrop = LayoutNode::new_leaf(
                    backdrop_id,
                    Role::Container,
                    String::from("ModalBackdrop"),
                );
                backdrop.style.grow = 1.0;
                backdrop.style.bg = Some(backdrop_bg);
                backdrop.hit_testable = true;
                backdrop.is_overlay = true;
                ui.alloc_node(backdrop, true);

                let card = ui.container_with_id(AxisKind::Col, id_label, card_id, content);
                card_node_idx = card.node_idx;
                let card_node = &mut card.ui.nodes[card.node_idx];
                card_node.role = Role::Modal;
                card_node.hit_testable = true;
                card_node.is_scroll = true;
                card_node.scroll_axis_y = true;
                card_node.scroll_offset_y = offset_y;
                let mut card = card
                    .p(20.0)
                    .gap(12.0)
                    .w(modal_w)
                    .bg(surface)
                    .bd(1.0, border)
                    .r(radius)
                    .shadow(18.0, Color::rgba(0, 0, 0, 140));
                if let Some(ref st) = card_style {
                    card = card.apply(st);
                }
                let _ = card;
            })
            .grow(1.0)
            .center();
        })
        .pos(0.0, top_y)
        .w(vw)
        .h(avail_h);

        ui.ids.pop_id();
        if backdrop_dismiss {
            *self.open = false;
        }
        StyleBuilder {
            ui,
            node_idx: card_node_idx,
            changed: false,
        }
    }
}

impl UiContext {
    /// Horizontal resizable split pane with a draggable 6px divider (`ratio` clamped to `0.1..=0.9`).
    ///
    /// For custom divider thickness, pixel minimum pane widths, or double-click reset ratio,
    /// configure via [`SplitPane::horizontal`].
    pub fn hsplit<L, R>(
        &mut self,
        id_label: &str,
        ratio: &mut f32,
        left: L,
        right: R,
    ) -> StyleBuilder<'_>
    where
        L: FnOnce(&mut UiContext),
        R: FnOnce(&mut UiContext),
    {
        SplitPane::horizontal(id_label, ratio).show(self, left, right)
    }

    /// Vertical resizable split pane with a draggable 6px divider (`ratio` clamped to `0.1..=0.9`).
    ///
    /// For custom divider thickness, pixel minimum pane heights, or double-click reset ratio,
    /// configure via [`SplitPane::vertical`].
    pub fn vsplit<T, B>(
        &mut self,
        id_label: &str,
        ratio: &mut f32,
        top: T,
        bottom: B,
    ) -> StyleBuilder<'_>
    where
        T: FnOnce(&mut UiContext),
        B: FnOnce(&mut UiContext),
    {
        SplitPane::vertical(id_label, ratio).show(self, top, bottom)
    }

    /// Settings row card with title, muted description, and right-aligned control closure.
    pub fn setting<F: FnOnce(&mut UiContext)>(
        &mut self,
        title: &str,
        desc: &str,
        f: F,
    ) -> StyleBuilder<'_> {
        let surface = self.theme.surface;
        let border = self.theme.border;
        let radius = self.theme.radius;
        let text_col = self.theme.text;
        let muted = self.theme.text_muted;

        self.row(|ui| {
            ui.col(|ui| {
                ui.txt(title).fg(text_col).sz(14.0);
                if !desc.is_empty() {
                    ui.txt(desc).fg(muted).sz(12.0).wrap();
                }
            })
            .grow(1.0)
            .gap(2.0);
            f(ui);
        })
        .p(12.0)
        .gap(12.0)
        .bg(surface)
        .bd(1.0, border)
        .r(radius)
    }

    /// Anchored popup context menu rendered in the deferred global `overlay` pass.
    ///
    /// Automatically clamps to the viewport so it never clips off the bottom/right edges,
    /// and dismisses cleanly on `Escape` or outside click.
    ///
    /// A button that toggles `open` cannot close its own menu with this variant: the press counts as
    /// an outside click, then the button's `clicked()` reopens it. Use
    /// [`UiContext::context_menu_anchored`] for trigger-owned menus.
    pub fn context_menu<F: FnOnce(&mut UiContext)>(
        &mut self,
        id_label: &str,
        open: &mut bool,
        anchor: [f32; 2],
        f: F,
    ) -> StyleBuilder<'_> {
        self.context_menu_anchored(id_label, open, anchor, Rect::ZERO, f)
    }

    /// [`UiContext::context_menu`] for a menu opened by a trigger widget.
    ///
    /// Presses inside `trigger` (typically `resp.prev_rect()` of the opening button) never count as
    /// outside clicks, so the trigger can toggle `open` itself: the first click opens the menu and
    /// the next click on the same trigger closes it. Presses elsewhere outside the menu still
    /// dismiss it, and `Escape` still dismisses it. An empty `trigger` (`Rect::ZERO`) excludes nothing.
    pub fn context_menu_anchored<F: FnOnce(&mut UiContext)>(
        &mut self,
        id_label: &str,
        open: &mut bool,
        anchor: [f32; 2],
        trigger: Rect,
        f: F,
    ) -> StyleBuilder<'_> {
        let menu_id = self.ids.id(id_label);
        let dismissed = self.overlay_should_dismiss(menu_id);
        if !*open || dismissed {
            if dismissed {
                *open = false;
            }
            let mut dummy = LayoutNode::new_leaf(menu_id, Role::Menu, String::from(id_label));
            dummy.kind = AxisKind::Col;
            dummy.enabled = false;
            dummy.is_overlay = true;
            let dummy_idx = self.alloc_node(dummy, false);
            return StyleBuilder {
                ui: self,
                node_idx: dummy_idx,
                changed: false,
            };
        }

        let prev_rect = self.prev_rects.get(&menu_id).copied();
        let clicked_outside = if let (Some([px, py]), Some(r)) = (self.just_pressed_pos, prev_rect)
        {
            !r.contains(px, py) && !trigger.contains(px, py)
        } else {
            false
        };

        let surface = self.theme.surface;
        let border = self.theme.border;
        let radius = self.theme.radius;

        if !clicked_outside {
            self.register_overlay(OverlayEntry {
                id: menu_id,
                kind: OverlayKind::Popup,
                bounds: prev_rect.unwrap_or(Rect::ZERO),
                trigger_rect: trigger,
                trap_focus: false,
                dismiss_on_outside_click: true,
                dismiss_on_escape: true,
            });
        }
        let builder = self.build_container_overlay_with_id(id_label, menu_id, f);
        let node_idx = builder.node_idx;
        builder.ui.nodes[node_idx].role = Role::Menu;
        builder.ui.nodes[node_idx].hit_testable = true;
        if clicked_outside {
            *open = false;
        }
        builder
            .pos(anchor[0], anchor[1])
            .clamp_viewport()
            .w(180.0)
            .p(6.0)
            .gap(4.0)
            .bg(surface)
            .bd(1.0, border)
            .r(radius)
            .shadow(14.0, Color::rgba(0, 0, 0, 125))
    }

    /// Global overlay modal dialog that dismisses cleanly on `Escape` or backdrop click.
    ///
    /// Returns a `StyleBuilder` targeting the modal card so callers can configure `.w()`, `.h()`,
    /// `.p()`, `.gap()`, `.bg()`, `.r()`, or `.pos(x, y)` directly. For custom backdrop color,
    /// focus trapping, or dismissal rules, configure via [`Modal`].
    pub fn modal<F: FnOnce(&mut UiContext)>(
        &mut self,
        id_label: &str,
        open: &mut bool,
        f: F,
    ) -> StyleBuilder<'_> {
        Modal::new(id_label, open).show(self, f)
    }

    /// Horizontal tab bar with Left/Right keyboard navigation and `Role::TabList` / `Role::Tab` semantics.
    pub fn tabs(
        &mut self,
        id_label: &str,
        selected: &mut usize,
        labels: &[&str],
    ) -> StyleBuilder<'_> {
        self.tabs_impl(
            id_label,
            selected,
            labels,
            false,
            None,
            &TabsStyle::default(),
        )
    }

    /// Closable horizontal tab bar that writes the index of any closed tab into `closed_out`.
    pub fn tabs_closable(
        &mut self,
        id_label: &str,
        selected: &mut usize,
        labels: &[&str],
        closed_out: &mut Option<usize>,
    ) -> StyleBuilder<'_> {
        self.tabs_impl(
            id_label,
            selected,
            labels,
            false,
            Some(closed_out),
            &TabsStyle::default(),
        )
    }

    /// Pill-style segmented control switcher with Left/Right keyboard navigation.
    pub fn segmented_control(
        &mut self,
        id_label: &str,
        selected: &mut usize,
        labels: &[&str],
    ) -> StyleBuilder<'_> {
        self.tabs_impl(
            id_label,
            selected,
            labels,
            true,
            None,
            &TabsStyle::default(),
        )
    }

    fn tabs_impl(
        &mut self,
        id_label: &str,
        selected: &mut usize,
        labels: &[&str],
        segmented: bool,
        mut closed_out: Option<&mut Option<usize>>,
        style: &TabsStyle,
    ) -> StyleBuilder<'_> {
        let group_id = self.ids.id(id_label);
        let disabled_prev = !self.is_scope_enabled() || self.prev_disabled_ids.contains(&group_id);
        let mut changed = false;

        self.ids.push_u64(group_id.0);
        let mut tab_ids = Vec::with_capacity(labels.len());
        for (i, &lbl) in labels.iter().enumerate() {
            self.ids.push_u64(i as u64);
            tab_ids.push(self.ids.id(lbl));
            self.ids.pop_id();
        }
        self.ids.pop_id();

        if !disabled_prev && !labels.is_empty() {
            if *selected >= labels.len() {
                *selected = labels.len() - 1;
            }
            let any_focused = self
                .focused_id
                .is_some_and(|fid| tab_ids.contains(&fid) || fid == group_id);
            if any_focused {
                match self.last_key_pressed {
                    Some(Key::Right) => {
                        let next = (*selected + 1) % labels.len();
                        if next != *selected {
                            *selected = next;
                            self.focused_id = Some(tab_ids[next]);
                            changed = true;
                        }
                    }
                    Some(Key::Left) => {
                        let next = if *selected == 0 {
                            labels.len() - 1
                        } else {
                            *selected - 1
                        };
                        if next != *selected {
                            *selected = next;
                            self.focused_id = Some(tab_ids[next]);
                            changed = true;
                        }
                    }
                    _ => {}
                }
            }
        }

        let primary = self.theme.primary;
        let on_primary = self.theme.on_primary;
        let surface_alt = self.theme.surface_alt;
        let border = self.theme.border;
        let text_col = self.theme.text;
        let muted = self.theme.text_muted;
        let radius = self.theme.radius;

        let active_bg = style
            .active_bg
            .unwrap_or(if segmented { primary } else { surface_alt });
        let inactive_bg = style.inactive_bg.unwrap_or(Color::TRANSPARENT);
        let active_fg = style
            .active_fg
            .unwrap_or(if segmented { on_primary } else { text_col });
        let inactive_fg = style.inactive_fg.unwrap_or(muted);
        let indicator_col = style.indicator_color.unwrap_or(primary);
        let indicator_h = style.indicator_height.unwrap_or(2.0).max(0.0);
        let [pad_x, pad_y] =
            style
                .tab_padding
                .unwrap_or(if segmented { [12.0, 6.0] } else { [12.0, 7.0] });
        let tab_r = style
            .tab_radius
            .unwrap_or(if segmented {
                (radius - 2.0).max(4.0)
            } else {
                0.0
            })
            .max(0.0);
        let close_hover_bg = style.close_hover_bg.unwrap_or(border);
        let custom_hover_bg = style.hover_bg;
        let custom_close_fg = style.close_fg;

        let mut clicked_tab = None;
        let mut closed_tab = None;
        let closable = closed_out.is_some();

        let mut builder = self.container_with_id(AxisKind::Row, id_label, group_id, |ui| {
            for (i, &lbl) in labels.iter().enumerate() {
                ui.ids.push_u64(i as u64);
                let is_sel = i == *selected;
                let fg_col = if is_sel { active_fg } else { inactive_fg };
                let bg_col = if is_sel { active_bg } else { inactive_bg };
                let mut tab_btn = if closable {
                    ui.btn_with(lbl, |ui| {
                        ui.txt(lbl).fg(fg_col);
                        let close_fg = custom_close_fg.unwrap_or(if is_sel && segmented {
                            active_fg
                        } else {
                            inactive_fg
                        });
                        if ui
                            .btn_with("__tab_close__", |ui| {
                                let cid = ui.ids.id("__tab_x__");
                                let mut n =
                                    LayoutNode::new_leaf(cid, Role::Container, String::new());
                                n.style.width = Some(10.0);
                                n.style.height = Some(10.0);
                                n.payload = NodePayload::Segments {
                                    segments: vec![
                                        StrokeSegment {
                                            p0: [0.2, 0.2],
                                            p1: [0.8, 0.8],
                                            width: 0.16,
                                            color: close_fg,
                                        },
                                        StrokeSegment {
                                            p0: [0.8, 0.2],
                                            p1: [0.2, 0.8],
                                            width: 0.16,
                                            color: close_fg,
                                        },
                                    ],
                                    normalized: true,
                                };
                                n.intrinsic_w = 10.0;
                                n.intrinsic_h = 10.0;
                                n.content_w = 10.0;
                                n.content_h = 10.0;
                                ui.alloc_node(n, true);
                            })
                            .w(16.0)
                            .h(16.0)
                            .p(0.0)
                            .center()
                            .bg(Color::TRANSPARENT)
                            .hover_bg(close_hover_bg)
                            .r(4.0)
                            .clicked()
                            && !disabled_prev
                        {
                            closed_tab = Some(i);
                        }
                    })
                } else {
                    ui.btn(lbl)
                };
                tab_btn = tab_btn.px(pad_x).py(pad_y).bg(bg_col).fg(fg_col).r(tab_r);
                if let Some(hbg) = custom_hover_bg {
                    tab_btn = tab_btn.hover_bg(hbg);
                }
                if !segmented {
                    tab_btn =
                        tab_btn.bd_bottom(if is_sel { indicator_h } else { 0.0 }, indicator_col);
                }
                let tab_id = tab_btn.id();
                if !disabled_prev && tab_btn.clicked() && closed_tab != Some(i) {
                    clicked_tab = Some(i);
                }
                if let Some(t_idx) = ui.nodes.iter().rposition(|n| n.id == tab_id) {
                    ui.nodes[t_idx].role = Role::Tab;
                    ui.nodes[t_idx].semantic_value =
                        Some(String::from(if is_sel { "selected" } else { "false" }));
                }
                ui.ids.pop_id();
            }
        });
        builder.ui.nodes[builder.node_idx].role = Role::TabList;

        if let Some(out) = closed_out.as_mut() {
            **out = closed_tab;
        }
        if let Some(idx) = clicked_tab {
            if idx != *selected {
                *selected = idx;
                changed = true;
            }
        }
        if segmented {
            let bar_bg = style.bar_bg.unwrap_or(surface_alt);
            let (bw, bc) = style.bar_border.unwrap_or((1.0, border));
            builder = builder
                .p(3.0)
                .gap(2.0)
                .bg(bar_bg)
                .bd(bw.max(0.0), bc)
                .r(radius);
        } else {
            builder = builder.gap(2.0);
            if let Some(bar_bg) = style.bar_bg {
                builder = builder.bg(bar_bg);
            }
            let (bw, bc) = style.bar_border.unwrap_or((1.0, border));
            if bw > 0.0 {
                builder = builder.bd_bottom(bw, bc);
            }
        }
        builder.changed = changed;
        builder
    }

    /// Collapsible section header with chevron indicator and child content body.
    pub fn collapsing_header<F: FnOnce(&mut UiContext)>(
        &mut self,
        label: &str,
        open: &mut bool,
        body: F,
    ) -> StyleBuilder<'_> {
        self.collapsing_header_inner(label, label, open, true, &CollapsingStyle::default(), body)
    }

    /// Styled collapsible section header with [`CollapsingStyle`] overrides.
    pub fn collapsing_header_styled<F: FnOnce(&mut UiContext)>(
        &mut self,
        label: &str,
        open: &mut bool,
        style: &CollapsingStyle,
        body: F,
    ) -> StyleBuilder<'_> {
        self.collapsing_header_inner(label, label, open, true, style, body)
    }

    fn collapsing_header_inner<F: FnOnce(&mut UiContext)>(
        &mut self,
        id_label: &str,
        label: &str,
        open: &mut bool,
        self_toggle: bool,
        style: &CollapsingStyle,
        body: F,
    ) -> StyleBuilder<'_> {
        let id = self.ids.id(id_label);
        let disabled_prev = self.prev_disabled_ids.contains(&id);
        let surface = self.theme.surface;
        let surface_alt = self.theme.surface_alt;
        let border = self.theme.border;
        let text_col = self.theme.text;
        let muted = self.theme.text_muted;
        let radius = self.theme.radius;

        let hdr_bg = style.header_bg.unwrap_or(surface_alt);
        let hdr_hover_bg = style.header_hover_bg.unwrap_or(border);
        let hdr_fg = style.header_fg.unwrap_or(text_col);
        let chevron_col = style.chevron_color.unwrap_or(muted);
        let [hdr_px, hdr_py] = style.header_padding.unwrap_or([10.0, 7.0]);
        let body_indent = style.body_indent.unwrap_or(12.0).max(0.0);
        let mut toggled = false;

        let mut builder = self.container_with_id(AxisKind::Col, id_label, id, |ui| {
            let hdr_id = ui.ids.id("__collapsing_hdr__");
            if self_toggle
                && !disabled_prev
                && !ui.prev_disabled_ids.contains(&hdr_id)
                && (ui.clicked_id == Some(hdr_id) || ui.activated_id == Some(hdr_id))
            {
                *open = !*open;
                toggled = true;
            }
            let is_open = *open;
            let _ = ui
                .btn_with("__collapsing_hdr__", |ui| {
                    emit_chevron_icon(
                        ui,
                        "__ch_chev__",
                        if is_open {
                            ChevronDir::Down
                        } else {
                            ChevronDir::Right
                        },
                        12.0,
                        chevron_col,
                    );
                    ui.txt(label).fg(hdr_fg).semibold().grow(1.0);
                })
                .px(hdr_px)
                .py(hdr_py)
                .gap(6.0)
                .bg(hdr_bg)
                .hover_bg(hdr_hover_bg)
                .r((radius - 2.0).max(4.0));
            if is_open {
                ui.col(body).pl(body_indent).pt(6.0).gap(6.0);
            }
        });
        builder = builder
            .p(8.0)
            .gap(4.0)
            .bg(surface)
            .bd(1.0, border)
            .r(radius);
        if let Some(ref card) = style.card_style {
            builder = builder.apply(card);
        }
        builder.ui.nodes[builder.node_idx].role = Role::TreeItem;
        builder.changed = toggled;
        builder
    }

    /// Exclusive single-open accordion stack over `headers`. Returns `StyleBuilder` with `.changed()`.
    pub fn accordion(
        &mut self,
        id_label: &str,
        open_idx: &mut Option<usize>,
        headers: &[&str],
        body_fn: impl FnMut(&mut UiContext, usize),
    ) -> StyleBuilder<'_> {
        self.accordion_styled(
            id_label,
            open_idx,
            headers,
            &CollapsingStyle::default(),
            body_fn,
        )
    }

    /// Styled exclusive single-open accordion stack over `headers` with [`CollapsingStyle`] overrides.
    pub fn accordion_styled(
        &mut self,
        id_label: &str,
        open_idx: &mut Option<usize>,
        headers: &[&str],
        style: &CollapsingStyle,
        mut body_fn: impl FnMut(&mut UiContext, usize),
    ) -> StyleBuilder<'_> {
        let id = self.ids.id(id_label);
        let disabled_prev = self.prev_disabled_ids.contains(&id);
        let mut changed = false;

        let mut builder = self.container_with_id(AxisKind::Col, id_label, id, |ui| {
            if !disabled_prev {
                for (i, &hdr) in headers.iter().enumerate() {
                    ui.ids.push_u64(i as u64);
                    let sec_id = ui.ids.id(hdr);
                    ui.ids.push_u64(sec_id.0);
                    let hdr_id = ui.ids.id("__collapsing_hdr__");
                    ui.ids.pop_id();
                    ui.ids.pop_id();
                    if !ui.prev_disabled_ids.contains(&hdr_id)
                        && (ui.clicked_id == Some(hdr_id) || ui.activated_id == Some(hdr_id))
                    {
                        *open_idx = if *open_idx == Some(i) { None } else { Some(i) };
                        changed = true;
                        break;
                    }
                }
            }
            for (i, &hdr) in headers.iter().enumerate() {
                ui.ids.push_u64(i as u64);
                let mut is_open = *open_idx == Some(i);
                let _ = ui.collapsing_header_inner(hdr, hdr, &mut is_open, false, style, |ui| {
                    body_fn(ui, i)
                });
                ui.ids.pop_id();
            }
        });
        builder = builder.gap(6.0);
        builder.changed = changed;
        builder
    }

    /// Vertical tree-view container managing indentation scope for nested [`UiContext::tree_node`] calls.
    pub fn tree_view<F: FnOnce(&mut UiContext)>(
        &mut self,
        id_label: &str,
        body: F,
    ) -> StyleBuilder<'_> {
        let id = self.ids.id(id_label);
        let prev_depth = self.tree_depth;
        self.tree_depth = 0;
        let builder = self.container_with_id(AxisKind::Col, id_label, id, body);
        builder.ui.nodes[builder.node_idx].role = Role::Tree;
        builder.ui.tree_depth = prev_depth;
        builder.gap(2.0)
    }

    /// Hierarchical tree node that indents automatically by nesting depth, toggles `open` when
    /// `has_children` is `true`, and responds to `Right` (expand) / `Left` (collapse) when focused.
    pub fn tree_node<F: FnOnce(&mut UiContext)>(
        &mut self,
        label: &str,
        open: &mut bool,
        has_children: bool,
        body: F,
    ) -> StyleBuilder<'_> {
        self.tree_node_inner(
            label,
            label,
            Some(open),
            has_children,
            false,
            None,
            &TreeStyle::default(),
            body,
        )
    }

    /// Selectable hierarchical tree node highlighting when `selected` is `true`.
    /// Returns `StyleBuilder` whose `.changed()` is `true` when clicked/toggled or expanded via keyboard.
    pub fn tree_node_selectable<F: FnOnce(&mut UiContext)>(
        &mut self,
        label: &str,
        open: &mut bool,
        has_children: bool,
        selected: bool,
        body: F,
    ) -> StyleBuilder<'_> {
        self.tree_node_inner(
            label,
            label,
            Some(open),
            has_children,
            selected,
            None,
            &TreeStyle::default(),
            body,
        )
    }

    /// Styled hierarchical tree node with optional selection highlight and [`TreeStyle`] overrides.
    pub fn tree_node_styled<F: FnOnce(&mut UiContext)>(
        &mut self,
        label: &str,
        open: &mut bool,
        has_children: bool,
        selected: bool,
        style: &TreeStyle,
        body: F,
    ) -> StyleBuilder<'_> {
        self.tree_node_inner(
            label,
            label,
            Some(open),
            has_children,
            selected,
            None,
            style,
            body,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn tree_node_inner<F: FnOnce(&mut UiContext)>(
        &mut self,
        id_label: &str,
        label: &str,
        open: Option<&mut bool>,
        has_children: bool,
        selected: bool,
        indent_override: Option<usize>,
        style: &TreeStyle,
        body: F,
    ) -> StyleBuilder<'_> {
        let mut dummy_open = false;
        let open = open.unwrap_or(&mut dummy_open);
        let id = self.ids.id(id_label);
        let disabled_prev = !self.is_scope_enabled() || self.prev_disabled_ids.contains(&id);
        let depth = indent_override
            .map(|d| d.min(u16::MAX as usize) as u16)
            .unwrap_or(self.tree_depth);
        let indent_px = style.indent_px.unwrap_or(16.0).max(0.0);
        let indent = f32::from(depth) * indent_px;
        let primary = self.theme.primary;
        let muted = self.theme.text_muted;
        let text_col = self.theme.text;
        let surface_alt = self.theme.surface_alt;

        let selected_bg = style
            .selected_bg
            .unwrap_or(Color::rgba(primary.r, primary.g, primary.b, 38));
        let hover_bg = style.hover_bg.unwrap_or(surface_alt);
        let chevron_col = style.chevron_color.unwrap_or(muted);
        let [pad_x, pad_y] = style.row_padding.unwrap_or([8.0, 5.0]);
        let row_radius = style.row_radius.unwrap_or(6.0).max(0.0);
        let fg_col = if selected {
            style.selected_fg.or(style.fg).unwrap_or(text_col)
        } else {
            style.fg.unwrap_or(text_col)
        };
        let mut toggled = false;

        let mut builder = self.container_with_id(AxisKind::Col, id_label, id, |ui| {
            let row_id = ui.ids.id("__tree_row__");
            if !disabled_prev && !ui.prev_disabled_ids.contains(&row_id) {
                if ui.clicked_id == Some(row_id) || ui.activated_id == Some(row_id) {
                    if has_children {
                        *open = !*open;
                    }
                    toggled = true;
                } else if has_children && ui.focused_id == Some(row_id) {
                    match ui.last_key_pressed {
                        Some(Key::Right) if !*open => {
                            *open = true;
                            toggled = true;
                        }
                        Some(Key::Left) if *open => {
                            *open = false;
                            toggled = true;
                        }
                        _ => {}
                    }
                }
            }
            let is_open = *open;
            let row_bg = if selected {
                selected_bg
            } else {
                Color::TRANSPARENT
            };
            let _ = ui
                .btn_with("__tree_row__", |ui| {
                    if !has_children {
                        ui.txt("").w(12.0).h(12.0);
                    } else {
                        emit_chevron_icon(
                            ui,
                            "__tree_chev__",
                            if is_open {
                                ChevronDir::Down
                            } else {
                                ChevronDir::Right
                            },
                            12.0,
                            chevron_col,
                        );
                    }
                    ui.txt(label).fg(fg_col).grow(1.0);
                })
                .pl(pad_x + indent)
                .pr(pad_x)
                .py(pad_y)
                .gap(6.0)
                .bg(row_bg)
                .hover_bg(hover_bg)
                .r(row_radius);
            if has_children && is_open {
                let prev_depth = ui.tree_depth;
                ui.tree_depth = depth.saturating_add(1);
                body(ui);
                ui.tree_depth = prev_depth;
            }
        });
        builder.ui.nodes[builder.node_idx].role = Role::TreeItem;
        builder.changed = toggled;
        builder
    }

    /// Horizontal desktop menu bar hosting [`UiContext::menu_bar_item`] top-level dropdown menus.
    pub fn menu_bar<F: FnOnce(&mut UiContext)>(
        &mut self,
        id_label: &str,
        f: F,
    ) -> StyleBuilder<'_> {
        self.menu_bar_styled(id_label, &MenuStyle::default(), f)
    }

    /// Styled horizontal desktop menu bar with [`MenuStyle`] overrides.
    pub fn menu_bar_styled<F: FnOnce(&mut UiContext)>(
        &mut self,
        id_label: &str,
        style: &MenuStyle,
        f: F,
    ) -> StyleBuilder<'_> {
        let bar_id = self.ids.id(id_label);
        let prev_bar = self.active_menu_bar_id;
        self.active_menu_bar_id = Some(bar_id);
        let bar_bg = style.bar_bg.unwrap_or(self.theme.surface);
        let (bd_w, bd_c) = style.bar_border.unwrap_or((1.0, self.theme.border));
        let builder = self.container_with_id(AxisKind::Row, id_label, bar_id, f);
        builder.ui.nodes[builder.node_idx].role = Role::Menu;
        builder.ui.active_menu_bar_id = prev_bar;
        let b = builder.px(6.0).py(3.0).gap(2.0).bg(bar_bg);
        if bd_w > 0.0 {
            b.bd_bottom(bd_w, bd_c)
        } else {
            b
        }
    }

    /// Top-level menu bar trigger inside [`UiContext::menu_bar`].
    ///
    /// Clicking opens its dropdown menu overlay; hovering another item in the same menu bar while
    /// a menu is already open switches menus seamlessly.
    pub fn menu_bar_item<F: FnOnce(&mut UiContext)>(
        &mut self,
        label: &str,
        f: F,
    ) -> StyleBuilder<'_> {
        self.menu_bar_item_styled(label, &MenuStyle::default(), f)
    }

    /// Styled top-level menu bar trigger inside [`UiContext::menu_bar_styled`].
    pub fn menu_bar_item_styled<F: FnOnce(&mut UiContext)>(
        &mut self,
        label: &str,
        style: &MenuStyle,
        f: F,
    ) -> StyleBuilder<'_> {
        let bar_id = self
            .active_menu_bar_id
            .unwrap_or_else(|| self.ids.id("__menu_bar__"));
        let item_id = self.ids.id(label);
        let is_open = self.open_menu_bar == Some((bar_id, item_id));
        let bar_has_open = self.open_menu_bar.is_some_and(|(bid, _)| bid == bar_id);

        let item_fg = style.item_fg.unwrap_or(self.theme.text);
        let hover_bg = style.item_hover_bg.unwrap_or(self.theme.surface_alt);
        let popup_bg = style.popup_bg.unwrap_or(self.theme.surface);
        let (pop_bd_w, pop_bd_c) = style.popup_border.unwrap_or((1.0, self.theme.border));
        let pop_r = style.popup_radius.unwrap_or(self.theme.radius).max(0.0);
        let pop_p = style.popup_padding.unwrap_or(6.0).max(0.0);
        let pop_w = style.popup_width.unwrap_or(200.0).max(60.0);

        let trig = self
            .btn(label)
            .px(10.0)
            .py(4.0)
            .bg(if is_open {
                hover_bg
            } else {
                Color::TRANSPARENT
            })
            .hover_bg(hover_bg)
            .fg(item_fg)
            .r(4.0);
        let trig_id = trig.id();
        let trig_clicked = trig.clicked();
        let trig_hovered = trig.hovered();
        let trig_node_idx = self
            .nodes
            .iter()
            .rposition(|n| n.id == trig_id)
            .unwrap_or(0);
        self.nodes[trig_node_idx].role = Role::MenuItem;

        if trig_clicked {
            if is_open {
                self.open_menu_bar = None;
                self.open_submenu_id = None;
            } else {
                self.open_menu_bar = Some((bar_id, item_id));
                self.open_submenu_id = None;
            }
        } else if bar_has_open && !is_open && trig_hovered {
            self.open_menu_bar = Some((bar_id, item_id));
            self.open_submenu_id = None;
        }

        if self.open_menu_bar == Some((bar_id, item_id)) {
            self.ids.push_u64(item_id.0);
            let popup_id = self.ids.id("__menubar_popup__");
            self.ids.pop_id();
            if self.overlay_should_dismiss(popup_id) {
                self.open_menu_bar = None;
                self.open_submenu_id = None;
            } else {
                let trig_rect = self
                    .prev_rects
                    .get(&trig_id)
                    .copied()
                    .unwrap_or(Rect::new(0.0, 0.0, 60.0, 26.0));
                let pop_prev = self.prev_rects.get(&popup_id).copied();
                self.register_overlay(OverlayEntry {
                    id: popup_id,
                    kind: OverlayKind::Popup,
                    bounds: pop_prev.unwrap_or(Rect::ZERO),
                    trigger_rect: trig_rect,
                    trap_focus: false,
                    dismiss_on_outside_click: true,
                    dismiss_on_escape: true,
                });
                let ov = self.build_container_overlay_with_id("__menubar_popup__", popup_id, f);
                ov.ui.nodes[ov.node_idx].role = Role::Menu;
                ov.ui.nodes[ov.node_idx].hit_testable = true;
                let mut ov = ov
                    .pos(trig_rect.x, trig_rect.y + trig_rect.h + 2.0)
                    .clamp_viewport()
                    .w(pop_w)
                    .p(pop_p)
                    .gap(2.0)
                    .bg(popup_bg)
                    .bd(pop_bd_w.max(0.0), pop_bd_c)
                    .r(pop_r);
                if let Some((blur, col)) = style.popup_shadow {
                    ov = ov.shadow(blur, col);
                }
                let _ = ov;
            }
        }

        StyleBuilder {
            ui: self,
            node_idx: trig_node_idx,
            changed: trig_clicked,
        }
    }

    /// Action row inside a menu bar popup, context menu, or submenu.
    ///
    /// Renders `label` on the left and optional `shortcut` hint (e.g. `Some("Ctrl+S")`) on the right.
    /// Returns `true` when clicked/activated and automatically closes any open menu bar popup.
    pub fn menu_item(&mut self, label: &str, shortcut: Option<&str>) -> bool {
        self.menu_item_styled(label, shortcut, &MenuStyle::default())
    }

    /// Styled action row inside a menu bar popup, context menu, or submenu.
    pub fn menu_item_styled(
        &mut self,
        label: &str,
        shortcut: Option<&str>,
        style: &MenuStyle,
    ) -> bool {
        let item_fg = style.item_fg.unwrap_or(self.theme.text);
        let shortcut_fg = style.shortcut_fg.unwrap_or(self.theme.text_muted);
        let hover_bg = style.item_hover_bg.unwrap_or(self.theme.surface_alt);
        let btn = self
            .btn_with(label, |ui| {
                ui.txt(label).fg(item_fg).grow(1.0);
                if let Some(sc) = shortcut {
                    ui.txt(sc).sz(11.0).fg(shortcut_fg);
                }
            })
            .px(8.0)
            .py(5.0)
            .gap(12.0)
            .bg(Color::TRANSPARENT)
            .hover_bg(hover_bg)
            .r(4.0);
        let btn_id = btn.id();
        let clicked = btn.clicked();
        if let Some(idx) = self.nodes.iter().rposition(|n| n.id == btn_id) {
            self.nodes[idx].role = Role::MenuItem;
        }
        if clicked {
            self.open_menu_bar = None;
            self.open_submenu_id = None;
        }
        clicked
    }

    /// Styled horizontal separator line inside a menu popup.
    pub fn menu_separator_styled(&mut self, style: &MenuStyle) -> StyleBuilder<'_> {
        let sep_col = style.separator_color.unwrap_or(self.theme.border);
        self.divider().bg(sep_col).my(2.0)
    }

    /// Nested submenu row inside a menu popup that opens a child overlay menu to its right on hover or click.
    pub fn submenu<F: FnOnce(&mut UiContext)>(&mut self, label: &str, f: F) {
        self.submenu_styled(label, &MenuStyle::default(), f);
    }

    /// Styled nested submenu row inside a menu popup with [`MenuStyle`] overrides.
    pub fn submenu_styled<F: FnOnce(&mut UiContext)>(
        &mut self,
        label: &str,
        style: &MenuStyle,
        f: F,
    ) {
        let sub_id = self.ids.id(label);
        let item_fg = style.item_fg.unwrap_or(self.theme.text);
        let chevron_col = style.chevron_color.unwrap_or(self.theme.text_muted);
        let hover_bg = style.item_hover_bg.unwrap_or(self.theme.surface_alt);
        let popup_bg = style.popup_bg.unwrap_or(self.theme.surface);
        let (pop_bd_w, pop_bd_c) = style.popup_border.unwrap_or((1.0, self.theme.border));
        let pop_r = style.popup_radius.unwrap_or(self.theme.radius).max(0.0);
        let pop_p = style.popup_padding.unwrap_or(6.0).max(0.0);
        let pop_w = style.submenu_width.unwrap_or(180.0).max(60.0);

        let is_open = self.open_submenu_id == Some(sub_id);
        let trig = self
            .btn_with(label, |ui| {
                ui.txt(label).fg(item_fg).grow(1.0);
                emit_chevron_icon(ui, "__sub_chev__", ChevronDir::Right, 11.0, chevron_col);
            })
            .px(8.0)
            .py(5.0)
            .gap(8.0)
            .bg(if is_open {
                hover_bg
            } else {
                Color::TRANSPARENT
            })
            .hover_bg(hover_bg)
            .r(4.0);
        let trig_id = trig.id();
        let trig_hovered = trig.hovered();
        let trig_clicked = trig.clicked();
        if let Some(idx) = self.nodes.iter().rposition(|n| n.id == trig_id) {
            self.nodes[idx].role = Role::MenuItem;
        }

        if trig_hovered || trig_clicked {
            self.open_submenu_id = Some(sub_id);
        }

        if self.open_submenu_id == Some(sub_id) {
            self.ids.push_u64(sub_id.0);
            let pop_id = self.ids.id("__submenu_popup__");
            self.ids.pop_id();
            if self.overlay_should_dismiss(pop_id) {
                self.open_submenu_id = None;
            } else {
                let trig_rect = self
                    .prev_rects
                    .get(&trig_id)
                    .copied()
                    .unwrap_or(Rect::new(0.0, 0.0, 180.0, 26.0));
                let pop_x = if trig_rect.x + trig_rect.w + pop_w + 8.0 > self.viewport_w {
                    (trig_rect.x - pop_w - 2.0).max(4.0)
                } else {
                    trig_rect.x + trig_rect.w + 2.0
                };
                self.register_overlay(OverlayEntry {
                    id: pop_id,
                    kind: OverlayKind::Popup,
                    bounds: self.prev_rects.get(&pop_id).copied().unwrap_or(Rect::ZERO),
                    trigger_rect: trig_rect,
                    trap_focus: false,
                    dismiss_on_outside_click: true,
                    dismiss_on_escape: true,
                });
                let ov = self.build_container_overlay_with_id("__submenu_popup__", pop_id, f);
                ov.ui.nodes[ov.node_idx].role = Role::Menu;
                ov.ui.nodes[ov.node_idx].hit_testable = true;
                let mut ov = ov
                    .pos(pop_x, trig_rect.y)
                    .clamp_viewport()
                    .w(pop_w)
                    .p(pop_p)
                    .gap(2.0)
                    .bg(popup_bg)
                    .bd(pop_bd_w.max(0.0), pop_bd_c)
                    .r(pop_r);
                if let Some((blur, col)) = style.popup_shadow {
                    ov = ov.shadow(blur, col);
                }
                let _ = ov;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::draw::DrawCmd;
    use crate::ui::types::{Modifiers, PointerButton};

    #[test]
    fn tabs_and_tabs_style_overrides_and_closable_response() {
        let mut ui = UiContext::new();
        let mut selected = 0usize;
        let active_bg = Color::rgb(12, 34, 56);
        let inactive_bg = Color::rgb(20, 22, 24);
        let indicator = Color::rgb(255, 128, 0);
        let bar_bg = Color::rgb(5, 6, 7);

        let style = TabsStyle::new()
            .active_bg(active_bg)
            .inactive_bg(inactive_bg)
            .indicator_color(indicator)
            .indicator_height(4.0)
            .bar_bg(bar_bg)
            .tab_padding(16.0, 9.0)
            .tab_radius(6.0);

        ui.begin_frame(500.0, 200.0, 1.0);
        let resp = Tabs::new("doc_tabs", &mut selected, &["TabA", "TabB"])
            .closable(true)
            .style(style.clone())
            .show(&mut ui);
        ui.end_frame();
        assert!(!resp.changed);
        assert_eq!(resp.closed, None);

        let has_active_bg = ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|cmd| matches!(cmd, DrawCmd::Rect { bg, .. } if *bg == active_bg));
        assert!(has_active_bg, "expected styled active tab rect");

        let has_indicator = ui.draw_list().base_cmds.iter().any(|cmd| {
            matches!(cmd, DrawCmd::Rect { rect, bg, .. }
                if *bg == indicator && (rect.h - 4.0).abs() < 0.01)
        });
        assert!(
            has_indicator,
            "expected active tab 4px bottom indicator rect"
        );

        let has_bar_bg = ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|cmd| matches!(cmd, DrawCmd::Rect { bg, .. } if *bg == bar_bg));
        assert!(has_bar_bg, "expected custom bar_bg rect");

        // Click second tab via Widget::show (ui.add)
        let tab_b = ui
            .semantics()
            .iter()
            .find(|n| n.label == "TabB" && n.role == Role::Tab)
            .expect("TabB present")
            .bounds;
        ui.on_pointer_move(tab_b.x + 6.0, tab_b.y + 6.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        ui.begin_frame(500.0, 200.0, 1.0);
        let resp2 = ui.add(
            Tabs::new("doc_tabs", &mut selected, &["TabA", "TabB"])
                .closable(true)
                .style(style.clone()),
        );
        ui.end_frame();
        assert!(resp2.changed);
        assert_eq!(selected, 1);
        assert_eq!(resp2.closed, None);

        // Click close button inside TabB (right side of TabB)
        let close_rect = ui
            .semantics()
            .iter()
            .filter(|n| n.label == "__tab_close__")
            .nth(1)
            .expect("TabB close button")
            .bounds;
        ui.on_pointer_move(close_rect.x + 4.0, close_rect.y + 4.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        ui.begin_frame(500.0, 200.0, 1.0);
        let resp3 = Tabs::new("doc_tabs", &mut selected, &["TabA", "TabB"])
            .closable(true)
            .style(style)
            .show(&mut ui);
        ui.end_frame();
        assert_eq!(resp3.closed, Some(1));
    }

    #[test]
    fn segmented_control_style_and_selection() {
        let mut ui = UiContext::new();
        let mut sel = 0usize;
        let act_bg = Color::rgb(90, 40, 200);
        let inact_bg = Color::rgb(15, 15, 25);
        let act_fg = Color::rgb(250, 250, 250);
        let inact_fg = Color::rgb(140, 140, 160);

        ui.begin_frame(400.0, 200.0, 1.0);
        let _ = ui.add(
            SegmentedControl::new("mode_seg", &mut sel, &["List", "Grid"])
                .active_bg(act_bg)
                .inactive_bg(inact_bg)
                .active_fg(act_fg)
                .inactive_fg(inact_fg),
        );
        ui.end_frame();

        assert!(ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Rect { bg, .. } if *bg == act_bg)));
        assert!(ui.draw_list().base_cmds.iter().any(
            |c| matches!(c, DrawCmd::Text { text, color, .. } if text == "List" && *color == act_fg)
        ));
        assert!(ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Text { text, color, .. } if text == "Grid" && *color == inact_fg)));

        let grid_rect = ui
            .semantics()
            .iter()
            .find(|n| n.label == "Grid")
            .expect("Grid segment")
            .bounds;
        ui.on_pointer_move(grid_rect.x + 5.0, grid_rect.y + 5.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        ui.begin_frame(400.0, 200.0, 1.0);
        let chg = SegmentedControl::new("mode_seg", &mut sel, &["List", "Grid"])
            .active_bg(act_bg)
            .show(&mut ui)
            .changed();
        ui.end_frame();
        assert!(chg);
        assert_eq!(sel, 1);
    }

    #[test]
    fn collapsing_header_and_accordion_style_overrides() {
        let mut ui = UiContext::new();
        let mut open = true;
        let mut acc_open = Some(0usize);
        let hdr_bg = Color::rgb(44, 55, 66);
        let chev_col = Color::rgb(220, 180, 30);
        let card_bg = Color::rgb(18, 20, 26);

        let style = CollapsingStyle::new()
            .header_bg(hdr_bg)
            .chevron_color(chev_col)
            .body_indent(28.0)
            .card_style(BoxStyle::new().bg(card_bg).r(14.0));

        ui.begin_frame(480.0, 360.0, 1.0);
        CollapsingHeader::new("sec_id", "Inspector", &mut open)
            .style(style.clone())
            .show(&mut ui, |ui| {
                ui.txt("BodyContent");
            });
        Accordion::new("acc_id", &mut acc_open, &["First", "Second"])
            .style(style)
            .show(&mut ui, |ui, i| {
                ui.txt(&format!("Pane {i}"));
            });
        ui.end_frame();

        assert!(ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Rect { bg, .. } if *bg == hdr_bg)));
        assert!(ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Rect { bg, radius, .. } if *bg == card_bg && (*radius - 14.0).abs() < 0.01)));
        assert!(ui.draw_list().base_cmds.iter().any(|c| {
            matches!(c, DrawCmd::Segments { segments, .. } if segments.iter().any(|s| s.color == chev_col))
        }));
        assert!(ui.semantics().iter().any(|n| n.label == "BodyContent"));
        assert!(ui.semantics().iter().any(|n| n.label == "Pane 0"));
        assert!(!ui.semantics().iter().any(|n| n.label == "Pane 1"));
    }

    #[test]
    fn tree_node_builder_and_tree_style_overrides() {
        let mut ui = UiContext::new();
        let mut root_open = true;
        let sel_bg = Color::rgb(60, 100, 180);
        let sel_fg = Color::rgb(255, 255, 240);
        let chev_col = Color::rgb(100, 220, 140);

        let ts = TreeStyle::new()
            .indent_px(24.0)
            .selected_bg(sel_bg)
            .selected_fg(sel_fg)
            .chevron_color(chev_col)
            .row_radius(9.0);

        ui.begin_frame(400.0, 300.0, 1.0);
        ui.tree_view("custom_tree", |ui| {
            TreeNode::new("assets")
                .expanded(&mut root_open)
                .style(ts.clone())
                .show(ui, |ui| {
                    TreeNode::new("logo.png")
                        .selected(true)
                        .indent(2)
                        .style(ts.clone())
                        .show(ui, |_| {});
                });
        });
        ui.end_frame();

        assert!(ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Rect { bg, radius, .. } if *bg == sel_bg && (*radius - 9.0).abs() < 0.01)));
        assert!(ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Text { text, color, .. } if text == "logo.png" && *color == sel_fg)));
        assert!(ui.draw_list().base_cmds.iter().any(|c| {
            matches!(c, DrawCmd::Segments { segments, .. } if segments.iter().any(|s| s.color == chev_col))
        }));

        // Verify explicit indent(2) with indent_px(24.0) shifts child text further right than root.
        let root_x = ui
            .semantics()
            .iter()
            .find(|n| n.label == "assets" && n.role == Role::Label)
            .expect("assets label")
            .bounds
            .x;
        let leaf_x = ui
            .semantics()
            .iter()
            .find(|n| n.label == "logo.png" && n.role == Role::Label)
            .expect("logo.png label")
            .bounds
            .x;
        assert!(
            leaf_x - root_x >= 47.0,
            "expected >=48px indent delta, got root_x={root_x}, leaf_x={leaf_x}"
        );
    }

    #[test]
    fn menu_bar_builder_and_menu_style_overrides() {
        let mut ui = UiContext::new();
        let bar_bg = Color::rgb(16, 18, 22);
        let popup_bg = Color::rgb(26, 28, 34);
        let sep_col = Color::rgb(200, 60, 80);
        let shortcut_fg = Color::rgb(120, 200, 255);
        let ms = MenuStyle::new()
            .bar_bg(bar_bg)
            .popup_bg(popup_bg)
            .popup_width(240.0)
            .shortcut_fg(shortcut_fg)
            .separator_color(sep_col)
            .no_shadow();

        let run = |ui: &mut UiContext, ms: &MenuStyle, saved: &mut bool| {
            ui.begin_frame(500.0, 300.0, 1.0);
            MenuBar::new("top_menu").style(ms.clone()).show(ui, |bar| {
                bar.menu("File", |menu| {
                    if menu.item("Save", Some("Ctrl+S")) {
                        *saved = true;
                    }
                    menu.separator();
                    menu.submenu("Export", |sub| {
                        let _ = sub.item("PNG", None);
                    });
                });
            });
            ui.end_frame();
        };

        let mut saved = false;
        run(&mut ui, &ms, &mut saved);
        assert!(ui
            .draw_list()
            .base_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Rect { bg, .. } if *bg == bar_bg)));

        // Click "File" to open styled popup
        let file_rect = ui
            .semantics()
            .iter()
            .find(|n| n.label == "File" && n.role == Role::MenuItem)
            .expect("File trigger")
            .bounds;
        ui.on_pointer_move(file_rect.x + 5.0, file_rect.y + 5.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        run(&mut ui, &ms, &mut saved);

        let popup_rect = ui.draw_list().overlay_cmds.iter().find_map(|c| match c {
            DrawCmd::Rect {
                rect,
                bg,
                shadow_blur,
                ..
            } if *bg == popup_bg => Some((*rect, *shadow_blur)),
            _ => None,
        });
        let (pr, sblur) = popup_rect.expect("styled popup rect");
        assert!(
            (pr.w - 240.0).abs() < 1.0,
            "expected popup_width 240, got {}",
            pr.w
        );
        assert_eq!(sblur, 0.0, "expected shadow disabled via no_shadow()");
        assert!(ui
            .draw_list()
            .overlay_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Rect { bg, .. } if *bg == sep_col)));
        assert!(ui
            .draw_list()
            .overlay_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Text { text, color, .. } if text == "Ctrl+S" && *color == shortcut_fg)));
    }

    #[test]
    fn modal_builder_backdrop_escape_and_card_style() {
        let mut ui = UiContext::new();
        let mut open = true;
        let scrim = Color::rgba(10, 20, 40, 200);
        let card_bg = Color::rgb(30, 35, 48);

        let run = |ui: &mut UiContext, open: &mut bool| {
            ui.begin_frame(600.0, 400.0, 1.0);
            Modal::new("locked_modal", open)
                .backdrop_color(scrim)
                .dismiss_on_backdrop(false)
                .dismiss_on_escape(false)
                .trap_focus(false)
                .card_style(BoxStyle::new().bg(card_bg).w(320.0).r(16.0))
                .show(ui, |ui| {
                    ui.txt("Locked dialog");
                });
            ui.end_frame();
        };

        run(&mut ui, &mut open);
        assert!(open);
        assert!(ui
            .draw_list()
            .overlay_cmds
            .iter()
            .any(|c| matches!(c, DrawCmd::Rect { bg, .. } if *bg == scrim)));
        assert!(ui.draw_list().overlay_cmds.iter().any(|c| {
            matches!(c, DrawCmd::Rect { rect, bg, radius, .. }
                if *bg == card_bg && (rect.w - 320.0).abs() < 1.0 && (*radius - 16.0).abs() < 0.01)
        }));

        // Escape must NOT dismiss when dismiss_on_escape(false)
        ui.on_key_down(Key::Escape, Modifiers::default());
        run(&mut ui, &mut open);
        assert!(open, "modal dismissed despite dismiss_on_escape(false)");

        // Backdrop click at corner (5, 5) must NOT dismiss when dismiss_on_backdrop(false)
        ui.on_pointer_move(5.0, 5.0);
        ui.on_pointer_down(PointerButton::Left);
        ui.on_pointer_up(PointerButton::Left);
        run(&mut ui, &mut open);
        assert!(open, "modal dismissed despite dismiss_on_backdrop(false)");
    }
}
