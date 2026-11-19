//! The JSON shape of one hop, sink or control.

use super::record::{Control, Hop, Sink};
use serde_json::json;

impl Hop {
    pub(super) fn json(&self) -> serde_json::Value {
        json!({"path": self.path, "line": self.line, "what": self.what})
    }
}

impl Sink {
    pub(super) fn json(&self) -> serde_json::Value {
        json!({
            "path": self.path, "line": self.line, "class": self.class,
            "statement": self.statement,
            "id": repo::id::make('r', self.class, &self.path, "", 0),
        })
    }
}

impl Control {
    pub(super) fn json(&self) -> serde_json::Value {
        json!({"path": self.path, "line": self.line, "kind": self.kind})
    }
}
