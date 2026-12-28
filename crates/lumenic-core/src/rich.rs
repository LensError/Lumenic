use crate::types::{Color, Span};

/// Accessibility and structural role emitted alongside `DrawList`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Root window frame.
    Window,
    /// Layout grouping container (`row`, `col`, `grid`, `zstack`).
    Container,
    /// Clickable button or interactive action element.
    Button,
    /// Binary switch control.
    Toggle,
    /// Binary or tri-state checkbox control.
    Checkbox,
    /// Exclusive radio button option.
    Radio,
    /// Continuous numeric range slider.
    Slider,
    /// Editable single-line or multi-line text field.
    TextInput,
    /// Collapsible choice menu / combobox.
    Dropdown,
    /// Topmost blocking dialog or popup overlay.
    Modal,
    /// Horizontal or vertical tab strip container.
    TabList,
    /// Selectable tab button inside a tab strip.
    Tab,
    /// Hierarchical tree view container.
    Tree,
    /// Expandable or leaf item inside a tree view.
    TreeItem,
    /// Popup menu or menu bar container.
    Menu,
    /// Action item inside a menu.
    MenuItem,
    /// Floating tooltip overlay.
    Tooltip,
    /// Determinate or indeterminate progress indicator.
    ProgressBar,
    /// Scrollable clipped viewport container.
    ScrollArea,
    /// Draggable split-pane divider handle.
    SplitDivider,
    /// Horizontal or vertical hairline separator.
    Divider,
    /// Static or selectable text block.
    Label,
    /// Raster or vector image element.
    Image,
    /// Custom 2D/3D hardware-accelerated viewport surface.
    Viewport,
}

/// Owned inline span style kind stored inside `DrawCmd::RichText`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanKind {
    /// Regular body text span.
    Text,
    /// Bold-weight inline span.
    Bold,
    /// Italicized inline span.
    Italic,
    /// Text rendered with a horizontal strike-through line.
    Strikethrough,
    /// Monospace inline pill background span.
    Code,
    /// Highlighted `@mention` badge span.
    Mention,
    /// Clickable underlined hyperlink span.
    Link,
    /// Plain monospace inline span without pill background.
    Mono,
}

/// Owned inline rich-text span recorded into `DrawList`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnedSpan {
    /// Visual and semantic span classification.
    pub kind: SpanKind,
    /// Display text content of the span.
    pub text: String,
    /// Target identifier or URL for [`SpanKind::Link`] spans.
    pub link_id: Option<String>,
    /// Optional explicit foreground color override.
    pub color: Option<Color>,
}

impl<'a> From<&Span<'a>> for OwnedSpan {
    fn from(span: &Span<'a>) -> Self {
        match *span {
            Span::Text(t) => Self {
                kind: SpanKind::Text,
                text: String::from(t),
                link_id: None,
                color: None,
            },
            Span::Bold(t) => Self {
                kind: SpanKind::Bold,
                text: String::from(t),
                link_id: None,
                color: None,
            },
            Span::Italic(t) => Self {
                kind: SpanKind::Italic,
                text: String::from(t),
                link_id: None,
                color: None,
            },
            Span::Strikethrough(t) => Self {
                kind: SpanKind::Strikethrough,
                text: String::from(t),
                link_id: None,
                color: None,
            },
            Span::Code(t) => Self {
                kind: SpanKind::Code,
                text: String::from(t),
                link_id: None,
                color: None,
            },
            Span::Mention(t) => Self {
                kind: SpanKind::Mention,
                text: String::from(t),
                link_id: None,
                color: None,
            },
            Span::Link { text, id } => Self {
                kind: SpanKind::Link,
                text: String::from(text),
                link_id: Some(String::from(id)),
                color: None,
            },
            Span::Colored { text, color } => Self {
                kind: SpanKind::Text,
                text: String::from(text),
                link_id: None,
                color: Some(color),
            },
            Span::Mono(t) => Self {
                kind: SpanKind::Mono,
                text: String::from(t),
                link_id: None,
                color: None,
            },
            Span::MonoColored { text, color } => Self {
                kind: SpanKind::Mono,
                text: String::from(text),
                link_id: None,
                color: Some(color),
            },
        }
    }
}

/// Lightweight SDF line segment primitive emitted via `DrawCmd::Segments`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokeSegment {
    /// Start point in `[0..1, 0..1]` normalized bounds (when `normalized = true`) or local logical points.
    pub p0: [f32; 2],
    /// End point in `[0..1, 0..1]` normalized bounds (when `normalized = true`) or local logical points.
    pub p1: [f32; 2],
    /// Stroke thickness in logical points (or fraction of `rect.w.min(rect.h)` when `normalized = true`).
    pub width: f32,
    /// Stroke RGBA color.
    pub color: Color,
}
