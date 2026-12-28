#![forbid(unsafe_code)]

/// Bounded undo/redo value history stack.
pub use lumenic_core::history;
/// Deterministic hierarchical FNV-1a widget ID stack.
pub use lumenic_core::id;
/// Global panic-flush callback registry for `panic = "abort"` persistence.
pub use lumenic_core::panic_flush;

/// JSON-RPC 2.0 MCP UI inspection and automation server.
pub mod mcp;
/// Traversal-resistant storage sandbox (`SafeDir`) with `localStorage` support on `wasm32`.
pub mod sandbox;
