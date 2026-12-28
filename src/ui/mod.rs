#![forbid(unsafe_code)]

/// Immediate-mode UI context, 2-pass layout engine, and fluent style builders.
pub mod context;
/// Backend-agnostic GPU draw list and accessibility semantic tree types.
pub mod draw;
/// Spring, tween, FLIP layout animation, and ripple physics helpers.
pub use lumenic_core::physics;
/// Gap-buffer UTF-8 text editing engine with grapheme cursor and selection support.
pub use lumenic_core::text_edit;
/// Core geometry, color, input, theme, configuration, and error types.
pub use lumenic_core::types;
/// Higher-level composable UI controls and layout widgets.
pub mod widgets;

pub use context::{
    BoxStyle, ButtonResponse, DragGhostStyle, DragPayload, RichResponse, StyleBuilder,
    TextInputResponse, TooltipStyle, UiContext, Widget,
};
pub use draw::{DrawCmd, DrawList, OwnedSpan, Role, SemanticNode, SpanKind, StrokeSegment};
pub use text_edit::TextEditState;
pub use types::{
    Align, Camera3D, Color, CsdAction, CsdStyle, CursorIcon, Decorations, Error, GestureResponse,
    Gradient, ImageFit, Justify, Key, LoopMode, MeshId, Modifiers, NodeId, PerfStats,
    PointerButton, PopoverId, Rect, RectShape, Span, TextAlign, TextureId, Theme, WindowConfig,
};
pub use widgets::{
    fuzzy_match, Alert, AlertLevel, AlertResponse, AlertStyle, Breadcrumb, BreadcrumbStyle,
    CalendarDate, Chip, ChipResponse, ChipStyle, CommandItem, CommandPalette, CommandPaletteStyle,
    DatePicker, DatePickerStyle, Drawer, DrawerSide, DrawerStyle, FieldState, FormField,
    FormFieldStyle, FuzzyMatch, InlineEdit, InlineEditResponse, InlineEditStyle, MultiSelect,
    Pagination, PaginationStyle, Popover, PopoverPlacement, PopoverStyle, SearchInput,
    SearchInputResponse, SearchInputStyle, StepStatus, Stepper, StepperStyle, TagInput, TimeOfDay,
    TimePicker,
};
pub use widgets::{
    vlist_range_binary_search, Accordion, Button, Checkbox, CollapsingHeader, CollapsingStyle,
    ColorPicker, ColorPickerStyle, Combobox, Dropdown, DropdownStyle, Keybind, KeybindChord,
    MenuBar, MenuBarScope, MenuScope, MenuStyle, Modal, NumberInput, Numeric, ProgressBar, Radio,
    RadioGroup, RangeSlider, SegmentedControl, Slider, Spinner, SplitPane, TabResponse,
    TableColumn, TableState, Tabs, TabsStyle, TextArea, TextInput, ToastCloseStyle, ToastCorner,
    ToastItem, ToastLevel, ToastQueue, ToastStyle, Toggle, TreeNode, TreeStyle,
};
pub use widgets::{
    BarChart, ChartResponse, ChartSeries, ChartStyle, DockArea, DockAxis, DockNode, DockResponse,
    DockStyle, DockTree, DockZone, Knob, KnobStyle, LineChart, TabId, VirtualTree, VirtualTreeItem,
    VirtualTreeState, XyPad, XyPadStyle,
};
#[cfg(feature = "markdown")]
pub use widgets::{CodeBlock, Markdown, MarkdownStyle, SyntaxPalette};
