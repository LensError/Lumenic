use super::*;

/// Visual styling overrides for [`UiContext::dropdown_styled`], [`UiContext::dropdown_with`],
/// [`UiContext::combobox_styled`], and [`UiContext::combobox_with`] popup menus and items.
#[derive(Clone, Debug, PartialEq)]
pub struct DropdownStyle {
    /// Popup menu background color (defaults to `theme.surface`).
    pub bg: Option<Color>,
    /// Popup menu border width in logical points (defaults to `1.0`).
    pub border_width: Option<f32>,
    /// Popup menu border color (defaults to `theme.border`).
    pub border_color: Option<Color>,
    /// Popup menu corner radius or bevel size in logical points (defaults to `theme.radius`).
    pub radius: Option<f32>,
    /// Optional per-corner radii or bevel sizes `[tl, tr, br, bl]` for the popup menu.
    pub corner_radii: Option<[f32; 4]>,
    /// Optional vertex fillet radius for beveled popup menus.
    pub corner_fillet: Option<f32>,
    /// Optional SDF shape for the popup menu (defaults to [`RectShape::Box`]).
    pub shape: Option<RectShape>,
    /// Popup menu inner padding in logical points (defaults to `6.0`).
    pub padding: Option<f32>,
    /// Vertical gap between popup menu items in logical points (defaults to `4.0`).
    pub gap: Option<f32>,
    /// Optional maximum height for the scrollable item list in logical points.
    /// Defaults to `None` (unbounded) for `dropdown`, and `210.0` for `combobox`.
    pub max_height: Option<f32>,
    /// Optional fixed popup width in logical points (defaults to trigger width clamped by `min_width`).
    pub width: Option<f32>,
    /// Minimum popup width in logical points (defaults to `160.0` for dropdown, `180.0` for combobox).
    pub min_width: Option<f32>,
    /// Drop shadow `(blur_radius, color)` for the popup menu. `None` disables the shadow.
    pub shadow: Option<(f32, Color)>,
    /// Enables frosted-glass backdrop blur (`.glass()`) on the popup menu.
    pub glass: bool,
    /// Optional font size in logical points for popup items (and default trigger text when set).
    pub font_size: Option<f32>,
    /// Optional font family name for popup items (and default trigger text when set).
    pub font_family: Option<String>,
    /// Optional `[horizontal, vertical]` padding in logical points for each popup item.
    pub item_padding: Option<[f32; 2]>,
    /// Optional explicit height in logical points for each popup item.
    pub item_height: Option<f32>,
    /// Popup item corner radius or bevel size in logical points (defaults to `6.0`).
    pub item_radius: Option<f32>,
    /// Optional per-corner radii or bevel sizes `[tl, tr, br, bl]` for each popup item.
    pub item_corner_radii: Option<[f32; 4]>,
    /// Optional vertex fillet radius for beveled popup items.
    pub item_corner_fillet: Option<f32>,
    /// Optional SDF shape for each popup item (defaults to [`RectShape::Box`]).
    pub item_shape: Option<RectShape>,
    /// Unselected item background color (defaults to `theme.surface_alt`).
    pub item_bg: Option<Color>,
    /// Unselected item hover background color.
    pub item_hover_bg: Option<Color>,
    /// Unselected item text color (defaults to `theme.text`).
    pub item_fg: Option<Color>,
    /// Selected item background color (defaults to `theme.primary`).
    pub selected_bg: Option<Color>,
    /// Selected item hover background color (defaults to `selected_bg`).
    pub selected_hover_bg: Option<Color>,
    /// Selected item text color (defaults to `theme.on_primary`).
    pub selected_fg: Option<Color>,
    /// Optional selected item border `(width, color)`.
    pub selected_border: Option<(f32, Color)>,
    /// Optional left accent bar color rendered inside the selected item row.
    pub selected_indicator: Option<Color>,
    /// Keyboard-highlighted item background color in combobox popups (defaults to `item_hover_bg` or `theme.border`).
    pub highlight_bg: Option<Color>,
    /// Optional text alignment for default popup item labels.
    pub item_align: Option<TextAlign>,
}

impl Default for DropdownStyle {
    fn default() -> Self {
        Self {
            bg: None,
            border_width: None,
            border_color: None,
            radius: None,
            corner_radii: None,
            corner_fillet: None,
            shape: None,
            padding: None,
            gap: None,
            max_height: None,
            width: None,
            min_width: None,
            shadow: Some((12.0, Color::rgba(0, 0, 0, 110))),
            glass: false,
            font_size: None,
            font_family: None,
            item_padding: None,
            item_height: None,
            item_radius: None,
            item_corner_radii: None,
            item_corner_fillet: None,
            item_shape: None,
            item_bg: None,
            item_hover_bg: None,
            item_fg: None,
            selected_bg: None,
            selected_hover_bg: None,
            selected_fg: None,
            selected_border: None,
            selected_indicator: None,
            highlight_bg: None,
            item_align: None,
        }
    }
}

impl DropdownStyle {
    /// Creates a new default dropdown popup style (inherits active `Theme` colors and radius).
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the popup menu background color.
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Overrides the popup menu border width and color.
    pub fn bd(mut self, width: f32, color: Color) -> Self {
        self.border_width = Some(width.max(0.0));
        self.border_color = Some(color);
        self
    }

    /// Overrides the popup menu corner radius.
    pub fn r(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.0));
        self.corner_radii = None;
        self.corner_fillet = None;
        self.shape = Some(RectShape::Box);
        self
    }

    /// Renders the popup menu with uniform 45-degree beveled corners.
    pub fn bevel(mut self, size: f32) -> Self {
        let sz = size.max(0.0);
        self.radius = Some(sz);
        self.corner_radii = Some([sz; 4]);
        self.corner_fillet = Some(0.0);
        self.shape = Some(RectShape::Bevel);
        self
    }

    /// Renders the popup menu with uniform 45-degree beveled corners and rounded vertex fillets.
    pub fn bevel_rounded(mut self, size: f32, fillet_r: f32) -> Self {
        let sz = size.max(0.0);
        self.radius = Some(sz);
        self.corner_radii = Some([sz; 4]);
        self.corner_fillet = Some(fillet_r.max(0.0));
        self.shape = Some(RectShape::Bevel);
        self
    }

    /// Renders the popup menu with independent 45-degree beveled corners `[tl, tr, br, bl]`.
    pub fn bevel_corners(mut self, tl: f32, tr: f32, br: f32, bl: f32) -> Self {
        let c = [tl.max(0.0), tr.max(0.0), br.max(0.0), bl.max(0.0)];
        self.radius = Some(c[0].max(c[1]).max(c[2]).max(c[3]));
        self.corner_radii = Some(c);
        self.corner_fillet = Some(0.0);
        self.shape = Some(RectShape::Bevel);
        self
    }

    /// Renders the popup menu with independent 45-degree beveled corners and rounded vertex fillets.
    pub fn bevel_corners_rounded(
        mut self,
        tl: f32,
        tr: f32,
        br: f32,
        bl: f32,
        fillet_r: f32,
    ) -> Self {
        let c = [tl.max(0.0), tr.max(0.0), br.max(0.0), bl.max(0.0)];
        self.radius = Some(c[0].max(c[1]).max(c[2]).max(c[3]));
        self.corner_radii = Some(c);
        self.corner_fillet = Some(fillet_r.max(0.0));
        self.shape = Some(RectShape::Bevel);
        self
    }

    /// Renders the popup menu with a continuous squircle shape.
    pub fn squircle(mut self) -> Self {
        self.shape = Some(RectShape::Squircle);
        self
    }

    /// Overrides the popup menu inner padding in logical points.
    pub fn p(mut self, padding: f32) -> Self {
        self.padding = Some(padding.max(0.0));
        self
    }

    /// Overrides the vertical gap between popup items in logical points.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap.max(0.0));
        self
    }

    /// Caps the popup item list height in logical points (enabling vertical scrolling when exceeded).
    pub fn max_h(mut self, max_height: f32) -> Self {
        self.max_height = Some(max_height.max(24.0));
        self
    }

    /// Sets an explicit popup width in logical points.
    pub fn w(mut self, width: f32) -> Self {
        self.width = Some(width.max(40.0));
        self
    }

    /// Sets the minimum popup width in logical points.
    pub fn min_w(mut self, min_width: f32) -> Self {
        self.min_width = Some(min_width.max(40.0));
        self
    }

    /// Sets the popup drop shadow blur radius and color.
    pub fn shadow(mut self, blur: f32, color: Color) -> Self {
        self.shadow = Some((blur.max(0.0), color));
        self
    }

    /// Disables the popup drop shadow.
    pub fn no_shadow(mut self) -> Self {
        self.shadow = None;
        self
    }

    /// Enables frosted-glass backdrop blur on the popup menu.
    pub fn glass(mut self) -> Self {
        self.glass = true;
        self
    }

    /// Sets the font size in logical points for popup items (and default trigger text).
    pub fn sz(mut self, font_size: f32) -> Self {
        self.font_size = Some(font_size.max(6.0));
        self
    }

    /// Sets the font family name for popup items (and default trigger text).
    pub fn font(mut self, family: impl Into<String>) -> Self {
        let s = family.into();
        self.font_family = (!s.trim().is_empty()).then_some(s);
        self
    }

    /// Sets horizontal and vertical padding in logical points for each popup item.
    pub fn item_pad(mut self, px: f32, py: f32) -> Self {
        self.item_padding = Some([px.max(0.0), py.max(0.0)]);
        self
    }

    /// Sets an explicit height in logical points for each popup item.
    pub fn item_h(mut self, height: f32) -> Self {
        self.item_height = Some(height.max(12.0));
        self
    }

    /// Overrides the corner radius for each popup item.
    pub fn item_r(mut self, radius: f32) -> Self {
        self.item_radius = Some(radius.max(0.0));
        self.item_corner_radii = None;
        self.item_corner_fillet = None;
        self.item_shape = Some(RectShape::Box);
        self
    }

    /// Renders each popup item with uniform 45-degree beveled corners.
    pub fn item_bevel(mut self, size: f32) -> Self {
        let sz = size.max(0.0);
        self.item_radius = Some(sz);
        self.item_corner_radii = Some([sz; 4]);
        self.item_corner_fillet = Some(0.0);
        self.item_shape = Some(RectShape::Bevel);
        self
    }

    /// Renders each popup item with uniform 45-degree beveled corners and rounded vertex fillets.
    pub fn item_bevel_rounded(mut self, size: f32, fillet_r: f32) -> Self {
        let sz = size.max(0.0);
        self.item_radius = Some(sz);
        self.item_corner_radii = Some([sz; 4]);
        self.item_corner_fillet = Some(fillet_r.max(0.0));
        self.item_shape = Some(RectShape::Bevel);
        self
    }

    /// Overrides the unselected item background color.
    pub fn item_bg(mut self, color: Color) -> Self {
        self.item_bg = Some(color);
        self
    }

    /// Overrides the unselected item hover background color.
    pub fn item_hover_bg(mut self, color: Color) -> Self {
        self.item_hover_bg = Some(color);
        self
    }

    /// Overrides the unselected item text color.
    pub fn item_fg(mut self, color: Color) -> Self {
        self.item_fg = Some(color);
        self
    }

    /// Overrides the selected item background color.
    pub fn selected_bg(mut self, color: Color) -> Self {
        self.selected_bg = Some(color);
        self
    }

    /// Overrides the selected item hover background color.
    pub fn selected_hover_bg(mut self, color: Color) -> Self {
        self.selected_hover_bg = Some(color);
        self
    }

    /// Overrides the selected item text color.
    pub fn selected_fg(mut self, color: Color) -> Self {
        self.selected_fg = Some(color);
        self
    }

    /// Sets a border width and color on the selected item.
    pub fn selected_bd(mut self, width: f32, color: Color) -> Self {
        self.selected_border = Some((width.max(0.0), color));
        self
    }

    /// Renders a left accent bar in `color` inside the selected popup item.
    pub fn selected_indicator(mut self, color: Color) -> Self {
        self.selected_indicator = Some(color);
        self
    }

    /// Overrides the keyboard-highlighted item background color in combobox popups.
    pub fn highlight_bg(mut self, color: Color) -> Self {
        self.highlight_bg = Some(color);
        self
    }

    /// Sets the text alignment for default popup item labels.
    pub fn item_align(mut self, align: TextAlign) -> Self {
        self.item_align = Some(align);
        self
    }
}

fn apply_popup_container_style(
    mut b: StyleBuilder<'_>,
    style: &DropdownStyle,
    theme: &Theme,
    menu_x: f32,
    menu_y: f32,
    menu_w: f32,
) {
    let pad = style.padding.unwrap_or(6.0);
    let gap = style.gap.unwrap_or(4.0);
    let bg = style.bg.unwrap_or(theme.surface);
    let bd_w = style.border_width.unwrap_or(1.0);
    let bd_col = style.border_color.unwrap_or(theme.border);
    let radius = style.radius.unwrap_or(theme.radius);

    b = b
        .pos(menu_x, menu_y)
        .clamp_viewport()
        .w(menu_w)
        .p(pad)
        .gap(gap)
        .bg(bg);
    if bd_w > 0.0 {
        b = b.bd(bd_w, bd_col);
    }
    match style.shape {
        Some(RectShape::Bevel) => {
            let c = style.corner_radii.unwrap_or([radius; 4]);
            let fillet = style.corner_fillet.unwrap_or(0.0);
            b = b.bevel_corners_rounded(c[0], c[1], c[2], c[3], fillet);
        }
        Some(RectShape::Squircle) => {
            b = b.r(radius).squircle();
        }
        _ => {
            b = b.r(radius);
            if let Some(c) = style.corner_radii {
                b = b.r_corners(c[0], c[1], c[2], c[3]);
            }
        }
    }
    if let Some((blur, col)) = style.shadow {
        if blur > 0.0 {
            b = b.shadow(blur, col);
        }
    }
    if style.glass {
        let _ = b.glass();
    }
}

fn apply_popup_item_style(
    mut b: ButtonResponse<'_>,
    style: &DropdownStyle,
    bg: Color,
    hover_bg: Option<Color>,
    fg: Color,
    is_sel: bool,
) -> bool {
    let item_r = style.item_radius.unwrap_or(6.0);
    b = b.bg(bg).fg(fg);
    if let Some(hbg) = hover_bg {
        b = b.hover_bg(hbg);
    }
    if is_sel {
        if let Some((bw, bc)) = style.selected_border {
            if bw > 0.0 {
                b = b.bd(bw, bc);
            }
        }
    }
    if let Some([px, py]) = style.item_padding {
        b = b.px(px).py(py);
    }
    if let Some(h) = style.item_height {
        b = b.h(h);
    }
    match style.item_shape {
        Some(RectShape::Bevel) => {
            let c = style.item_corner_radii.unwrap_or([item_r; 4]);
            let fillet = style.item_corner_fillet.unwrap_or(0.0);
            b = b.bevel_corners_rounded(c[0], c[1], c[2], c[3], fillet);
        }
        Some(RectShape::Squircle) => {
            b = b.r(item_r).squircle();
        }
        _ => {
            b = b.r(item_r);
            if let Some(c) = style.item_corner_radii {
                b = b.r_corners(c[0], c[1], c[2], c[3]);
            }
        }
    }
    b.clicked()
}

fn render_default_dropdown_item(
    ui: &mut UiContext,
    opt: &str,
    fg: Color,
    is_sel: bool,
    style: &DropdownStyle,
) {
    if let Some(ind_col) = style.selected_indicator {
        let ind_h = style.font_size.unwrap_or(ui.theme.font_size).max(10.0);
        if is_sel {
            ui.txt("").w(3.0).h(ind_h).bg(ind_col).r(1.5);
        } else {
            ui.txt("").w(3.0).h(ind_h);
        }
    }
    let mut t = ui.txt(opt).fg(fg);
    if let Some(sz) = style.font_size {
        t = t.sz(sz);
    }
    if let Some(ref fam) = style.font_family {
        t = t.font(fam.as_str());
    }
    if let Some(align) = style.item_align {
        t = t.align(align).grow(1.0);
    } else if style.selected_indicator.is_some() {
        t = t.grow(1.0);
    }
    let _ = t;
}

impl UiContext {
    /// Stateless themed toggle switch with spring-animated thumb.
    ///
    /// For custom dimensions or track/thumb colors, configure via [`Toggle::new`].
    pub fn toggle(&mut self, label: &str, on: &mut bool) -> StyleBuilder<'_> {
        Toggle::new(label, on).show(self)
    }

    /// Stateless checkbox with vector checkmark.
    ///
    /// For indeterminate state, custom box size, or colors, configure via [`Checkbox::new`].
    pub fn checkbox(&mut self, label: &str, checked: &mut bool) -> StyleBuilder<'_> {
        Checkbox::new(label, checked).show(self)
    }

    /// Stateless horizontal slider over `range`.
    ///
    /// For step snapping, vertical orientation, compact mode, double-click reset, or custom track/fill
    /// colors, configure via [`Slider::new`].
    pub fn slider(
        &mut self,
        label: &str,
        value: &mut f32,
        range: RangeInclusive<f32>,
    ) -> StyleBuilder<'_> {
        Slider::new(label, value, range).show(self)
    }

    /// Interactive keybind capture button. Returns a customizable `StyleBuilder` (with `.changed()`).
    ///
    /// For custom button dimensions, colors, or card [`crate::ui::context::BoxStyle`], configure via [`super::builders::Keybind::new`].
    pub fn keybind(&mut self, label: &str, key: &mut Key) -> StyleBuilder<'_> {
        super::builders::Keybind::new(label, key).show(self)
    }

    /// Interactive chorded shortcut capture button (`Ctrl`/`Shift`/`Alt`/`Super` + `Key`).
    /// Returns a customizable `StyleBuilder` (with `.changed()`).
    ///
    /// For custom button dimensions, colors, or card [`crate::ui::context::BoxStyle`], configure via [`super::builders::KeybindChord::new`].
    pub fn keybind_chord(
        &mut self,
        label: &str,
        mods: &mut Modifiers,
        key: &mut Key,
    ) -> StyleBuilder<'_> {
        super::builders::KeybindChord::new(label, mods, key).show(self)
    }

    /// Dropdown selector rendering its popup menu in the deferred global `overlay` pass.
    ///
    /// Returns a `StyleBuilder` targeting the trigger button so callers can customize `.w()`,
    /// `.h()`, `.bg()`, `.fg()`, `.bd()`, `.r()`, `.enabled()`, or check `.changed()`.
    pub fn dropdown(
        &mut self,
        id_label: &str,
        selected: &mut usize,
        options: &[&str],
    ) -> StyleBuilder<'_> {
        self.dropdown_styled(id_label, selected, options, &DropdownStyle::default())
    }

    /// Dropdown selector with customizable popup menu styling via [`DropdownStyle`].
    ///
    /// Returns a `StyleBuilder` targeting the trigger button (`.w()`, `.h()`, `.bg()`, `.fg()`,
    /// `.bd()`, `.r()`, `.bevel_rounded()`, `.enabled()`, `.changed()`).
    pub fn dropdown_styled(
        &mut self,
        id_label: &str,
        selected: &mut usize,
        options: &[&str],
        style: &DropdownStyle,
    ) -> StyleBuilder<'_> {
        let item_fg = style.item_fg.unwrap_or(self.theme.text);
        let sel_fg = style.selected_fg.unwrap_or(self.theme.on_primary);
        self.dropdown_with(id_label, selected, options, style, |ui, _i, opt, is_sel| {
            let fg = if is_sel { sel_fg } else { item_fg };
            render_default_dropdown_item(ui, opt, fg, is_sel, style);
        })
    }

    /// Dropdown selector with customizable popup styling and custom item row rendering.
    ///
    /// `item_fn(ui, index, label, is_selected)` populates the interior of each clickable option row.
    pub fn dropdown_with<F>(
        &mut self,
        id_label: &str,
        selected: &mut usize,
        options: &[&str],
        style: &DropdownStyle,
        mut item_fn: F,
    ) -> StyleBuilder<'_>
    where
        F: FnMut(&mut UiContext, usize, &str, bool),
    {
        let id = self.ids.id(id_label);
        let disabled_prev = self.prev_disabled_ids.contains(&id);
        let mut changed = false;
        let current_label = options.get(*selected).copied().unwrap_or("Select");
        let text_col = self.theme.text;
        let surface_alt = self.theme.surface_alt;
        let border = self.theme.border;

        self.ids.push_u64(id.0);
        let radius = self.theme.radius;
        let trig_resp = self
            .btn_with("__dropdown_trig__", |ui| {
                let mut t = ui.txt(current_label).fg(text_col);
                if let Some(sz) = style.font_size {
                    t = t.sz(sz);
                }
                if let Some(ref fam) = style.font_family {
                    t = t.font(fam.as_str());
                }
                let _ = t;
                emit_chevron_icon(ui, "__dd_chev__", ChevronDir::Down, 12.0, text_col);
            })
            .bg(surface_alt)
            .fg(text_col)
            .bd(1.0, border)
            .r(radius);
        let trig_id = trig_resp.id();
        let trigger_btn_id = trig_id;
        let trig_clicked_raw = trig_resp.clicked();
        let open_commit_key = self.open_dropdown_id == Some(id)
            && self.activated_id == Some(trigger_btn_id)
            && self.clicked_id != Some(trigger_btn_id);
        let trigger_clicked = !disabled_prev && !open_commit_key && trig_clicked_raw;
        let trig_node_idx = self
            .nodes
            .iter()
            .rposition(|n| n.id == trig_id)
            .unwrap_or(0);
        self.nodes[trig_node_idx].label = String::from(current_label);
        self.ids.pop_id();

        if trigger_clicked {
            self.open_dropdown_id = if self.open_dropdown_id == Some(id) {
                None
            } else {
                self.combobox_highlight
                    .insert(id, (*selected).min(options.len().saturating_sub(1)));
                Some(id)
            };
        }

        if self.open_dropdown_id == Some(id) {
            self.ids.push_u64(id.0);
            let popup_id = self.ids.id("__dropdown_popup__");
            self.ids.pop_id();
            if self.overlay_should_dismiss(popup_id) || disabled_prev {
                self.open_dropdown_id = None;
            } else {
                let mut kb_selected: Option<usize> = None;
                if !options.is_empty() && !trigger_clicked {
                    let hl = self
                        .combobox_highlight
                        .entry(id)
                        .or_insert_with(|| (*selected).min(options.len().saturating_sub(1)));
                    if *hl >= options.len() {
                        *hl = 0;
                    }
                    match self.last_key_pressed {
                        Some(Key::Down) => {
                            *hl = (*hl + 1) % options.len();
                        }
                        Some(Key::Up) => {
                            *hl = if *hl == 0 { options.len() - 1 } else { *hl - 1 };
                        }
                        Some(Key::Home) => *hl = 0,
                        Some(Key::End) => *hl = options.len() - 1,
                        Some(Key::Enter | Key::Space) => {
                            kb_selected = Some(*hl);
                        }
                        Some(Key::Char(ch)) if !ch.is_control() => {
                            let target = ch.to_ascii_lowercase();
                            let start = (*hl + 1) % options.len();
                            for offset in 0..options.len() {
                                let cand = (start + offset) % options.len();
                                if options[cand]
                                    .chars()
                                    .next()
                                    .is_some_and(|c| c.to_ascii_lowercase() == target)
                                {
                                    *hl = cand;
                                    break;
                                }
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(idx) = kb_selected {
                    if *selected != idx {
                        *selected = idx;
                        changed = true;
                    }
                    self.open_dropdown_id = None;
                } else {
                    let hl_idx = self.combobox_highlight.get(&id).copied();

                    let trig_rect = self
                        .prev_rects
                        .get(&trigger_btn_id)
                        .copied()
                        .unwrap_or(Rect::new(0.0, 0.0, 160.0, 32.0));
                    let theme = self.theme;
                    let item_bg = style.item_bg.unwrap_or(theme.surface_alt);
                    let sel_bg = style.selected_bg.unwrap_or(theme.primary);
                    let hl_bg = style
                        .highlight_bg
                        .or(style.item_hover_bg)
                        .unwrap_or(theme.border);
                    let item_fg = style.item_fg.unwrap_or(theme.text);
                    let sel_fg = style.selected_fg.unwrap_or(theme.on_primary);
                    let pad = style.padding.unwrap_or(6.0);
                    let gap = style.gap.unwrap_or(4.0);

                    let min_w = style.min_width.unwrap_or(160.0);
                    let raw_w = style.width.unwrap_or_else(|| trig_rect.w.max(min_w));
                    let menu_w = raw_w.min((self.viewport_w - 16.0).max(80.0));
                    let row_h = style.item_height.unwrap_or(30.0) + gap;
                    let content_h = (options.len() as f32) * row_h;
                    let capped_content_h =
                        style.max_height.map_or(content_h, |mh| content_h.min(mh));
                    let est_menu_h = self
                        .prev_rects
                        .get(&popup_id)
                        .map_or(capped_content_h + pad * 2.0 + 4.0, |r| r.h);
                    let menu_x = trig_rect
                        .x
                        .min((self.viewport_w - menu_w - 8.0).max(0.0))
                        .max(0.0);
                    let menu_y = if trig_rect.y + trig_rect.h + 4.0 + est_menu_h > self.viewport_h
                        && trig_rect.y > est_menu_h + 8.0
                    {
                        (trig_rect.y - est_menu_h - 4.0).max(0.0)
                    } else {
                        trig_rect.y + trig_rect.h + 4.0
                    };

                    let mut next_selected: Option<usize> = None;
                    let use_left_justify =
                        style.selected_indicator.is_some() || style.item_align.is_some();
                    let mut render_items = |ui: &mut UiContext| {
                        for (i, &opt) in options.iter().enumerate() {
                            ui.ids.push_u64(i as u64);
                            let is_sel = i == *selected;
                            let is_hl = hl_idx == Some(i) && !is_sel;
                            let bg = if is_sel {
                                sel_bg
                            } else if is_hl {
                                hl_bg
                            } else {
                                item_bg
                            };
                            let hover_bg = if is_sel {
                                style.selected_hover_bg
                            } else {
                                style.item_hover_bg
                            };
                            let fg = if is_sel { sel_fg } else { item_fg };
                            let mut btn = ui.btn_with(opt, |ui| {
                                item_fn(ui, i, opt, is_sel);
                            });
                            if use_left_justify {
                                btn = btn.justify_start();
                            }
                            if apply_popup_item_style(btn, style, bg, hover_bg, fg, is_sel) {
                                next_selected = Some(i);
                            }
                            ui.ids.pop_id();
                        }
                    };

                    let ov = self.build_container_overlay_with_id(
                        "__dropdown_popup__",
                        popup_id,
                        |ui| {
                            ui.ids.push_u64(id.0);
                            if let Some(mh) = style.max_height {
                                ui.scroll("__dropdown_list__", |ui| {
                                    render_items(ui);
                                })
                                .max_h(mh)
                                .gap(gap);
                            } else {
                                render_items(ui);
                            }
                            ui.ids.pop_id();
                        },
                    );
                    ov.ui.nodes[ov.node_idx].role = Role::Menu;
                    ov.ui.nodes[ov.node_idx].hit_testable = true;
                    apply_popup_container_style(ov, style, &theme, menu_x, menu_y, menu_w);

                    if let Some(idx) = next_selected {
                        *selected = idx;
                        self.open_dropdown_id = None;
                        changed = true;
                    } else {
                        self.register_overlay(OverlayEntry {
                            id: popup_id,
                            kind: OverlayKind::Popup,
                            bounds: self
                                .prev_rects
                                .get(&popup_id)
                                .copied()
                                .unwrap_or(Rect::ZERO),
                            trigger_rect: trig_rect,
                            trap_focus: false,
                            dismiss_on_outside_click: true,
                            dismiss_on_escape: true,
                        });
                    }
                }
            }
        }

        StyleBuilder {
            ui: self,
            node_idx: trig_node_idx,
            changed,
        }
    }

    /// Stateless single radio button option. Returns `StyleBuilder` with `.changed()` when clicked/activated.
    pub fn radio(&mut self, label: &str, selected: bool) -> StyleBuilder<'_> {
        Radio::new(label, selected).show(self)
    }

    /// Vertical radio button group with Up/Down keyboard navigation. Returns `StyleBuilder` with `.changed()`.
    ///
    /// For horizontal layout, custom gap, or ring/dot styling, configure via [`super::builders::RadioGroup::new`].
    pub fn radio_group(
        &mut self,
        id_label: &str,
        selected: &mut usize,
        options: &[&str],
    ) -> StyleBuilder<'_> {
        super::builders::RadioGroup::new(id_label, selected, options).show(self)
    }

    /// Searchable combobox dropdown filtering `options` live by `query`. Returns `StyleBuilder` with `.changed()`.
    pub fn combobox(
        &mut self,
        id_label: &str,
        selected: &mut usize,
        query: &mut TextEditState,
        options: &[&str],
    ) -> StyleBuilder<'_> {
        self.combobox_styled(
            id_label,
            selected,
            query,
            options,
            &DropdownStyle::default(),
        )
    }

    /// Searchable combobox dropdown with customizable popup menu styling via [`DropdownStyle`].
    pub fn combobox_styled(
        &mut self,
        id_label: &str,
        selected: &mut usize,
        query: &mut TextEditState,
        options: &[&str],
        style: &DropdownStyle,
    ) -> StyleBuilder<'_> {
        let item_fg = style.item_fg.unwrap_or(self.theme.text);
        let sel_fg = style.selected_fg.unwrap_or(self.theme.on_primary);
        self.combobox_with(
            id_label,
            selected,
            query,
            options,
            style,
            |ui, _orig_idx, opt, is_sel, _is_hl| {
                let fg = if is_sel { sel_fg } else { item_fg };
                render_default_dropdown_item(ui, opt, fg, is_sel, style);
            },
        )
    }

    /// Searchable combobox dropdown with customizable popup styling and custom item row rendering.
    ///
    /// `item_fn(ui, orig_index, label, is_selected, is_highlighted)` populates each clickable option row.
    pub fn combobox_with<F>(
        &mut self,
        id_label: &str,
        selected: &mut usize,
        query: &mut TextEditState,
        options: &[&str],
        style: &DropdownStyle,
        mut item_fn: F,
    ) -> StyleBuilder<'_>
    where
        F: FnMut(&mut UiContext, usize, &str, bool, bool),
    {
        let id = self.ids.id(id_label);
        let disabled_prev = self.prev_disabled_ids.contains(&id);
        let mut changed = false;

        self.ids.push_u64(id.0);
        let input_id = self.ids.id("__combobox_input__");
        let toggle_btn_id = self.ids.id("__combo_toggle__");
        self.ids.pop_id();

        let placeholder_txt = options
            .get(*selected)
            .copied()
            .unwrap_or("Search...")
            .to_owned();
        let surface_alt = self.theme.surface_alt;
        let text_col = self.theme.text;
        let border = self.theme.border;
        let radius = self.theme.radius;

        let mut input_changed = false;
        let mut toggle_clicked = false;
        let combo_builder = self.container_with_id(AxisKind::Row, id_label, id, |ui| {
            let (input_idx, chg, _) = ui.text_input_node(
                "__combobox_input__",
                query,
                false,
                false,
                true,
                false,
                !disabled_prev,
            );
            ui.extra_mut(input_idx).placeholder = Some(placeholder_txt);
            ui.nodes[input_idx].style.grow = 1.0;
            if let Some(sz) = style.font_size {
                ui.nodes[input_idx].style.font_size = Some(sz);
            }
            if let Some(ref fam) = style.font_family {
                ui.extra_mut(input_idx).font_family = Some(fam.clone());
            }
            input_changed = chg;
            if ui
                .btn_with("__combo_toggle__", |ui| {
                    emit_chevron_icon(ui, "__combo_chev__", ChevronDir::Down, 12.0, text_col);
                })
                .w(28.0)
                .px(0.0)
                .justify_center()
                .bg(surface_alt)
                .fg(text_col)
                .bd(1.0, border)
                .r(radius)
                .clicked()
            {
                toggle_clicked = true;
            }
        });
        let combo_node_idx = combo_builder.node_idx;
        combo_builder.gap(4.0).w(220.0);

        self.ids.push_u64(id.0);
        let popup_id = self.ids.id("__combobox_popup__");
        self.ids.pop_id();

        if input_changed {
            self.open_combobox_id = Some(id);
            self.combobox_highlight.insert(id, 0);
        }
        if !disabled_prev
            && (self.just_pressed_id == Some(input_id)
                || (self.focused_id == Some(input_id)
                    && matches!(self.last_key_pressed, Some(Key::Down | Key::Up))))
        {
            self.open_combobox_id = Some(id);
        }
        if !disabled_prev && (toggle_clicked || self.clicked_id == Some(toggle_btn_id)) {
            self.open_combobox_id = if self.open_combobox_id == Some(id) {
                None
            } else {
                self.focused_id = Some(input_id);
                Some(id)
            };
        }

        let needle = query.text().to_ascii_lowercase();
        let filtered: Vec<(usize, &str)> = options
            .iter()
            .enumerate()
            .filter(|(_, opt)| needle.is_empty() || opt.to_ascii_lowercase().contains(&needle))
            .map(|(i, &o)| (i, o))
            .collect();

        if self.open_combobox_id == Some(id) {
            if self.overlay_should_dismiss(popup_id) || disabled_prev {
                self.open_combobox_id = None;
            } else {
                if !filtered.is_empty() && self.focused_id == Some(input_id) {
                    let hl = self.combobox_highlight.entry(id).or_insert(0);
                    if *hl >= filtered.len() {
                        *hl = 0;
                    }
                    match self.last_key_pressed {
                        Some(Key::Down) => *hl = (*hl + 1) % filtered.len(),
                        Some(Key::Up) => {
                            *hl = if *hl == 0 {
                                filtered.len() - 1
                            } else {
                                *hl - 1
                            };
                        }
                        Some(Key::Enter) => {
                            let (orig_idx, _) = filtered[*hl];
                            if *selected != orig_idx {
                                *selected = orig_idx;
                                changed = true;
                            }
                            query.set_text("");
                            self.open_combobox_id = None;
                        }
                        _ => {}
                    }
                }

                if self.open_combobox_id == Some(id) {
                    let trig_rect = self
                        .prev_rects
                        .get(&id)
                        .or_else(|| self.prev_rects.get(&input_id))
                        .copied()
                        .unwrap_or(Rect::new(0.0, 0.0, 220.0, 34.0));
                    let theme = self.theme;
                    let item_bg = style.item_bg.unwrap_or(theme.surface_alt);
                    let sel_bg = style.selected_bg.unwrap_or(theme.primary);
                    let hl_bg = style
                        .highlight_bg
                        .or(style.item_hover_bg)
                        .unwrap_or(theme.border);
                    let item_fg = style.item_fg.unwrap_or(theme.text);
                    let sel_fg = style.selected_fg.unwrap_or(theme.on_primary);
                    let muted = theme.text_muted;
                    let pad = style.padding.unwrap_or(6.0);
                    let gap = style.gap.unwrap_or(4.0);
                    let max_h = style.max_height.unwrap_or(210.0);
                    let hl_idx = self.combobox_highlight.get(&id).copied().unwrap_or(0);

                    let min_w = style.min_width.unwrap_or(180.0);
                    let raw_w = style.width.unwrap_or_else(|| trig_rect.w.max(min_w));
                    let menu_w = raw_w.min((self.viewport_w - 16.0).max(80.0));
                    let row_h = style.item_height.unwrap_or(30.0) + gap;
                    let est_h = self.prev_rects.get(&popup_id).map_or(
                        ((filtered.len().max(1) as f32) * row_h).min(max_h) + pad * 2.0 + 4.0,
                        |r| r.h,
                    );
                    let menu_x = trig_rect
                        .x
                        .min((self.viewport_w - menu_w - 8.0).max(0.0))
                        .max(0.0);
                    let menu_y = if trig_rect.y + trig_rect.h + 4.0 + est_h > self.viewport_h
                        && trig_rect.y > est_h + 8.0
                    {
                        (trig_rect.y - est_h - 4.0).max(0.0)
                    } else {
                        trig_rect.y + trig_rect.h + 4.0
                    };

                    let mut next_selected: Option<usize> = None;
                    let use_left_justify =
                        style.selected_indicator.is_some() || style.item_align.is_some();
                    let ov = self.build_container_overlay_with_id(
                        "__combobox_popup__",
                        popup_id,
                        |ui| {
                            ui.ids.push_u64(id.0);
                            if filtered.is_empty() {
                                let mut empty = ui
                                    .txt("No matches")
                                    .sz(style.font_size.unwrap_or(12.0))
                                    .fg(muted)
                                    .px(8.0)
                                    .py(6.0);
                                if let Some(ref fam) = style.font_family {
                                    empty = empty.font(fam.as_str());
                                }
                                let _ = empty;
                            } else {
                                ui.scroll("__combobox_list__", |ui| {
                                    for (fi, &(orig_idx, opt)) in filtered.iter().enumerate() {
                                        ui.ids.push_u64(orig_idx as u64);
                                        let is_sel = orig_idx == *selected;
                                        let is_hl = fi == hl_idx;
                                        let bg = if is_sel {
                                            sel_bg
                                        } else if is_hl {
                                            hl_bg
                                        } else {
                                            item_bg
                                        };
                                        let hover_bg = if is_sel {
                                            style.selected_hover_bg
                                        } else {
                                            style.item_hover_bg
                                        };
                                        let fg = if is_sel { sel_fg } else { item_fg };
                                        let mut btn = ui.btn_with(opt, |ui| {
                                            item_fn(ui, orig_idx, opt, is_sel, is_hl);
                                        });
                                        if use_left_justify {
                                            btn = btn.justify_start();
                                        }
                                        if apply_popup_item_style(
                                            btn, style, bg, hover_bg, fg, is_sel,
                                        ) {
                                            next_selected = Some(orig_idx);
                                        }
                                        ui.ids.pop_id();
                                    }
                                })
                                .max_h(max_h)
                                .gap(gap);
                            }
                            ui.ids.pop_id();
                        },
                    );
                    ov.ui.nodes[ov.node_idx].role = Role::Menu;
                    ov.ui.nodes[ov.node_idx].hit_testable = true;
                    apply_popup_container_style(ov, style, &theme, menu_x, menu_y, menu_w);

                    if let Some(orig_idx) = next_selected {
                        if *selected != orig_idx {
                            *selected = orig_idx;
                            changed = true;
                        }
                        query.set_text("");
                        self.open_combobox_id = None;
                    } else {
                        self.register_overlay(OverlayEntry {
                            id: popup_id,
                            kind: OverlayKind::Popup,
                            bounds: self
                                .prev_rects
                                .get(&popup_id)
                                .copied()
                                .unwrap_or(Rect::ZERO),
                            trigger_rect: trig_rect,
                            trap_focus: false,
                            dismiss_on_outside_click: true,
                            dismiss_on_escape: true,
                        });
                    }
                }
            }
        }

        StyleBuilder {
            ui: self,
            node_idx: combo_node_idx,
            changed,
        }
    }

    /// Validated numeric input with `-` / `+` stepper buttons, drag-to-scrub, and keyboard arrow support.
    ///
    /// For generic integer/float types (`i32`, `u32`, `f64`, etc.), prefix/suffix, or custom drag speed,
    /// configure via [`NumberInput::new`].
    pub fn number_input(
        &mut self,
        id_label: &str,
        value: &mut f32,
        step: f32,
        range: RangeInclusive<f32>,
    ) -> StyleBuilder<'_> {
        NumberInput::new(id_label, value, range)
            .step(step)
            .show(self)
    }

    /// Dual-thumb horizontal range slider (`low <= high`) over `range`.
    ///
    /// For step snapping, compact mode, or custom colors/dimensions, configure via [`RangeSlider::new`].
    pub fn range_slider(
        &mut self,
        label: &str,
        low: &mut f32,
        high: &mut f32,
        range: RangeInclusive<f32>,
    ) -> StyleBuilder<'_> {
        RangeSlider::new(label, low, high, range).show(self)
    }

    /// Interactive RGBA / HSV color picker swatch with overlay SV plane, hue/alpha sliders, and hex input.
    ///
    /// For popover geometry, alpha bar visibility, or visual overrides, configure via [`ColorPicker::new`].
    pub fn color_picker(&mut self, id_label: &str, color: &mut Color) -> StyleBuilder<'_> {
        self.color_picker_styled(
            id_label,
            color,
            &super::builders::ColorPickerStyle::default(),
        )
    }

    pub(super) fn color_picker_styled(
        &mut self,
        id_label: &str,
        color: &mut Color,
        style: &super::builders::ColorPickerStyle,
    ) -> StyleBuilder<'_> {
        let id = self.ids.id(id_label);
        let disabled_prev = self.prev_disabled_ids.contains(&id);
        let mut changed = false;
        let current = *color;
        let show_alpha = style.show_alpha.unwrap_or(true);
        let hex_label = if !show_alpha || current.a == 255 {
            format!("#{:02X}{:02X}{:02X}", current.r, current.g, current.b)
        } else {
            format!(
                "#{:02X}{:02X}{:02X}{:02X}",
                current.r, current.g, current.b, current.a
            )
        };

        let surface = self.theme.surface;
        let surface_alt = self.theme.surface_alt;
        let border = self.theme.border;
        let text_col = self.theme.text;
        let radius = self.theme.radius;
        let (swatch_w, swatch_h) = style
            .swatch_size
            .map(|s| {
                let sz = s.max(8.0);
                (sz, sz)
            })
            .unwrap_or((20.0, 16.0));

        let mut swatch_clicked = false;
        let builder = self.container_with_id(AxisKind::Row, id_label, id, |ui| {
            let mut btn = ui.btn_with("__color_swatch__", |ui| {
                ui.txt("")
                    .w(swatch_w)
                    .h(swatch_h)
                    .bg(current)
                    .bd(1.0, border)
                    .r(4.0);
                ui.txt(&hex_label).mono().sz(12.0).fg(text_col);
            });
            btn = btn
                .px(8.0)
                .py(5.0)
                .gap(8.0)
                .bg(surface_alt)
                .bd(1.0, border)
                .r(radius);
            if !disabled_prev && btn.clicked() {
                swatch_clicked = true;
            }
        });
        let trigger_idx = builder.node_idx;
        if swatch_clicked {
            builder.ui.open_picker_id = if builder.ui.open_picker_id == Some(id) {
                None
            } else {
                let hsv = rgb_to_hsv(current);
                builder.ui.color_picker_hsv.insert(id, hsv);
                Some(id)
            };
        }

        if self.open_picker_id == Some(id) {
            self.ids.push_u64(id.0);
            let pop_id = self.ids.id("__color_popover__");
            self.ids.pop_id();
            if self.overlay_should_dismiss(pop_id) || disabled_prev {
                self.open_picker_id = None;
            } else {
                let trig_rect = self
                    .prev_rects
                    .get(&id)
                    .copied()
                    .unwrap_or(Rect::new(0.0, 0.0, 140.0, 30.0));
                let mut hsv = self
                    .color_picker_hsv
                    .get(&id)
                    .copied()
                    .unwrap_or_else(|| rgb_to_hsv(current));

                self.ids.push_u64(id.0);
                self.ids.push_u64(pop_id.0);
                let sv_id = self.ids.id("__color_sv__");
                let hue_id = self.ids.id("__color_hue__");
                let alpha_id = self.ids.id("__color_alpha__");
                let hex_id = self.ids.id("__color_hex__");
                let _ = self.ids.register_interactive(sv_id);
                let _ = self.ids.register_interactive(hue_id);
                if show_alpha {
                    let _ = self.ids.register_interactive(alpha_id);
                }
                self.ids.pop_id();
                self.ids.pop_id();

                if let Some([px, py]) = self.pointer_pos {
                    if self.just_pressed_id == Some(sv_id) || self.pressed_id == Some(sv_id) {
                        if let Some(r) = self.prev_rects.get(&sv_id).copied() {
                            hsv[1] = ((px - r.x) / r.w.max(1.0)).clamp(0.0, 1.0);
                            hsv[2] = (1.0 - (py - r.y) / r.h.max(1.0)).clamp(0.0, 1.0);
                            let next = hsv_to_rgb(hsv[0], hsv[1], hsv[2], current.a);
                            if next != *color {
                                *color = next;
                                changed = true;
                            }
                        }
                    } else if self.just_pressed_id == Some(hue_id)
                        || self.pressed_id == Some(hue_id)
                    {
                        if let Some(r) = self.prev_rects.get(&hue_id).copied() {
                            hsv[0] = ((px - r.x) / r.w.max(1.0)).clamp(0.0, 1.0) * 360.0;
                            let next = hsv_to_rgb(hsv[0], hsv[1], hsv[2], current.a);
                            if next != *color {
                                *color = next;
                                changed = true;
                            }
                        }
                    } else if show_alpha
                        && (self.just_pressed_id == Some(alpha_id)
                            || self.pressed_id == Some(alpha_id))
                    {
                        if let Some(r) = self.prev_rects.get(&alpha_id).copied() {
                            let a =
                                (((px - r.x) / r.w.max(1.0)).clamp(0.0, 1.0) * 255.0).round() as u8;
                            let next = Color::rgba(color.r, color.g, color.b, a);
                            if next != *color {
                                *color = next;
                                changed = true;
                            }
                        }
                    }
                }
                self.color_picker_hsv.insert(id, hsv);

                let mut hex_state = self
                    .widget_text_states
                    .remove(&hex_id)
                    .unwrap_or_else(|| TextEditState::with_text(&hex_label));
                if self.focused_id != Some(hex_id) || changed {
                    let updated_hex = if show_alpha {
                        format!(
                            "#{:02X}{:02X}{:02X}{:02X}",
                            color.r, color.g, color.b, color.a
                        )
                    } else {
                        format!("#{:02X}{:02X}{:02X}", color.r, color.g, color.b)
                    };
                    if hex_state.text() != updated_hex {
                        hex_state.set_text(&updated_hex);
                    }
                }

                // Smooth analytic GPU gradient SV plane, 6-stop Hue bar, and optional checkerboard Alpha bar.
                let pad = 12.0_f32;
                let (pop_w, inner_w) = if let Some(w) = style.popover_width {
                    let pw = w.max(120.0);
                    (pw, (pw - pad * 2.0).max(80.0))
                } else {
                    let iw = style.sv_size.map_or(180.0, |s| s.max(64.0));
                    (iw + pad * 2.0, iw)
                };
                let sv_w = inner_w;
                let sv_h = style.sv_size.map_or(120.0, |s| s.max(48.0));
                let pure_hue = hsv_to_rgb(hsv[0], 1.0, 1.0, 255);
                let hx = (hsv[1] * sv_w - 5.0).clamp(-3.0, sv_w - 7.0);
                let hy = ((1.0 - hsv[2]) * sv_h - 5.0).clamp(-3.0, sv_h - 7.0);

                let hue_w = inner_w;
                let hue_h = style.bar_height.map_or(14.0, |h| h.max(6.0));
                let hue_x = ((hsv[0] / 360.0) * hue_w - 3.0).clamp(-1.0, hue_w - 5.0);
                let alpha_x = ((f32::from(color.a) / 255.0) * hue_w - 3.0).clamp(-1.0, hue_w - 5.0);
                let col_opaque = Color::rgba(color.r, color.g, color.b, 255);
                let col_trans = Color::rgba(color.r, color.g, color.b, 0);

                let pop_bg = style.popover_bg.unwrap_or(surface);
                let (pop_bd_w, pop_bd_col) = style.popover_bd.unwrap_or((1.0, border));
                let pop_radius = style.popover_radius.unwrap_or(radius);
                let (pop_shadow_blur, pop_shadow_col) = style
                    .popover_shadow
                    .unwrap_or((14.0, Color::rgba(0, 0, 0, 130)));

                let clicked_outside = if let (Some([px, py]), Some(pr)) =
                    (self.just_pressed_pos, self.prev_rects.get(&pop_id).copied())
                {
                    !pr.contains(px, py) && !trig_rect.contains(px, py)
                } else {
                    false
                };

                let mut hex_changed = false;
                let est_pop_h = sv_h + hue_h * (if show_alpha { 2.0 } else { 1.0 }) + 82.0;
                let pop_y = if trig_rect.y + trig_rect.h + est_pop_h > self.viewport_h
                    && trig_rect.y > est_pop_h + 5.0
                {
                    (trig_rect.y - est_pop_h).max(4.0)
                } else {
                    trig_rect.y + trig_rect.h + 4.0
                };

                let pop_builder =
                    self.build_container_overlay_with_id("__color_popover__", pop_id, |ui| {
                        // Smooth 2D SV gradient plane (horizontal White->Hue + vertical Transparent->Black).
                        let sv_box =
                            ui.container_with_id(AxisKind::ZStack, "ColorSV", sv_id, |ui| {
                                ui.txt("")
                                    .w(sv_w)
                                    .h(sv_h)
                                    .bg_grad(Color::WHITE, pure_hue, 0.0)
                                    .r(4.0);
                                ui.txt("")
                                    .w(sv_w)
                                    .h(sv_h)
                                    .bg_grad(Color::rgba(0, 0, 0, 0), Color::BLACK, 90.0)
                                    .r(4.0);
                                ui.txt("")
                                    .w(10.0)
                                    .h(10.0)
                                    .bg(Color::TRANSPARENT)
                                    .bd(2.0, Color::WHITE)
                                    .circle()
                                    .offset(hx, hy);
                            });
                        let sv_idx = sv_box.node_idx;
                        sv_box.ui.nodes[sv_idx].hit_testable = true;
                        sv_box.ui.nodes[sv_idx].is_overlay = true;
                        sv_box.w(sv_w).h(sv_h).r(4.0).bd(1.0, border).clip();

                        // Smooth 6-stop Hue spectrum bar.
                        let hue_stops = [
                            Color::rgb(255, 0, 0),
                            Color::rgb(255, 255, 0),
                            Color::rgb(0, 255, 0),
                            Color::rgb(0, 255, 255),
                            Color::rgb(0, 0, 255),
                            Color::rgb(255, 0, 255),
                            Color::rgb(255, 0, 0),
                        ];
                        let seg_w = hue_w / 6.0;
                        let hue_box =
                            ui.container_with_id(AxisKind::ZStack, "ColorHue", hue_id, |ui| {
                                ui.row(|ui| {
                                    for i in 0..6 {
                                        ui.txt("").w(seg_w).h(hue_h).bg_grad(
                                            hue_stops[i],
                                            hue_stops[i + 1],
                                            0.0,
                                        );
                                    }
                                })
                                .w(hue_w)
                                .h(hue_h)
                                .r(4.0)
                                .clip();
                                ui.txt("")
                                    .w(6.0)
                                    .h(hue_h)
                                    .bg(Color::WHITE)
                                    .bd(1.0, Color::rgba(0, 0, 0, 160))
                                    .r(3.0)
                                    .offset(hue_x, 0.0);
                            });
                        let hue_idx = hue_box.node_idx;
                        hue_box.ui.nodes[hue_idx].hit_testable = true;
                        hue_box.ui.nodes[hue_idx].is_overlay = true;
                        hue_box.w(hue_w).h(hue_h).r(4.0).bd(1.0, border).clip();

                        // Smooth checkerboard-backed Alpha gradient bar (when enabled).
                        if show_alpha {
                            let alpha_box = ui.container_with_id(
                                AxisKind::ZStack,
                                "ColorAlpha",
                                alpha_id,
                                |ui| {
                                    let cells = 18usize;
                                    let cell_w = hue_w / cells as f32;
                                    ui.col(|ui| {
                                        for row_i in 0..2 {
                                            ui.row(|ui| {
                                                for col_i in 0..cells {
                                                    let light = (row_i + col_i) % 2 == 0;
                                                    let c = if light {
                                                        Color::rgb(200, 204, 212)
                                                    } else {
                                                        Color::rgb(130, 136, 148)
                                                    };
                                                    ui.txt("").w(cell_w).h(hue_h * 0.5).bg(c);
                                                }
                                            })
                                            .w(hue_w)
                                            .h(hue_h * 0.5);
                                        }
                                    })
                                    .w(hue_w)
                                    .h(hue_h);
                                    ui.txt("")
                                        .w(hue_w)
                                        .h(hue_h)
                                        .bg_grad(col_trans, col_opaque, 0.0);
                                    ui.txt("")
                                        .w(6.0)
                                        .h(hue_h)
                                        .bg(Color::WHITE)
                                        .bd(1.0, Color::rgba(0, 0, 0, 160))
                                        .r(3.0)
                                        .offset(alpha_x, 0.0);
                                },
                            );
                            let alpha_idx = alpha_box.node_idx;
                            alpha_box.ui.nodes[alpha_idx].hit_testable = true;
                            alpha_box.ui.nodes[alpha_idx].is_overlay = true;
                            alpha_box.w(hue_w).h(hue_h).r(4.0).bd(1.0, border).clip();
                        }

                        let (h_idx, tc, _) = ui.text_input_node(
                            "__color_hex__",
                            &mut hex_state,
                            false,
                            false,
                            true,
                            false,
                            true,
                        );
                        ui.nodes[h_idx].style.width = Some(inner_w);
                        ui.nodes[h_idx].style.mono = true;
                        hex_changed = tc;
                    });
                let mut pop_b = pop_builder
                    .pos(trig_rect.x, pop_y)
                    .clamp_viewport()
                    .w(pop_w)
                    .p(pad)
                    .gap(8.0)
                    .bg(pop_bg)
                    .r(pop_radius);
                if pop_bd_w > 0.0 {
                    pop_b = pop_b.bd(pop_bd_w, pop_bd_col);
                }
                if pop_shadow_blur > 0.0 {
                    pop_b = pop_b.shadow(pop_shadow_blur, pop_shadow_col);
                }
                let _ = pop_b;

                if hex_changed {
                    if let Some(parsed) = parse_hex_color(&hex_state.text()) {
                        let parsed = if show_alpha {
                            parsed
                        } else {
                            Color::rgba(parsed.r, parsed.g, parsed.b, color.a)
                        };
                        if parsed != *color {
                            *color = parsed;
                            self.color_picker_hsv.insert(id, rgb_to_hsv(parsed));
                            changed = true;
                        }
                    }
                }
                self.widget_text_states.insert(hex_id, hex_state);
                if clicked_outside {
                    self.open_picker_id = None;
                } else {
                    self.register_overlay(OverlayEntry {
                        id: pop_id,
                        kind: OverlayKind::Popup,
                        bounds: self.prev_rects.get(&pop_id).copied().unwrap_or(Rect::ZERO),
                        trigger_rect: trig_rect,
                        trap_focus: false,
                        dismiss_on_outside_click: true,
                        dismiss_on_escape: true,
                    });
                }
            }
        }

        StyleBuilder {
            ui: self,
            node_idx: trigger_idx,
            changed,
        }
    }
}

fn parse_hex_color(raw: &str) -> Option<Color> {
    let hex = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    match hex.len() {
        6 => u32::from_str_radix(hex, 16).ok().map(Color::from_hex),
        8 => u32::from_str_radix(hex, 16).ok().map(Color::from_hex_rgba),
        _ => None,
    }
}

fn rgb_to_hsv(c: Color) -> [f32; 3] {
    let r = f32::from(c.r) / 255.0;
    let g = f32::from(c.g) / 255.0;
    let b = f32::from(c.b) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let h = if delta <= 1e-6 {
        0.0
    } else if (max - r).abs() <= 1e-6 {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() <= 1e-6 {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    let s = if max <= 1e-6 { 0.0 } else { delta / max };
    [h, s, max]
}

fn hsv_to_rgb(h: f32, s: f32, v: f32, a: u8) -> Color {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r1, g1, b1) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Color::rgba(
        ((r1 + m) * 255.0).round() as u8,
        ((g1 + m) * 255.0).round() as u8,
        ((b1 + m) * 255.0).round() as u8,
        a,
    )
}

pub(super) fn format_chord_name(mods: Modifiers, key: Key) -> String {
    let mut parts: Vec<&'static str> = Vec::with_capacity(4);
    if mods.ctrl {
        parts.push("Ctrl");
    }
    if mods.alt {
        parts.push("Alt");
    }
    if mods.shift {
        parts.push("Shift");
    }
    if mods.super_key {
        parts.push("Super");
    }
    let key_str = format_key_name(key);
    if parts.is_empty() {
        key_str
    } else {
        format!("{}+{}", parts.join("+"), key_str)
    }
}

pub(super) fn format_key_name(key: Key) -> String {
    match key {
        Key::Tab => String::from("Tab"),
        Key::Enter => String::from("Enter"),
        Key::Space => String::from("Space"),
        Key::Escape => String::from("Esc"),
        Key::Backspace => String::from("Backspace"),
        Key::Delete => String::from("Delete"),
        Key::Insert => String::from("Insert"),
        Key::Left => String::from("Left"),
        Key::Right => String::from("Right"),
        Key::Up => String::from("Up"),
        Key::Down => String::from("Down"),
        Key::Home => String::from("Home"),
        Key::End => String::from("End"),
        Key::PageUp => String::from("PageUp"),
        Key::PageDown => String::from("PageDown"),
        Key::F1 => String::from("F1"),
        Key::F2 => String::from("F2"),
        Key::F3 => String::from("F3"),
        Key::F4 => String::from("F4"),
        Key::F5 => String::from("F5"),
        Key::F6 => String::from("F6"),
        Key::F7 => String::from("F7"),
        Key::F8 => String::from("F8"),
        Key::F9 => String::from("F9"),
        Key::F10 => String::from("F10"),
        Key::F11 => String::from("F11"),
        Key::F12 => String::from("F12"),
        Key::Char(c) => c.to_uppercase().to_string(),
        Key::Other(code) => format!("Key({code})"),
    }
}
