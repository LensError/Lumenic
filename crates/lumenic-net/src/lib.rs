//! Bounded non-blocking HTTP/1.1 and RFC 6455 WebSocket clients for Lumenic.
#![warn(missing_docs)]
#![forbid(unsafe_code)]

/// Bounded HTTP/1.1 client with TLS (`rustls` on native) and `XMLHttpRequest` on `wasm32`.
pub mod http;
/// Bounded RFC 6455 WebSocket client (`std::net`/`rustls` on native, `web_sys::WebSocket` on `wasm32`).
pub mod ws;

pub use http::{HttpClient, HttpHandle, HttpLimits, HttpMethod, HttpRequest, HttpResponse};
pub use ws::{WsClient, WsLimits, WsMessage};
