use crate::kernel::deterministic::global_seed;
use serde::{Deserialize, Serialize};
use std::fmt;

macro_rules! define_strong_id {
    ($name:ident, $prefix:expr) => {
        #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub struct $name(pub String);

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl $name {
            pub fn new() -> Self {
                Self(global_seed().generate_id($prefix))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }
    };
}

define_strong_id!(WorkspaceId, "WS");
define_strong_id!(ExecutionId, "EXEC");
define_strong_id!(NodeId, "NODE");
define_strong_id!(SessionId, "SESS");
define_strong_id!(GoalId, "GOAL");
define_strong_id!(ToolId, "TOOL");
define_strong_id!(EventId, "EVT");
define_strong_id!(CorrelationId, "CORR");
define_strong_id!(CausationId, "CAUS");
define_strong_id!(SpanId, "SPAN");
define_strong_id!(TraceId, "TRC");
define_strong_id!(MissionId, "MSN");
define_strong_id!(ArtifactId, "ART");
