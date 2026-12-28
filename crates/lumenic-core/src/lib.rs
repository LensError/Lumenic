//! Zero-dependency core primitives shared across the Lumenic workspace.
#![warn(missing_docs)]
#![forbid(unsafe_code)]

/// Bounded generic undo/redo history stack.
pub mod history;
/// Deterministic hierarchical FNV-1a widget ID scoping and collision tracking.
pub mod id;
/// Panic flush callback registry for crash-safe persistence under `panic = "abort"`.
pub mod panic_flush;
/// Spring, tween, FLIP layout animation, and ripple physics helpers.
pub mod physics;
/// Accessibility roles, inline rich-text spans, and lightweight SDF stroke segment types.
pub mod rich;
/// UTF-8 gap-buffer text editing engine with grapheme navigation and delta undo/redo.
pub mod text_edit;
/// Core geometry, color, input, theme, configuration, and error types.
pub mod types;
/// Platform-agnostic event-loop wake handle.
pub mod waker;

pub use history::History;
pub use id::{IdStack, WidgetId};
pub use panic_flush::{register_panic_flush, run_panic_flush_callbacks};
pub use physics::{FlipState, RippleEffect, SpringState, TweenState};
pub use rich::{OwnedSpan, Role, SpanKind, StrokeSegment};
pub use text_edit::TextEditState;
pub use types::{
    Align, Camera3D, Color, CsdAction, CsdStyle, CursorIcon, Decorations, Error, GestureResponse,
    Gradient, ImageFit, Justify, Key, LoopMode, MeshId, Modifiers, NodeId, PerfStats,
    PointerButton, PopoverId, Rect, RectShape, Span, TextAlign, TextureId, Theme, WindowConfig,
};
pub use waker::Waker;
