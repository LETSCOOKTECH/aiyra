use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SuccessCriteria {
    FileExists { path: String },
    FileContains { path: String, content: String },
    // Later:
    // ApiResponseMatches { url: String, status: u16 },
    // CommandSucceeds { command: String },
}
