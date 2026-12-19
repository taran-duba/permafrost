//! "8 of 39" progress for Download Changes and Upload Changes.
//!
//! The sync code reports through a `ProgressSink` and knows nothing about the
//! UI; the Tauri commands build a sink that emits the `lite-progress` event.

use std::fmt;
use std::path::Path;
use std::sync::Arc;

use serde::Serialize;
use tokio::sync::Notify;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    /// Files finished so far.
    pub done: usize,
    pub total: usize,
    /// The file being worked on, or empty once the last one is finished.
    pub name: String,
}

/// Where progress goes, and optionally a Cancel signal coming back. The default
/// drops progress and can't be cancelled.
#[derive(Clone, Default)]
pub struct ProgressSink {
    on_progress: Option<Arc<dyn Fn(Progress) + Send + Sync>>,
    cancel: Option<Arc<Notify>>,
}

impl ProgressSink {
    pub fn new(f: impl Fn(Progress) + Send + Sync + 'static) -> Self {
        Self { on_progress: Some(Arc::new(f)), cancel: None }
    }

    /// Let `cancel.notify_one()` stop the transfer this sink is attached to.
    pub fn with_cancel(mut self, cancel: Arc<Notify>) -> Self {
        self.cancel = Some(cancel);
        self
    }

    /// Resolves when Cancel is pressed; never resolves without a cancel signal.
    pub async fn cancelled(&self) {
        match &self.cancel {
            Some(n) => n.notified().await,
            None => std::future::pending().await,
        }
    }

    /// `done` of `total` files are finished and `path` is next.
    pub fn report(&self, done: usize, total: usize, path: &Path) {
        if let Some(f) = &self.on_progress {
            let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            f(Progress { done, total, name });
        }
    }
}

impl fmt::Debug for ProgressSink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProgressSink")
    }
}
