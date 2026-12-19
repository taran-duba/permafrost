//! "8 of 39" progress for Download Changes and Upload Changes.
//!
//! The sync code reports through a `ProgressSink` and knows nothing about the
//! UI; the Tauri commands build a sink that emits the `lite-progress` event.

use std::fmt;
use std::path::Path;
use std::sync::Arc;

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    /// Files finished so far.
    pub done: usize,
    pub total: usize,
    /// The file being worked on, or empty once the last one is finished.
    pub name: String,
}

/// Where progress goes. The default drops it.
#[derive(Clone, Default)]
pub struct ProgressSink(Option<Arc<dyn Fn(Progress) + Send + Sync>>);

impl ProgressSink {
    pub fn new(f: impl Fn(Progress) + Send + Sync + 'static) -> Self {
        Self(Some(Arc::new(f)))
    }

    /// `done` of `total` files are finished and `path` is next.
    pub fn report(&self, done: usize, total: usize, path: &Path) {
        if let Some(f) = &self.0 {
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
