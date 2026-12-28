use std::fmt;
use std::sync::Arc;

/// Thread-safe handle that wakes the UI event loop from background threads or async completions.
#[derive(Clone, Default)]
pub struct Waker {
    inner: Option<Arc<dyn Fn() + Send + Sync>>,
}

impl Waker {
    /// Creates a `Waker` backed by the provided wake callback.
    pub fn from_fn(f: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            inner: Some(Arc::new(f)),
        }
    }

    /// Wakes the UI event loop so pending state changes are drawn.
    pub fn wake(&self) {
        if let Some(f) = &self.inner {
            f();
        }
    }
}

impl fmt::Debug for Waker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Waker")
            .field("active", &self.inner.is_some())
            .finish()
    }
}
