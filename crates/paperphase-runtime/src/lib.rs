//! Compiled plugin feasibility harness. The `paperphase_v0` ABI is experimental.

mod reference;
mod runtime;
pub use reference::ReferenceData;
pub use wasmtime::Error as RuntimeError;

pub use paperphase_core::{Dataset, Field, FieldKind};
pub use runtime::{
    FetchFailure, Limits, PluginRuntime, PreparedPlugin, RunAttempt, RunConfig, RunMetrics,
    RunResult, fetch_failure, shared_http_client,
};
