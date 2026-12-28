use super::*;

/// Reusable, declarative box and typography style specification that can be applied to any widget
/// or container via `.apply(&style)`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoxStyle {
    /// Optional left padding in logical points.
    pub pad_l: Option<f32>,
    /// Optional right padding in logical points.
    pub pad_r: Option<f32>,
    /// Optional top padding in logical points.
    pub pad_t: Option<f32>,
    /// Optional bottom padding in logical points.
    pub pad_b: Option<f32>,
    /// Optional left margin in logical points.
    pub margin_l: Option<f32>,
    /// Optional right margin in logical points.
    pub margin_r: Option<f32>,
    /// Optional top margin in logical points.
    pub margin_t: Option<f32>,
    /// Optional bottom margin in logical points.
    pub margin_b: Option<f32>,
    /// Optional main-axis gap between children in logical points.
    pub gap: Option<f32>,
    /// Optional explicit width in logical points.
    pub width: Option<f32>,
    /// Optional explicit height in logical points.
    pub height: Option<f32>,
    /// Optional minimum width in logical points.
    pub min_w: Option<f32>,
    /// Optional maximum width in logical points.
    pub max_w: Option<f32>,
    /// Optional minimum height in logical points.
    pub min_h: Option<f32>,
    /// Optional maximum height in logical points.
    pub max_h: Option<f32>,
    /// Optional flex grow factor.
    pub grow: Option<f32>,
    /// Optional flex shrink factor.
    pub shrink: Option<f32>,
    /// Optional background fill color.
    pub bg: Option<Color>,
    /// Optional foreground text color.
    pub fg: Option<Color>,
    /// Optional hover background color.
    pub hover_bg: Option<Color>,
    /// Optional active/pressed background color.
    pub active_bg: Option<Color>,
    /// Optional hover foreground text color.
    pub hover_fg: Option<Color>,
    /// Optional active/pressed foreground text color.
    pub active_fg: Option<Color>,
    /// Optional hover border color.
    pub hover_bd: Option<Color>,
    /// Optional focus border color.
    pub focus_bd: Option<Color>,
    /// Optional disabled background color.
    pub disabled_bg: Option<Color>,
    /// Optional disabled foreground color.
    pub disabled_fg: Option<Color>,
    /// Optional uniform border `(width, color)`.
    pub border: Option<(f32, Color)>,
    /// Optional per-side borders `([l, r, t, b], color)`.
    pub border_sides: Option<([f32; 4], Color)>,
    /// Optional uniform corner radius in logical points.
    pub radius: Option<f32>,
    /// Optional per-corner radii `[tl, tr, br, bl]`.
    pub corner_radii: Option<[f32; 4]>,
    /// Optional bevel/hexagon vertex fillet rounding radius.
    pub corner_fillet: Option<f32>,
    /// Optional SDF shape (`Box`, `Circle`, `Squircle`, `Bevel`, `Hexagon`, `HexagonPointy`).
    pub shape: Option<RectShape>,
    /// Optional background gradient.
    pub bg_grad: Option<Gradient>,
    /// Optional border gradient `(width, gradient)`.
    pub bd_grad: Option<(f32, Gradient)>,
    /// Optional analytical SDF drop shadow `(blur, color)`.
    pub shadow: Option<(f32, Color)>,
    /// Enables frosted-glass backdrop blur when `Some(true)`.
    pub glass: Option<bool>,
    /// Optional opacity multiplier (`0.0..=1.0`).
    pub opacity: Option<f32>,
    /// Optional font size in logical points.
    pub font_size: Option<f32>,
    /// Optional CSS font weight (`100..=900`).
    pub font_weight: Option<u16>,
    /// Enables monospace font when `Some(true)`.
    pub mono: Option<bool>,
    /// Optional named font family.
    pub font_family: Option<String>,
    /// Optional letter spacing in `em`.
    pub tracking: Option<f32>,
    /// Optional line-height multiplier.
    pub line_height: Option<f32>,
    /// Optional horizontal text alignment.
    pub text_align: Option<TextAlign>,
    /// Optional main-axis child justification.
    pub justify: Option<Justify>,
    /// Optional cross-axis child alignment.
    pub align: Option<Align>,
    /// Optional cross-axis self alignment override.
    pub align_self: Option<Align>,
    /// Optional cursor icon override.
    pub cursor: Option<CursorIcon>,
    /// Optional clipping toggle.
    pub clip: Option<bool>,
    /// Optional focus ring `(width, color)` override.
    pub focus_ring: Option<(f32, Color)>,
    /// Optional focus ring outward offset override.
    pub focus_ring_offset: Option<f32>,
    /// Disables the focus ring when `Some(true)`.
    pub no_focus_ring: Option<bool>,
    /// Optional paint layer order inside a `zstack` (higher draws on top).
    pub z_index: Option<i16>,
    /// Optional hover/active color transition duration in milliseconds (`0.0` = instant).
    pub transition_ms: Option<f32>,
}

impl BoxStyle {
    /// Creates an empty style token with no overrides set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets uniform padding on all sides in logical points.
    pub fn p(mut self, v: f32) -> Self {
        self.pad_l = Some(v);
        self.pad_r = Some(v);
        self.pad_t = Some(v);
        self.pad_b = Some(v);
        self
    }

    /// Sets horizontal padding (`left` and `right`).
    pub fn px(mut self, v: f32) -> Self {
        self.pad_l = Some(v);
        self.pad_r = Some(v);
        self
    }

    /// Sets vertical padding (`top` and `bottom`).
    pub fn py(mut self, v: f32) -> Self {
        self.pad_t = Some(v);
        self.pad_b = Some(v);
        self
    }

    /// Sets top padding in logical points.
    pub fn pt(mut self, v: f32) -> Self {
        self.pad_t = Some(v);
        self
    }

    /// Sets bottom padding in logical points.
    pub fn pb(mut self, v: f32) -> Self {
        self.pad_b = Some(v);
        self
    }

    /// Sets left padding in logical points.
    pub fn pl(mut self, v: f32) -> Self {
        self.pad_l = Some(v);
        self
    }

    /// Sets right padding in logical points.
    pub fn pr(mut self, v: f32) -> Self {
        self.pad_r = Some(v);
        self
    }

    /// Sets uniform outer margin on all sides.
    pub fn m(mut self, v: f32) -> Self {
        self.margin_l = Some(v);
        self.margin_r = Some(v);
        self.margin_t = Some(v);
        self.margin_b = Some(v);
        self
    }

    /// Sets horizontal outer margin (`left` and `right`).
    pub fn mx(mut self, v: f32) -> Self {
        self.margin_l = Some(v);
        self.margin_r = Some(v);
        self
    }

    /// Sets vertical outer margin (`top` and `bottom`).
    pub fn my(mut self, v: f32) -> Self {
        self.margin_t = Some(v);
        self.margin_b = Some(v);
        self
    }

    /// Sets top outer margin in logical points.
    pub fn mt(mut self, v: f32) -> Self {
        self.margin_t = Some(v);
        self
    }

    /// Sets bottom outer margin in logical points.
    pub fn mb(mut self, v: f32) -> Self {
        self.margin_b = Some(v);
        self
    }

    /// Sets left outer margin in logical points.
    pub fn ml(mut self, v: f32) -> Self {
        self.margin_l = Some(v);
        self
    }

    /// Sets right outer margin in logical points.
    pub fn mr(mut self, v: f32) -> Self {
        self.margin_r = Some(v);
        self
    }

    /// Sets spacing between child nodes along the main axis.
    pub fn gap(mut self, v: f32) -> Self {
        self.gap = Some(v);
        self
    }

    /// Sets explicit width in logical points.
    pub fn w(mut self, v: f32) -> Self {
        self.width = Some(v);
        self
    }

    /// Sets explicit height in logical points.
    pub fn h(mut self, v: f32) -> Self {
        self.height = Some(v);
        self
    }

    /// Sets minimum width in logical points.
    pub fn min_w(mut self, v: f32) -> Self {
        self.min_w = Some(v.max(0.0));
        self
    }

    /// Sets maximum width in logical points.
    pub fn max_w(mut self, v: f32) -> Self {
        self.max_w = Some(v.max(0.0));
        self
    }

    /// Sets minimum height in logical points.
    pub fn min_h(mut self, v: f32) -> Self {
        self.min_h = Some(v.max(0.0));
        self
    }

    /// Sets maximum height in logical points.
    pub fn max_h(mut self, v: f32) -> Self {
        self.max_h = Some(v.max(0.0));
        self
    }

    /// Sets flex grow factor.
    pub fn grow(mut self, v: f32) -> Self {
        self.grow = Some(v.max(0.0));
        self
    }

    /// Sets flex shrink factor.
    pub fn shrink(mut self, v: f32) -> Self {
        self.shrink = Some(v.max(0.0));
        self
    }

    /// Sets background fill color.
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Sets foreground text color.
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Sets hover background color.
    pub fn hover_bg(mut self, color: Color) -> Self {
        self.hover_bg = Some(color);
        self
    }

    /// Sets pressed/active background color.
    pub fn active_bg(mut self, color: Color) -> Self {
        self.active_bg = Some(color);
        self
    }

    /// Sets hover foreground text color.
    pub fn hover_fg(mut self, color: Color) -> Self {
        self.hover_fg = Some(color);
        self
    }

    /// Sets pressed/active foreground text color.
    pub fn active_fg(mut self, color: Color) -> Self {
        self.active_fg = Some(color);
        self
    }

    /// Sets hover border color.
    pub fn hover_bd(mut self, color: Color) -> Self {
        self.hover_bd = Some(color);
        self
    }

    /// Sets focus border color.
    pub fn focus_bd(mut self, color: Color) -> Self {
        self.focus_bd = Some(color);
        self
    }

    /// Sets disabled background color.
    pub fn disabled_bg(mut self, color: Color) -> Self {
        self.disabled_bg = Some(color);
        self
    }

    /// Sets disabled foreground text color.
    pub fn disabled_fg(mut self, color: Color) -> Self {
        self.disabled_fg = Some(color);
        self
    }

    /// Sets uniform border width and color.
    pub fn bd(mut self, width: f32, color: Color) -> Self {
        self.border = Some((width.max(0.0), color));
        self
    }

    /// Sets per-side borders `(l, r, t, b)` with `color`.
    pub fn bd_sides(mut self, l: f32, r: f32, t: f32, b: f32, color: Color) -> Self {
        self.border_sides = Some(([l.max(0.0), r.max(0.0), t.max(0.0), b.max(0.0)], color));
        self
    }

    /// Sets a left border of `width` and `color`.
    pub fn bd_left(mut self, width: f32, color: Color) -> Self {
        let mut sides = self.border_sides.map_or([0.0; 4], |(s, _)| s);
        sides[0] = width.max(0.0);
        self.border_sides = Some((sides, color));
        self
    }

    /// Sets a right border of `width` and `color`.
    pub fn bd_right(mut self, width: f32, color: Color) -> Self {
        let mut sides = self.border_sides.map_or([0.0; 4], |(s, _)| s);
        sides[1] = width.max(0.0);
        self.border_sides = Some((sides, color));
        self
    }

    /// Sets a top border of `width` and `color`.
    pub fn bd_top(mut self, width: f32, color: Color) -> Self {
        let mut sides = self.border_sides.map_or([0.0; 4], |(s, _)| s);
        sides[2] = width.max(0.0);
        self.border_sides = Some((sides, color));
        self
    }

    /// Sets a bottom border of `width` and `color`.
    pub fn bd_bottom(mut self, width: f32, color: Color) -> Self {
        let mut sides = self.border_sides.map_or([0.0; 4], |(s, _)| s);
        sides[3] = width.max(0.0);
        self.border_sides = Some((sides, color));
        self
    }

    /// Sets corner radius in logical points.
    pub fn r(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.0));
        self
    }

    /// Sets independent per-corner radii `[tl, tr, br, bl]`.
    pub fn r_corners(mut self, tl: f32, tr: f32, br: f32, bl: f32) -> Self {
        self.corner_radii = Some([tl.max(0.0), tr.max(0.0), br.max(0.0), bl.max(0.0)]);
        self.radius = Some(tl.max(tr).max(br).max(bl).max(0.0));
        self
    }

    /// Sets 45-degree beveled corners.
    pub fn bevel(mut self, size: f32) -> Self {
        let sz = size.max(0.0);
        self.shape = Some(RectShape::Bevel);
        self.radius = Some(sz);
        self.corner_radii = Some([sz; 4]);
        self
    }

    /// Sets 45-degree beveled corners with vertex fillet rounding.
    pub fn bevel_rounded(mut self, size: f32, fillet_r: f32) -> Self {
        let sz = size.max(0.0);
        self.shape = Some(RectShape::Bevel);
        self.radius = Some(sz);
        self.corner_radii = Some([sz; 4]);
        self.corner_fillet = Some(fillet_r.max(0.0));
        self
    }

    /// Sets squircle SDF shape.
    pub fn squircle(mut self) -> Self {
        self.shape = Some(RectShape::Squircle);
        self
    }

    /// Sets circular SDF shape.
    pub fn circle(mut self) -> Self {
        self.shape = Some(RectShape::Circle);
        self
    }

    /// Sets independent 45-degree beveled corners `[tl, tr, br, bl]`.
    pub fn bevel_corners(mut self, tl: f32, tr: f32, br: f32, bl: f32) -> Self {
        let c = [tl.max(0.0), tr.max(0.0), br.max(0.0), bl.max(0.0)];
        self.shape = Some(RectShape::Bevel);
        self.radius = Some(c[0].max(c[1]).max(c[2]).max(c[3]));
        self.corner_radii = Some(c);
        self
    }

    /// Sets independent 45-degree beveled corners with vertex fillet rounding.
    pub fn bevel_corners_rounded(
        mut self,
        tl: f32,
        tr: f32,
        br: f32,
        bl: f32,
        fillet_r: f32,
    ) -> Self {
        let c = [tl.max(0.0), tr.max(0.0), br.max(0.0), bl.max(0.0)];
        self.shape = Some(RectShape::Bevel);
        self.radius = Some(c[0].max(c[1]).max(c[2]).max(c[3]));
        self.corner_radii = Some(c);
        self.corner_fillet = Some(fillet_r.max(0.0));
        self
    }

    /// Sets flat-top regular hexagon SDF shape.
    pub fn hexagon(mut self) -> Self {
        self.shape = Some(RectShape::Hexagon);
        self
    }

    /// Sets pointy-top regular hexagon SDF shape.
    pub fn hexagon_pointy(mut self) -> Self {
        self.shape = Some(RectShape::HexagonPointy);
        self
    }

    /// Sets a linear background gradient.
    pub fn bg_grad(mut self, c0: Color, c1: Color, angle_deg: f32) -> Self {
        self.bg_grad = Some(Gradient::linear(c0, c1, angle_deg));
        self
    }

    /// Sets a linear border gradient.
    pub fn bd_grad(mut self, width: f32, c0: Color, c1: Color, angle_deg: f32) -> Self {
        self.bd_grad = Some((width.max(0.0), Gradient::linear(c0, c1, angle_deg)));
        self
    }

    /// Sets an analytical drop shadow.
    pub fn shadow(mut self, blur: f32, color: Color) -> Self {
        self.shadow = Some((blur.max(0.0), color));
        self
    }

    /// Enables frosted-glass backdrop blur.
    pub fn glass(mut self) -> Self {
        self.glass = Some(true);
        self
    }

    /// Sets node opacity multiplier (`0.0..=1.0`).
    pub fn opacity(mut self, alpha: f32) -> Self {
        self.opacity = Some(alpha.clamp(0.0, 1.0));
        self
    }

    /// Sets font size in logical points.
    pub fn sz(mut self, pt: f32) -> Self {
        self.font_size = Some(pt);
        self
    }

    /// Sets CSS font weight (`100..=900`).
    pub fn weight(mut self, w: u16) -> Self {
        self.font_weight = Some(w.clamp(100, 900));
        self
    }

    /// Sets bold (`700`) font weight.
    pub fn bold(self) -> Self {
        self.weight(700)
    }

    /// Sets semibold (`600`) font weight.
    pub fn semibold(self) -> Self {
        self.weight(600)
    }

    /// Sets medium (`500`) font weight.
    pub fn medium(self) -> Self {
        self.weight(500)
    }

    /// Enables monospace font family.
    pub fn mono(mut self) -> Self {
        self.mono = Some(true);
        self
    }

    /// Sets named font family.
    pub fn font(mut self, family: impl Into<String>) -> Self {
        self.font_family = Some(family.into());
        self
    }

    /// Sets horizontal text alignment.
    pub fn align(mut self, align: TextAlign) -> Self {
        self.text_align = Some(align);
        self
    }

    /// Centers children on both axes.
    pub fn center(mut self) -> Self {
        self.justify = Some(Justify::Center);
        self.align = Some(Align::Center);
        self
    }

    /// Sets pointer cursor icon override.
    pub fn cursor(mut self, cursor: CursorIcon) -> Self {
        self.cursor = Some(cursor);
        self
    }

    /// Clips descendants to this node's bounds.
    pub fn clip(mut self) -> Self {
        self.clip = Some(true);
        self
    }

    /// Packs child nodes at the start of the main axis.
    pub fn justify_start(mut self) -> Self {
        self.justify = Some(Justify::Start);
        self
    }

    /// Centers child nodes along the main axis.
    pub fn justify_center(mut self) -> Self {
        self.justify = Some(Justify::Center);
        self
    }

    /// Packs child nodes at the end of the main axis.
    pub fn justify_end(mut self) -> Self {
        self.justify = Some(Justify::End);
        self
    }

    /// Distributes remaining main-axis space between children.
    pub fn justify_between(mut self) -> Self {
        self.justify = Some(Justify::SpaceBetween);
        self
    }

    /// Distributes remaining main-axis space around children.
    pub fn justify_around(mut self) -> Self {
        self.justify = Some(Justify::SpaceAround);
        self
    }

    /// Aligns children to the start of the cross axis.
    pub fn align_start(mut self) -> Self {
        self.align = Some(Align::Start);
        self
    }

    /// Centers children along the cross axis.
    pub fn align_center(mut self) -> Self {
        self.align = Some(Align::Center);
        self
    }

    /// Aligns children to the end of the cross axis.
    pub fn align_end(mut self) -> Self {
        self.align = Some(Align::End);
        self
    }

    /// Stretches children across the cross axis.
    pub fn align_stretch(mut self) -> Self {
        self.align = Some(Align::Stretch);
        self
    }

    /// Overrides cross-axis alignment for this node inside a parent flex container. Containers
    /// stretch across the cross axis by default; any explicit value (e.g. `Align::Center`) opts out.
    pub fn align_self(mut self, align: Align) -> Self {
        self.align_self = Some(align);
        self
    }

    /// Sets focus ring stroke width and color.
    pub fn focus_ring(mut self, width: f32, color: Color) -> Self {
        self.focus_ring = Some((width.max(0.0), color));
        self
    }

    /// Sets outward focus ring offset in logical points.
    pub fn focus_ring_offset(mut self, offset: f32) -> Self {
        self.focus_ring_offset = Some(offset);
        self
    }

    /// Disables the focus ring.
    pub fn no_focus_ring(mut self) -> Self {
        self.no_focus_ring = Some(true);
        self
    }

    /// Sets explicit paint order inside a `zstack` (higher renders on top).
    pub fn z_index(mut self, z: i16) -> Self {
        self.z_index = Some(z);
        self
    }

    /// Enables smooth hover/active color interpolation over `duration_ms` milliseconds.
    pub fn transition_ms(mut self, duration_ms: f32) -> Self {
        self.transition_ms = Some(duration_ms.max(0.0));
        self
    }
}

macro_rules! impl_style_methods {
    ($ty:ident) => {
        impl $ty<'_> {
            /// Applies all specified fields from a reusable [`BoxStyle`] token to this node.
            pub fn apply(mut self, style: &BoxStyle) -> Self {
                if let Some(v) = style.pad_l {
                    self.ui.nodes[self.node_idx].style.pad_l = v;
                }
                if let Some(v) = style.pad_r {
                    self.ui.nodes[self.node_idx].style.pad_r = v;
                }
                if let Some(v) = style.pad_t {
                    self.ui.nodes[self.node_idx].style.pad_t = v;
                }
                if let Some(v) = style.pad_b {
                    self.ui.nodes[self.node_idx].style.pad_b = v;
                }
                if let Some(v) = style.margin_l {
                    self.ui.nodes[self.node_idx].style.margin_l = v;
                }
                if let Some(v) = style.margin_r {
                    self.ui.nodes[self.node_idx].style.margin_r = v;
                }
                if let Some(v) = style.margin_t {
                    self.ui.nodes[self.node_idx].style.margin_t = v;
                }
                if let Some(v) = style.margin_b {
                    self.ui.nodes[self.node_idx].style.margin_b = v;
                }
                if let Some(v) = style.gap {
                    self = self.gap(v);
                }
                if let Some(v) = style.width {
                    self = self.w(v);
                }
                if let Some(v) = style.height {
                    self = self.h(v);
                }
                if let Some(v) = style.min_w {
                    self = self.min_w(v);
                }
                if let Some(v) = style.max_w {
                    self = self.max_w(v);
                }
                if let Some(v) = style.min_h {
                    self = self.min_h(v);
                }
                if let Some(v) = style.max_h {
                    self = self.max_h(v);
                }
                if let Some(v) = style.grow {
                    self = self.grow(v);
                }
                if let Some(v) = style.shrink {
                    self = self.shrink(v);
                }
                if let Some(c) = style.bg {
                    self = self.bg(c);
                }
                if let Some(c) = style.fg {
                    self = self.fg(c);
                }
                if let Some(c) = style.hover_bg {
                    self = self.hover_bg(c);
                }
                if let Some(c) = style.active_bg {
                    self = self.active_bg(c);
                }
                if let Some(c) = style.hover_fg {
                    self = self.hover_fg(c);
                }
                if let Some(c) = style.active_fg {
                    self = self.active_fg(c);
                }
                if let Some(c) = style.hover_bd {
                    self = self.hover_bd(c);
                }
                if let Some(c) = style.focus_bd {
                    self = self.focus_bd(c);
                }
                if let Some(c) = style.disabled_bg {
                    self = self.disabled_bg(c);
                }
                if let Some(c) = style.disabled_fg {
                    self = self.disabled_fg(c);
                }
                if let Some((w, c)) = style.border {
                    self = self.bd(w, c);
                }
                if let Some((sides, c)) = style.border_sides {
                    self = self.bd_sides(sides[0], sides[1], sides[2], sides[3], c);
                }
                if let Some(r) = style.radius {
                    self = self.r(r);
                }
                if let Some(c) = style.corner_radii {
                    self.ui.extra_mut(self.node_idx).corner_radii = Some(c);
                }
                if let Some(f) = style.corner_fillet {
                    self = self.fillet(f);
                }
                if let Some(shape) = style.shape {
                    self.ui.nodes[self.node_idx].style.shape = shape;
                }
                if let Some(grad) = style.bg_grad {
                    self.ui.extra_mut(self.node_idx).bg_grad = Some(grad);
                }
                if let Some((w, grad)) = style.bd_grad {
                    self.ui.nodes[self.node_idx].style.border_width = w;
                    self.ui.extra_mut(self.node_idx).bd_grad = Some(grad);
                }
                if let Some((blur, c)) = style.shadow {
                    self = self.shadow(blur, c);
                }
                if style.glass == Some(true) {
                    self = self.glass();
                }
                if let Some(a) = style.opacity {
                    self = self.opacity(a);
                }
                if let Some(sz) = style.font_size {
                    self = self.sz(sz);
                }
                if let Some(w) = style.font_weight {
                    self = self.weight(w);
                }
                if style.mono == Some(true) {
                    self = self.mono();
                }
                if let Some(ref fam) = style.font_family {
                    self = self.font(fam.as_str());
                }
                if let Some(em) = style.tracking {
                    self = self.tracking(em);
                }
                if let Some(lh) = style.line_height {
                    self = self.line_height(lh);
                }
                if let Some(a) = style.text_align {
                    self = self.align(a);
                }
                if let Some(j) = style.justify {
                    self.ui.nodes[self.node_idx].style.justify = j;
                }
                if let Some(a) = style.align {
                    self.ui.nodes[self.node_idx].style.align = Some(a);
                }
                if let Some(a) = style.align_self {
                    self = self.align_self(a);
                }
                if let Some(cur) = style.cursor {
                    self = self.cursor(cur);
                }
                if style.clip == Some(true) {
                    self = self.clip();
                }
                if let Some((w, c)) = style.focus_ring {
                    self = self.focus_ring(w, c);
                }
                if let Some(off) = style.focus_ring_offset {
                    self = self.focus_ring_offset(off);
                }
                if style.no_focus_ring == Some(true) {
                    self = self.no_focus_ring();
                }
                if let Some(z) = style.z_index {
                    self = self.z_index(z);
                }
                if let Some(ms) = style.transition_ms {
                    self = self.transition_ms(ms);
                }
                self
            }
            /// Sets uniform padding (`left`, `right`, `top`, `bottom`) in logical points.
            pub fn p(self, v: f32) -> Self {
                let s = &mut self.ui.nodes[self.node_idx].style;
                s.pad_l = v;
                s.pad_r = v;
                s.pad_t = v;
                s.pad_b = v;
                self
            }

            /// Sets horizontal padding (`left` and `right`) in logical points.
            pub fn px(self, v: f32) -> Self {
                let s = &mut self.ui.nodes[self.node_idx].style;
                s.pad_l = v;
                s.pad_r = v;
                self
            }

            /// Sets vertical padding (`top` and `bottom`) in logical points.
            pub fn py(self, v: f32) -> Self {
                let s = &mut self.ui.nodes[self.node_idx].style;
                s.pad_t = v;
                s.pad_b = v;
                self
            }

            /// Sets top padding in logical points.
            pub fn pt(self, v: f32) -> Self {
                self.ui.nodes[self.node_idx].style.pad_t = v;
                self
            }

            /// Sets bottom padding in logical points.
            pub fn pb(self, v: f32) -> Self {
                self.ui.nodes[self.node_idx].style.pad_b = v;
                self
            }

            /// Sets left padding in logical points.
            pub fn pl(self, v: f32) -> Self {
                self.ui.nodes[self.node_idx].style.pad_l = v;
                self
            }

            /// Sets right padding in logical points.
            pub fn pr(self, v: f32) -> Self {
                self.ui.nodes[self.node_idx].style.pad_r = v;
                self
            }

            /// Sets spacing between child nodes along the container's main axis.
            ///
            /// Negative values are supported: siblings overlap by `|v|` and the container's content
            /// size shrinks by the same amount. The later sibling paints and hit-tests above the
            /// earlier one, so in the overlap band it receives the pointer.
            pub fn gap(self, v: f32) -> Self {
                self.ui.nodes[self.node_idx].style.gap = v;
                self
            }

            /// Sets an explicit width in logical points.
            pub fn w(self, v: f32) -> Self {
                self.ui.nodes[self.node_idx].style.width = Some(v);
                self
            }

            /// Sets an explicit height in logical points.
            pub fn h(self, v: f32) -> Self {
                self.ui.nodes[self.node_idx].style.height = Some(v);
                self
            }

            /// Sets the flex grow weight for distributing remaining parent main-axis space.
            pub fn grow(self, factor: f32) -> Self {
                self.ui.nodes[self.node_idx].style.grow = factor.max(0.0);
                self
            }

            /// Sets the flex shrink weight when children exceed container main-axis space.
            pub fn shrink(self, factor: f32) -> Self {
                self.ui.nodes[self.node_idx].style.shrink = factor.max(0.0);
                self
            }

            /// Sets the background fill color.
            pub fn bg(self, color: Color) -> Self {
                self.ui.nodes[self.node_idx].style.bg = Some(color);
                self
            }

            /// Sets the foreground text or sparkline stroke color (and direct label children).
            pub fn fg(self, color: Color) -> Self {
                self.ui.nodes[self.node_idx].style.fg = Some(color);
                let mut cid_u32 = self.ui.nodes[self.node_idx].first_child;
                while cid_u32 != NONE_NODE {
                    let cid = cid_u32 as usize;
                    let next = self.ui.nodes[cid].next_sibling;
                    if self.ui.nodes[cid].role == Role::Label {
                        self.ui.nodes[cid].style.fg = Some(color);
                    }
                    cid_u32 = next;
                }
                self
            }

            /// Sets the border stroke width (in logical points) and color.
            pub fn bd(self, width: f32, color: Color) -> Self {
                let s = &mut self.ui.nodes[self.node_idx].style;
                s.border_width = width;
                s.border_color = color;
                self
            }

            /// Sets the corner radius in logical points.
            pub fn r(self, radius: f32) -> Self {
                self.ui.nodes[self.node_idx].style.radius = radius;
                self
            }

            /// Sets the font size in logical points.
            pub fn sz(self, pt: f32) -> Self {
                self.ui.nodes[self.node_idx].style.font_size = Some(pt);
                let mut cid_u32 = self.ui.nodes[self.node_idx].first_child;
                while cid_u32 != NONE_NODE {
                    let cid = cid_u32 as usize;
                    let next = self.ui.nodes[cid].next_sibling;
                    if self.ui.nodes[cid].role == Role::Label {
                        self.ui.nodes[cid].style.font_size = Some(pt);
                    }
                    cid_u32 = next;
                }
                self
            }

            /// Sets the CSS font weight (`100..=900`, e.g. `400` regular, `600` semibold, `700` bold).
            pub fn weight(self, weight: u16) -> Self {
                let w = weight.clamp(100, 900);
                self.ui.nodes[self.node_idx].style.font_weight = Some(w);
                let mut cid_u32 = self.ui.nodes[self.node_idx].first_child;
                while cid_u32 != NONE_NODE {
                    let cid = cid_u32 as usize;
                    let next = self.ui.nodes[cid].next_sibling;
                    if self.ui.nodes[cid].role == Role::Label {
                        self.ui.nodes[cid].style.font_weight = Some(w);
                    }
                    cid_u32 = next;
                }
                self
            }

            /// Sets bold (`700`) font weight on this node and its label children.
            pub fn bold(self) -> Self {
                self.weight(700)
            }

            /// Sets semibold (`600`) font weight on this node and its label children.
            pub fn semibold(self) -> Self {
                self.weight(600)
            }

            /// Sets medium (`500`) font weight on this node and its label children.
            pub fn medium(self) -> Self {
                self.weight(500)
            }

            /// Uses a monospace font family on this node and its label children.
            pub fn mono(self) -> Self {
                self.ui.nodes[self.node_idx].style.mono = true;
                let mut cid_u32 = self.ui.nodes[self.node_idx].first_child;
                while cid_u32 != NONE_NODE {
                    let cid = cid_u32 as usize;
                    let next = self.ui.nodes[cid].next_sibling;
                    if self.ui.nodes[cid].role == Role::Label {
                        self.ui.nodes[cid].style.mono = true;
                    }
                    cid_u32 = next;
                }
                self
            }

            /// Sets the area fill color for sparklines (or similar curve widgets).
            pub fn fill(self, color: Color) -> Self {
                self.ui.extra_mut(self.node_idx).fill_color = Some(color);
                self
            }

            /// Enables automatic translucent area fill derived from the foreground stroke color.
            pub fn filled(self) -> Self {
                self.ui.extra_mut(self.node_idx).fill_auto = true;
                self
            }

            /// Sets the stroke width in logical pixels for sparklines.
            pub fn stroke_width(self, width: f32) -> Self {
                self.ui.extra_mut(self.node_idx).stroke_width = width.max(0.5);
                self
            }

            /// Removes the border from this node.
            pub fn borderless(self) -> Self {
                let s = &mut self.ui.nodes[self.node_idx].style;
                s.border_width = 0.0;
                s.border_color = Color::TRANSPARENT;
                self
            }

            /// Clears the background fill from this node.
            pub fn no_bg(self) -> Self {
                self.ui.nodes[self.node_idx].style.bg = None;
                self
            }

            /// Enables mouse drag text selection and `Ctrl+C` clipboard copy on `txt` / `rich` nodes.
            pub fn selectable(self) -> Self {
                let n = &mut self.ui.nodes[self.node_idx];
                n.style.selectable = true;
                n.focusable = true;
                n.hit_testable = true;
                self
            }

            /// Sets the background color when hovered.
            pub fn hover_bg(self, color: Color) -> Self {
                self.ui.extra_mut(self.node_idx).hover_bg = Some(color);
                self.ui.nodes[self.node_idx].hit_testable = true;
                self
            }

            /// Sets the background color when actively pressed.
            pub fn active_bg(self, color: Color) -> Self {
                self.ui.extra_mut(self.node_idx).active_bg = Some(color);
                self.ui.nodes[self.node_idx].hit_testable = true;
                self
            }

            /// Sets minimum width in logical pixels.
            pub fn min_w(self, w: f32) -> Self {
                self.ui.nodes[self.node_idx].style.min_w = Some(w.max(0.0));
                self
            }

            /// Sets maximum width in logical pixels.
            pub fn max_w(self, w: f32) -> Self {
                self.ui.nodes[self.node_idx].style.max_w = Some(w.max(0.0));
                self
            }

            /// Sets minimum height in logical pixels.
            pub fn min_h(self, h: f32) -> Self {
                self.ui.nodes[self.node_idx].style.min_h = Some(h.max(0.0));
                self
            }

            /// Sets maximum height in logical pixels.
            pub fn max_h(self, h: f32) -> Self {
                self.ui.nodes[self.node_idx].style.max_h = Some(h.max(0.0));
                self
            }

            /// Sets node opacity multiplier (`0.0..=1.0`), propagated to descendants.
            pub fn opacity(self, alpha: f32) -> Self {
                self.ui.nodes[self.node_idx].style.opacity = alpha.clamp(0.0, 1.0);
                self
            }

            /// Clips descendants to this container's bounds.
            pub fn clip(self) -> Self {
                self.ui.nodes[self.node_idx].style.clip = true;
                self
            }

            /// Hides the interactive scrollbar track/thumb on a `scroll` or `hscroll` container.
            pub fn no_scrollbar(self) -> Self {
                self.ui.nodes[self.node_idx].style.no_scrollbar = true;
                self
            }

            /// Sets width as a fraction (`0.0..=1.0`) of the parent container's inner width.
            pub fn w_frac(self, frac: f32) -> Self {
                self.ui.extra_mut(self.node_idx).width_frac = Some(frac.max(0.0));
                self
            }

            /// Sets height as a fraction (`0.0..=1.0`) of the parent container's inner height.
            pub fn h_frac(self, frac: f32) -> Self {
                self.ui.extra_mut(self.node_idx).height_frac = Some(frac.max(0.0));
                self
            }

            /// Enforces an explicit aspect ratio (`width / height`, e.g. `16.0 / 9.0`).
            pub fn aspect(self, ratio: f32) -> Self {
                if ratio.is_finite() && ratio > 0.0 {
                    self.ui.extra_mut(self.node_idx).aspect_ratio = Some(ratio);
                }
                self
            }

            /// Pins this child at `top_offset` inside its parent `scroll` container once scrolled past.
            pub fn sticky(self, top_offset: f32) -> Self {
                self.ui.extra_mut(self.node_idx).sticky_top = Some(top_offset);
                self
            }

            /// Sets horizontal text alignment (`Left`, `Center`, or `Right`) for `txt` / `rich`.
            pub fn align(self, align: TextAlign) -> Self {
                self.ui.nodes[self.node_idx].style.text_align = align;
                self
            }

            /// Sets a named font family registered via [`crate::register_font`], [`crate::register_font_bytes`], `WindowConfig::font`, or a system family name.
            pub fn font(self, family: impl Into<String>) -> Self {
                let fam = family.into();
                self.ui.extra_mut(self.node_idx).font_family = Some(fam.clone());
                let mut cid_u32 = self.ui.nodes[self.node_idx].first_child;
                while cid_u32 != NONE_NODE {
                    let cid = cid_u32 as usize;
                    let next = self.ui.nodes[cid].next_sibling;
                    if self.ui.nodes[cid].role == Role::Label {
                        self.ui.extra_mut(cid).font_family = Some(fam.clone());
                    }
                    cid_u32 = next;
                }
                self
            }

            /// Alias for [`Self::font`]: sets a named font family on this node and its label children.
            pub fn font_family(self, family: impl Into<String>) -> Self {
                self.font(family)
            }

            /// Sets letter spacing (tracking) in `em` units (e.g. `-0.03` or `0.06`).
            pub fn tracking(self, em: f32) -> Self {
                if em.is_finite() {
                    self.ui.extra_mut(self.node_idx).tracking = em.clamp(-0.25, 1.0);
                }
                self
            }

            /// Sets line-height multiplier (default `1.35`).
            pub fn line_height(self, mult: f32) -> Self {
                if mult.is_finite() && mult > 0.0 {
                    self.ui.nodes[self.node_idx].style.line_height = mult.clamp(0.6, 4.0);
                }
                self
            }

            /// Overrides the highlight background color for `.selectable()` text selection.
            pub fn selection_bg(self, color: Color) -> Self {
                self.ui.extra_mut(self.node_idx).selection_bg = Some(color);
                self
            }

            /// Sets the OS pointer cursor icon when hovering or pressing this node.
            pub fn cursor(self, cursor: CursorIcon) -> Self {
                self.ui.extra_mut(self.node_idx).cursor = Some(cursor);
                self.ui.nodes[self.node_idx].hit_testable = true;
                self
            }

            /// Grows the pointer hit area by `px` logical points on every side without changing layout or paint.
            pub fn hit_slop(self, px: f32) -> Self {
                let px = if px.is_finite() { px.max(0.0) } else { 0.0 };
                self.ui.extra_mut(self.node_idx).hit_slop = px;
                self
            }

            /// Marks this node non-blocking so clicks and scrolls pass through to underlying layers.
            pub fn passthrough(self) -> Self {
                let n = &mut self.ui.nodes[self.node_idx];
                n.style.passthrough = true;
                n.hit_testable = false;
                n.focusable = false;
                self
            }

            /// Sets a linear background gradient from `c0` to `c1` at `angle_deg` degrees (`0.0` = left-to-right, `90.0` = top-to-bottom).
            pub fn bg_grad(self, c0: Color, c1: Color, angle_deg: f32) -> Self {
                self.ui.extra_mut(self.node_idx).bg_grad =
                    Some(Gradient::linear(c0, c1, angle_deg));
                self
            }

            /// Sets a radial background gradient from center color `c0` to outer color `c1`.
            pub fn bg_radial(self, c0: Color, c1: Color) -> Self {
                self.ui.extra_mut(self.node_idx).bg_grad = Some(Gradient::radial(c0, c1));
                self
            }

            /// Sets a linear gradient border of `width` pixels from `c0` to `c1` at `angle_deg` degrees (`0.0` = left-to-right, `90.0` = top-to-bottom).
            pub fn bd_grad(self, width: f32, c0: Color, c1: Color, angle_deg: f32) -> Self {
                {
                    let s = &mut self.ui.nodes[self.node_idx].style;
                    s.border_width = width.max(0.0);
                    s.border_color = c0;
                }
                self.ui.extra_mut(self.node_idx).bd_grad =
                    Some(Gradient::linear(c0, c1, angle_deg));
                self
            }

            /// Sets uniform visual scale around this node's center (also applied to pointer hit-testing).
            pub fn scale(self, s: f32) -> Self {
                self.ui.extra_mut(self.node_idx).scale =
                    if s.is_finite() { s.max(0.01) } else { 1.0 };
                self
            }

            /// Sets visual rotation in radians around this node's center (also applied to hit-testing).
            pub fn rotate(self, rad: f32) -> Self {
                self.ui.extra_mut(self.node_idx).rotate_rad =
                    if rad.is_finite() { rad } else { 0.0 };
                self
            }

            /// Sets post-layout visual translation in logical pixels (also shifts hit-testing bounds).
            pub fn translate(self, x: f32, y: f32) -> Self {
                self.ui.extra_mut(self.node_idx).translate = [
                    if x.is_finite() { x } else { 0.0 },
                    if y.is_finite() { y } else { 0.0 },
                ];
                self
            }

            /// Sets per-corner border radii (`top-left`, `top-right`, `bottom-right`, `bottom-left`).
            pub fn r_corners(self, tl: f32, tr: f32, br: f32, bl: f32) -> Self {
                self.ui.extra_mut(self.node_idx).corner_radii =
                    Some([tl.max(0.0), tr.max(0.0), br.max(0.0), bl.max(0.0)]);
                self.ui.nodes[self.node_idx].style.radius = tl.max(tr).max(br).max(bl).max(0.0);
                self
            }

            /// Sets per-side border widths (`left`, `right`, `top`, `bottom`) with `color`.
            pub fn bd_sides(self, l: f32, r: f32, t: f32, b: f32, color: Color) -> Self {
                let ex = self.ui.extra_mut(self.node_idx);
                ex.border_sides = Some([l.max(0.0), r.max(0.0), t.max(0.0), b.max(0.0)]);
                ex.border_sides_color = color;
                self
            }

            /// Sets a left border of `width` and `color`.
            pub fn bd_left(self, width: f32, color: Color) -> Self {
                let ex = self.ui.extra_mut(self.node_idx);
                let mut sides = ex.border_sides.unwrap_or([0.0; 4]);
                sides[0] = width.max(0.0);
                ex.border_sides = Some(sides);
                ex.border_sides_color = color;
                self
            }

            /// Sets a right border of `width` and `color`.
            pub fn bd_right(self, width: f32, color: Color) -> Self {
                let ex = self.ui.extra_mut(self.node_idx);
                let mut sides = ex.border_sides.unwrap_or([0.0; 4]);
                sides[1] = width.max(0.0);
                ex.border_sides = Some(sides);
                ex.border_sides_color = color;
                self
            }

            /// Sets a top border of `width` and `color`.
            pub fn bd_top(self, width: f32, color: Color) -> Self {
                let ex = self.ui.extra_mut(self.node_idx);
                let mut sides = ex.border_sides.unwrap_or([0.0; 4]);
                sides[2] = width.max(0.0);
                ex.border_sides = Some(sides);
                ex.border_sides_color = color;
                self
            }

            /// Sets a bottom border of `width` and `color`.
            pub fn bd_bottom(self, width: f32, color: Color) -> Self {
                let ex = self.ui.extra_mut(self.node_idx);
                let mut sides = ex.border_sides.unwrap_or([0.0; 4]);
                sides[3] = width.max(0.0);
                ex.border_sides = Some(sides);
                ex.border_sides_color = color;
                self
            }

            /// Sets uniform outer margin on all four sides in logical points.
            ///
            /// Margins (`m`, `mx`, `my`, `mt`, `mb`, `ml`, `mr`) accept negative values to pull a
            /// node over its neighbour; paint and hit-test order still follows child order.
            pub fn m(self, all: f32) -> Self {
                let s = &mut self.ui.nodes[self.node_idx].style;
                s.margin_l = all;
                s.margin_r = all;
                s.margin_t = all;
                s.margin_b = all;
                self
            }

            /// Sets horizontal outer margins (`left`, `right`) in logical points.
            pub fn mx(self, horizontal: f32) -> Self {
                let s = &mut self.ui.nodes[self.node_idx].style;
                s.margin_l = horizontal;
                s.margin_r = horizontal;
                self
            }

            /// Sets vertical outer margins (`top`, `bottom`) in logical points.
            pub fn my(self, vertical: f32) -> Self {
                let s = &mut self.ui.nodes[self.node_idx].style;
                s.margin_t = vertical;
                s.margin_b = vertical;
                self
            }

            /// Sets top outer margin in logical points.
            pub fn mt(self, top: f32) -> Self {
                self.ui.nodes[self.node_idx].style.margin_t = top;
                self
            }

            /// Sets bottom outer margin in logical points.
            pub fn mb(self, bottom: f32) -> Self {
                self.ui.nodes[self.node_idx].style.margin_b = bottom;
                self
            }

            /// Sets left outer margin in logical points.
            pub fn ml(self, left: f32) -> Self {
                self.ui.nodes[self.node_idx].style.margin_l = left;
                self
            }

            /// Sets right outer margin in logical points.
            pub fn mr(self, right: f32) -> Self {
                self.ui.nodes[self.node_idx].style.margin_r = right;
                self
            }

            /// Enables an analytical SDF drop shadow with `blur` radius and `color`.
            pub fn shadow(self, blur: f32, color: Color) -> Self {
                let ex = self.ui.extra_mut(self.node_idx);
                ex.shadow_blur = blur.max(0.0);
                ex.shadow_color = color;
                self
            }

            /// Renders this node's SDF background/border as a circle (`sdCircle`).
            pub fn circle(self) -> Self {
                self.ui.nodes[self.node_idx].style.shape = RectShape::Circle;
                self
            }

            /// Renders this node's SDF background/border as a smooth squircle.
            pub fn squircle(self) -> Self {
                self.ui.nodes[self.node_idx].style.shape = RectShape::Squircle;
                self
            }

            /// Renders this node's SDF background/border with 45-degree beveled (chamfered) corners of `size` logical points.
            pub fn bevel(self, size: f32) -> Self {
                let sz = size.max(0.0);
                {
                    let s = &mut self.ui.nodes[self.node_idx].style;
                    s.shape = RectShape::Bevel;
                    s.radius = sz;
                }
                self.ui.extra_mut(self.node_idx).corner_radii = Some([sz; 4]);
                self
            }

            /// Renders this node's SDF background/border with 45-degree beveled corners of `size` logical points and vertex fillet rounding `fillet_r`.
            pub fn bevel_rounded(self, size: f32, fillet_r: f32) -> Self {
                let sz = size.max(0.0);
                {
                    let s = &mut self.ui.nodes[self.node_idx].style;
                    s.shape = RectShape::Bevel;
                    s.radius = sz;
                }
                let ex = self.ui.extra_mut(self.node_idx);
                ex.corner_radii = Some([sz; 4]);
                ex.corner_fillet = fillet_r.max(0.0);
                self
            }

            /// Renders this node's SDF background/border with independent 45-degree beveled corners `[tl, tr, br, bl]`.
            pub fn bevel_corners(self, tl: f32, tr: f32, br: f32, bl: f32) -> Self {
                {
                    let s = &mut self.ui.nodes[self.node_idx].style;
                    s.shape = RectShape::Bevel;
                    s.radius = tl.max(tr).max(br).max(bl).max(0.0);
                }
                self.ui.extra_mut(self.node_idx).corner_radii =
                    Some([tl.max(0.0), tr.max(0.0), br.max(0.0), bl.max(0.0)]);
                self
            }

            /// Renders this node's SDF background/border with independent 45-degree beveled corners `[tl, tr, br, bl]` and vertex fillet rounding `fillet_r`.
            pub fn bevel_corners_rounded(
                self,
                tl: f32,
                tr: f32,
                br: f32,
                bl: f32,
                fillet_r: f32,
            ) -> Self {
                {
                    let s = &mut self.ui.nodes[self.node_idx].style;
                    s.shape = RectShape::Bevel;
                    s.radius = tl.max(tr).max(br).max(bl).max(0.0);
                }
                let ex = self.ui.extra_mut(self.node_idx);
                ex.corner_radii = Some([tl.max(0.0), tr.max(0.0), br.max(0.0), bl.max(0.0)]);
                ex.corner_fillet = fillet_r.max(0.0);
                self
            }

            /// Sets the vertex fillet rounding radius in logical points on `.bevel(...)`, `.bevel_corners(...)`, `.hexagon()`, or `.hexagon_pointy()` shapes.
            pub fn fillet(self, fillet_r: f32) -> Self {
                let r = fillet_r.max(0.0);
                if matches!(
                    self.ui.nodes[self.node_idx].style.shape,
                    RectShape::Hexagon | RectShape::HexagonPointy
                ) {
                    self.ui.nodes[self.node_idx].style.radius = r;
                }
                self.ui.extra_mut(self.node_idx).corner_fillet = r;
                self
            }

            /// Alias for [`Self::fillet`]: sets the vertex fillet rounding radius in logical points.
            pub fn corner_round(self, fillet_r: f32) -> Self {
                self.fillet(fillet_r)
            }

            /// Renders this node's SDF background, border, shadow, and image clip mask as a regular flat-top hexagon.
            pub fn hexagon(self) -> Self {
                self.ui.nodes[self.node_idx].style.shape = RectShape::Hexagon;
                self
            }

            /// Renders this node's SDF background, border, shadow, and image clip mask as a regular pointy-top hexagon.
            pub fn hexagon_pointy(self) -> Self {
                self.ui.nodes[self.node_idx].style.shape = RectShape::HexagonPointy;
                self
            }

            /// Overrides hover foreground text color (`:hover { color }`).
            pub fn hover_fg(self, color: Color) -> Self {
                self.ui.extra_mut(self.node_idx).hover_fg = Some(color);
                self
            }

            /// Overrides pressed/active foreground text color (`:active { color }`).
            pub fn active_fg(self, color: Color) -> Self {
                self.ui.extra_mut(self.node_idx).active_fg = Some(color);
                self
            }

            /// Overrides hover border color (`:hover { border-color }`).
            pub fn hover_bd(self, color: Color) -> Self {
                self.ui.extra_mut(self.node_idx).hover_bd = Some(color);
                self
            }

            /// Overrides focused border color (`:focus { border-color }`).
            pub fn focus_bd(self, color: Color) -> Self {
                self.ui.extra_mut(self.node_idx).focus_bd = Some(color);
                self
            }

            /// Overrides focus ring stroke width and color on this node (`width <= 0.0` disables it).
            pub fn focus_ring(self, width: f32, color: Color) -> Self {
                let w = width.max(0.0);
                self.ui.nodes[self.node_idx].style.no_focus_ring = w <= 0.0;
                let ex = self.ui.extra_mut(self.node_idx);
                ex.focus_ring_width = Some(w);
                ex.focus_ring_color = Some(color);
                self
            }

            /// Sets the outward focus ring offset in logical points (`outline-offset`).
            pub fn focus_ring_offset(self, offset: f32) -> Self {
                self.ui.extra_mut(self.node_idx).focus_ring_offset = Some(offset);
                self
            }

            /// Disables the focus ring on this node.
            pub fn no_focus_ring(self) -> Self {
                self.ui.nodes[self.node_idx].style.no_focus_ring = true;
                self
            }

            /// Overrides background color when disabled (`:disabled { background }`).
            pub fn disabled_bg(self, color: Color) -> Self {
                self.ui.extra_mut(self.node_idx).disabled_bg = Some(color);
                self
            }

            /// Overrides foreground text color when disabled (`:disabled { color }`).
            pub fn disabled_fg(self, color: Color) -> Self {
                self.ui.extra_mut(self.node_idx).disabled_fg = Some(color);
                self
            }

            /// Explicitly enables or disables pointer-down ripple feedback on this node.
            pub fn ripple(self, enabled: bool) -> Self {
                self.ui.extra_mut(self.node_idx).ripple = Some(enabled);
                self
            }

            /// Overrides the scrollbar track width/height in logical points on a `scroll` / `hscroll` container.
            pub fn scrollbar_w(self, width: f32) -> Self {
                self.ui.extra_mut(self.node_idx).scrollbar_w = Some(width.max(4.0));
                self
            }

            /// Overrides the scrollbar track and thumb colors on a `scroll` / `hscroll` container.
            pub fn scrollbar_colors(self, track: Color, thumb: Color) -> Self {
                let ex = self.ui.extra_mut(self.node_idx);
                ex.scrollbar_track = Some(track);
                ex.scrollbar_thumb = Some(thumb);
                self
            }

            /// Enables Dual-Kawase frosted glass backdrop blur beneath this surface.
            pub fn glass(self) -> Self {
                self.ui.extra_mut(self.node_idx).glass = true;
                self
            }

            /// Enables multi-line word wrapping for text inside this node.
            pub fn wrap(self) -> Self {
                self.ui.nodes[self.node_idx].style.wrap = true;
                self
            }

            /// Truncates single-line overflowing text with `...`.
            pub fn ellipsis(self) -> Self {
                self.ui.nodes[self.node_idx].style.ellipsis = true;
                self
            }

            /// Animates layout bounding-box changes smoothly across frames using a FLIP spring keyed by `id`.
            pub fn anim_layout(self, id: WidgetId) -> Self {
                self.ui.extra_mut(self.node_idx).anim_layout_id = Some(id);
                self
            }

            /// Enables radial pointer-tracking highlight on the node's border/surface (`Reveal` effect).
            pub fn cursor_glow(self) -> Self {
                self.ui.extra_mut(self.node_idx).cursor_glow = true;
                self
            }

            /// Enables animated loading shimmer sweep across the surface.
            pub fn shimmer(self) -> Self {
                self.ui.extra_mut(self.node_idx).shimmer = true;
                self
            }

            /// Sets explicit `(x, y)` viewport coordinates for a root `overlay` or positioned child.
            pub fn pos(self, x: f32, y: f32) -> Self {
                self.ui.extra_mut(self.node_idx).pos = Some([x, y]);
                self
            }

            /// Positions this node at `(x, y)` logical points relative to its parent container's inner origin (or offsets its normal flow slot).
            pub fn offset(self, x: f32, y: f32) -> Self {
                self.ui.extra_mut(self.node_idx).offset = Some([x, y]);
                self
            }

            /// Alias for [`Self::offset`]: positions this node at `(x, y)` relative to its parent container's inner origin.
            pub fn rel_pos(self, x: f32, y: f32) -> Self {
                self.offset(x, y)
            }

            /// Centers child nodes along both main and cross axes of this container.
            pub fn center(self) -> Self {
                let s = &mut self.ui.nodes[self.node_idx].style;
                s.justify = Justify::Center;
                s.align = Some(Align::Center);
                self
            }

            /// Packs child nodes at the start of the container's main axis.
            pub fn justify_start(self) -> Self {
                self.ui.nodes[self.node_idx].style.justify = Justify::Start;
                self
            }

            /// Centers child nodes along the container's main axis when no child uses `.grow()`.
            pub fn justify_center(self) -> Self {
                self.ui.nodes[self.node_idx].style.justify = Justify::Center;
                self
            }

            /// Packs child nodes at the end of the container's main axis when no child uses `.grow()`.
            pub fn justify_end(self) -> Self {
                self.ui.nodes[self.node_idx].style.justify = Justify::End;
                self
            }

            /// Distributes remaining main-axis space evenly between child nodes.
            pub fn justify_between(self) -> Self {
                self.ui.nodes[self.node_idx].style.justify = Justify::SpaceBetween;
                self
            }

            /// Distributes remaining main-axis space evenly around child nodes.
            pub fn justify_around(self) -> Self {
                self.ui.nodes[self.node_idx].style.justify = Justify::SpaceAround;
                self
            }

            /// Aligns child nodes to the start of the container's cross axis.
            pub fn align_start(self) -> Self {
                self.ui.nodes[self.node_idx].style.align = Some(Align::Start);
                self
            }

            /// Centers child nodes along the container's cross axis.
            pub fn align_center(self) -> Self {
                self.ui.nodes[self.node_idx].style.align = Some(Align::Center);
                self
            }

            /// Aligns child nodes to the end of the container's cross axis.
            pub fn align_end(self) -> Self {
                self.ui.nodes[self.node_idx].style.align = Some(Align::End);
                self
            }

            /// Stretches child nodes across the container's cross axis.
            pub fn align_stretch(self) -> Self {
                self.ui.nodes[self.node_idx].style.align = Some(Align::Stretch);
                self
            }

            /// Overrides cross-axis alignment for this specific child node inside a `row` or `col`.
            /// Containers stretch across the cross axis by default; any explicit value opts out.
            pub fn align_self(self, align: Align) -> Self {
                self.ui.nodes[self.node_idx].style.align_self = Some(align);
                self
            }

            /// Clamps a root `overlay` container's position so its bounds stay inside the viewport.
            pub fn clamp_viewport(self) -> Self {
                self.ui.extra_mut(self.node_idx).clamp_viewport = true;
                self
            }

            /// Sets placeholder hint text displayed when a text input or textarea is empty.
            pub fn placeholder(self, text: &str) -> Self {
                self.ui.extra_mut(self.node_idx).placeholder = Some(String::from(text));
                self
            }

            /// Attaches a hover-delayed floating tooltip to this widget or container.
            pub fn tooltip(self, text: &str) -> Self {
                if !text.is_empty() {
                    self.ui.extra_mut(self.node_idx).tooltip = Some(String::from(text));
                    self.ui.nodes[self.node_idx].hit_testable = true;
                }
                self
            }

            /// Sets the aspect-ratio scaling mode (`Fill`, `Contain`, `Cover`) on an `img` / `image` widget.
            pub fn fit(self, fit: ImageFit) -> Self {
                self.ui.extra_mut(self.node_idx).image_fit = fit;
                self
            }

            /// Sets the texture sampling filter (`Nearest` or `Linear`) on an `img` / `image` widget.
            pub fn filter(self, filter: TextureFilter) -> Self {
                self.ui.extra_mut(self.node_idx).image_filter = filter;
                self
            }

            /// Sets a multiplicative RGBA tint color on an `img` / `image` widget (defaults to `Color::WHITE`).
            pub fn tint(self, color: Color) -> Self {
                self.ui.extra_mut(self.node_idx).image_tint = color;
                self
            }

            /// Hints explicit source texture `[width, height]` pixels for `img` aspect-ratio calculation on frame 1.
            pub fn tex_size(self, width: u32, height: u32) -> Self {
                self.ui.extra_mut(self.node_idx).image_size = Some([width.max(1), height.max(1)]);
                self
            }

            /// Sets explicit paint layer order (`z_index`) for direct children of a `zstack` (higher renders above lower).
            pub fn z_index(self, z: i16) -> Self {
                self.ui.extra_mut(self.node_idx).z_index = z;
                self
            }

            /// Smoothly interpolates hover/active background and foreground colors over `duration_ms` milliseconds.
            pub fn transition_ms(self, duration_ms: f32) -> Self {
                if duration_ms.is_finite() {
                    self.ui.extra_mut(self.node_idx).transition_ms = duration_ms.max(0.0);
                }
                self
            }
        }
    };
}

impl UiContext {
    pub(crate) fn set_subtree_enabled(&mut self, idx: usize, enabled: bool) {
        self.nodes[idx].enabled = enabled;
        if !enabled {
            self.nodes[idx].focusable = false;
            let muted = self.theme.text_muted;
            let surf_alt = self.theme.surface_alt;
            let border = self.theme.border;
            match self.nodes[idx].role {
                Role::Button => {
                    self.nodes[idx].style.bg = Some(surf_alt);
                    self.nodes[idx].style.fg = Some(muted);
                }
                Role::Label => {
                    if self.nodes[idx].style.bg.is_some() && self.nodes[idx].label.is_empty() {
                        self.nodes[idx].style.bg = Some(muted);
                    }
                    self.nodes[idx].style.fg = Some(muted);
                }
                Role::Toggle | Role::Checkbox | Role::Radio => {
                    if let Some(track_idx) = self.nth_child(idx, 0) {
                        self.nodes[track_idx].style.bg = Some(surf_alt);
                        self.nodes[track_idx].style.border_color = border;
                        if let Some(thumb_idx) = self.nth_child(track_idx, 1) {
                            self.nodes[thumb_idx].style.bg = Some(muted);
                        } else if let NodePayload::Segments {
                            ref mut segments, ..
                        } = self.nodes[track_idx].payload
                        {
                            for seg in segments {
                                seg.color = muted;
                            }
                        } else if let NodePayload::Viewport(ref mut vp) =
                            self.nodes[track_idx].payload
                        {
                            for cmd in &mut vp.0 {
                                if let Canvas2DCmd::Segment {
                                    color: ref mut c, ..
                                } = cmd
                                {
                                    *c = muted;
                                }
                            }
                        }
                    }
                }
                Role::Slider => {
                    self.nodes[idx].style.bg = Some(surf_alt);
                    self.nodes[idx].style.border_color = border;
                    if let Some(fill_idx) = self.nth_child(idx, 0) {
                        if self.nodes[fill_idx].style.bg.is_some() {
                            self.nodes[fill_idx].style.bg = Some(muted);
                        }
                    }
                }
                Role::TextInput => {
                    self.nodes[idx].style.fg = Some(muted);
                    self.nodes[idx].style.border_color = border;
                }
                _ => {}
            }
        }
        let mut cid = self.nodes[idx].first_child;
        while cid != NONE_NODE {
            let next = self.nodes[cid as usize].next_sibling;
            self.set_subtree_enabled(cid as usize, enabled);
            cid = next;
        }
    }
}

/// Fluent shorthand style builder returned by layout containers and widgets.
pub struct StyleBuilder<'a> {
    pub(crate) ui: &'a mut UiContext,
    pub(crate) node_idx: usize,
    pub(crate) changed: bool,
}
impl_style_methods!(StyleBuilder);

impl<'a> StyleBuilder<'a> {
    /// Returns `true` if a stateful widget (`toggle`, `checkbox`, `slider`, `input`, `dropdown`, `keybind`) modified its value this frame.
    pub fn changed(&self) -> bool {
        self.changed
    }

    /// Returns the deterministic `WidgetId` of this node.
    pub fn id(&self) -> WidgetId {
        self.ui.nodes[self.node_idx].id
    }

    /// Returns the laid-out `Rect` of this node from the previous frame, if available.
    pub fn prev_rect(&self) -> Option<Rect> {
        let id = self.id();
        self.ui.prev_rects.get(&id).copied()
    }

    /// Enables or disables interaction and focus on this node and its subtree.
    pub fn enabled(mut self, enabled: bool) -> Self {
        let idx = self.node_idx;
        self.ui.set_subtree_enabled(idx, enabled);
        if !enabled {
            self.changed = false;
        }
        self
    }

    /// Marks this node hit-testable/focusable and returns `true` if clicked or activated this frame.
    pub fn clicked(&mut self) -> bool {
        if !self.ui.nodes[self.node_idx].enabled {
            return false;
        }
        let id = self.ui.nodes[self.node_idx].id;
        let _ = self.ui.ids.register_interactive(id);
        self.ui.nodes[self.node_idx].hit_testable = true;
        self.ui.nodes[self.node_idx].focusable = true;
        let hit = !self.ui.prev_disabled_ids.contains(&id)
            && (self.ui.clicked_id == Some(id) || self.ui.activated_id == Some(id));
        if hit {
            self.ui.consume_click();
        }
        hit
    }

    /// Marks this node hit-testable and returns `true` if double-clicked this frame.
    pub fn double_clicked(&mut self) -> bool {
        if !self.ui.nodes[self.node_idx].enabled {
            return false;
        }
        let id = self.ui.nodes[self.node_idx].id;
        let _ = self.ui.ids.register_interactive(id);
        self.ui.nodes[self.node_idx].hit_testable = true;
        !self.ui.prev_disabled_ids.contains(&id) && self.ui.double_clicked_id == Some(id)
    }

    /// Marks this node hit-testable and returns `true` if right-clicked this frame.
    pub fn right_clicked(&mut self) -> bool {
        if !self.ui.nodes[self.node_idx].enabled {
            return false;
        }
        let id = self.ui.nodes[self.node_idx].id;
        let _ = self.ui.ids.register_interactive(id);
        self.ui.nodes[self.node_idx].hit_testable = true;
        !self.ui.prev_disabled_ids.contains(&id) && self.ui.right_clicked_id == Some(id)
    }

    /// Marks this node hit-testable and returns `true` if the pointer is hovering over it.
    pub fn hovered(&mut self) -> bool {
        if !self.ui.nodes[self.node_idx].enabled {
            return false;
        }
        let id = self.ui.nodes[self.node_idx].id;
        self.ui.nodes[self.node_idx].hit_testable = true;
        !self.ui.prev_disabled_ids.contains(&id) && self.ui.hovered_id == Some(id)
    }

    /// Returns `true` if this node holds keyboard focus.
    pub fn focused(&self) -> bool {
        if !self.ui.nodes[self.node_idx].enabled {
            return false;
        }
        let id = self.ui.nodes[self.node_idx].id;
        !self.ui.prev_disabled_ids.contains(&id) && self.ui.focused_id == Some(id)
    }

    #[cfg(feature = "markdown")]
    pub(crate) fn into_rich_response(self, clicked_link: Option<String>) -> RichResponse<'a> {
        RichResponse {
            ui: self.ui,
            node_idx: self.node_idx,
            clicked_link,
        }
    }
}

/// Interactive response and style builder returned by `UiContext::btn`.
pub struct ButtonResponse<'a> {
    pub(super) ui: &'a mut UiContext,
    pub(super) node_idx: usize,
    pub(super) clicked: bool,
    pub(super) hovered: bool,
    pub(super) focused: bool,
}

impl ButtonResponse<'_> {
    /// Returns the deterministic `WidgetId` of this button.
    pub fn id(&self) -> WidgetId {
        self.ui.nodes[self.node_idx].id
    }

    /// Returns the laid-out `Rect` of this button from the previous frame, if available.
    pub fn prev_rect(&self) -> Option<Rect> {
        let id = self.id();
        self.ui.prev_rects.get(&id).copied()
    }

    /// Enables or disables this button, suppressing click/hover/focus and applying muted styling when `false`.
    pub fn enabled(mut self, enabled: bool) -> Self {
        let idx = self.node_idx;
        self.ui.set_subtree_enabled(idx, enabled);
        if !enabled {
            self.clicked = false;
            self.hovered = false;
            self.focused = false;
        }
        self
    }

    /// Returns `true` if the button was clicked or activated via keyboard in this frame.
    pub fn clicked(&self) -> bool {
        self.clicked && self.ui.nodes[self.node_idx].enabled
    }

    /// Returns `true` if the button was double-clicked in this frame.
    pub fn double_clicked(&self) -> bool {
        let id = self.id();
        self.ui.nodes[self.node_idx].enabled && self.ui.double_clicked_id == Some(id)
    }

    /// Returns `true` if the button was right-clicked in this frame.
    pub fn right_clicked(&self) -> bool {
        let id = self.id();
        self.ui.nodes[self.node_idx].enabled && self.ui.right_clicked_id == Some(id)
    }

    /// Returns `true` if the pointer is currently hovering over this button.
    pub fn hovered(&self) -> bool {
        self.hovered && self.ui.nodes[self.node_idx].enabled
    }

    /// Returns `true` if this button holds keyboard focus.
    pub fn focused(&self) -> bool {
        self.focused && self.ui.nodes[self.node_idx].enabled
    }
}
impl_style_methods!(ButtonResponse);

/// Interactive response and style builder returned by `TextInput`, `TextArea`, `UiContext::input`,
/// `UiContext::password_input`, and `UiContext::textarea`.
pub struct TextInputResponse<'a> {
    pub(crate) ui: &'a mut UiContext,
    pub(crate) node_idx: usize,
    pub(crate) changed: bool,
    pub(crate) submitted: bool,
}

impl TextInputResponse<'_> {
    /// Returns the deterministic `WidgetId` of this text input.
    pub fn id(&self) -> WidgetId {
        self.ui.nodes[self.node_idx].id
    }

    /// Returns the laid-out `Rect` of this text input from the previous frame, if available.
    pub fn prev_rect(&self) -> Option<Rect> {
        let id = self.id();
        self.ui.prev_rects.get(&id).copied()
    }

    /// Returns `true` if the text content changed on this frame.
    pub fn changed(&self) -> bool {
        self.changed && self.ui.nodes[self.node_idx].enabled
    }

    /// Returns `true` if `Enter` submitted this input or `submit_on_enter` textarea on this frame.
    pub fn submitted(&self) -> bool {
        self.submitted && self.ui.nodes[self.node_idx].enabled
    }

    /// Returns the last computed caret screen rectangle for this text input.
    pub fn caret_rect(&self) -> Option<Rect> {
        let id = self.id();
        self.ui.prev_caret_rects.get(&id).copied()
    }

    /// Returns `true` if this text input currently holds keyboard focus.
    pub fn focused(&self) -> bool {
        let id = self.id();
        self.ui.nodes[self.node_idx].enabled
            && !self.ui.prev_disabled_ids.contains(&id)
            && self.ui.focused_id == Some(id)
    }

    /// Returns `true` on the frame the pointer clicks or taps this text input, even when it is
    /// already focused (e.g. to reopen an on-screen keyboard). Keyboard input never sets it.
    pub fn clicked(&self) -> bool {
        let id = self.id();
        self.ui.nodes[self.node_idx].enabled
            && !self.ui.prev_disabled_ids.contains(&id)
            && self.ui.clicked_id == Some(id)
    }

    /// Returns `true` if this text input was double-clicked in this frame.
    pub fn double_clicked(&self) -> bool {
        let id = self.id();
        self.ui.nodes[self.node_idx].enabled
            && !self.ui.prev_disabled_ids.contains(&id)
            && self.ui.double_clicked_id == Some(id)
    }

    /// Returns `true` if this text input was right-clicked in this frame.
    pub fn right_clicked(&self) -> bool {
        let id = self.id();
        self.ui.nodes[self.node_idx].enabled
            && !self.ui.prev_disabled_ids.contains(&id)
            && self.ui.right_clicked_id == Some(id)
    }

    /// Returns `true` if the pointer is currently hovering over this text input.
    pub fn hovered(&self) -> bool {
        let id = self.id();
        self.ui.nodes[self.node_idx].enabled
            && !self.ui.prev_disabled_ids.contains(&id)
            && self.ui.hovered_id == Some(id)
    }

    /// Enables or disables this text input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        let idx = self.node_idx;
        self.ui.set_subtree_enabled(idx, enabled);
        if !enabled {
            self.changed = false;
            self.submitted = false;
        }
        self
    }
}
impl_style_methods!(TextInputResponse);

/// Interactive response and style builder returned by `UiContext::rich`.
pub struct RichResponse<'a> {
    pub(super) ui: &'a mut UiContext,
    pub(super) node_idx: usize,
    pub(super) clicked_link: Option<String>,
}

impl RichResponse<'_> {
    /// Returns the ID of the clicked or keyboard-activated link span, if any.
    pub fn clicked_link(&self) -> Option<&str> {
        self.clicked_link.as_deref()
    }

    /// Opens the clicked link via [`crate::App::open_url`] when its target uses `http://`, `https://`, or `mailto:`. Returns `true` if launched.
    pub fn open_clicked_url(&self, app: &mut crate::os::App) -> bool {
        if let Some(url) = self.clicked_link() {
            return app.open_url(url).is_ok();
        }
        false
    }
}
impl_style_methods!(RichResponse);
