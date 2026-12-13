//! `Session::project_register`: the `ccting/projectRegister` request.

use super::absolute_param::absolute_param;
use super::Session;
use ::builder::registry::ProjectKind;
use ::server_core_wire::protocol::ErrorCode;
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};
use std::path::Path;

impl Session {
    /// The `result` of `ccting/projectRegister {root, base, kind}`, or the error to reply with (code, message,
    /// and no `errorName`). A session that is not the ccting CLI's control connection is refused first, invalid
    /// request ("ccting/projectRegister is only for the ccting CLI"). Params are then checked in order, each
    /// failure invalid params: `root`, then `base`, each present, a non-blank string and absolute
    /// (`absolute_param`); then `kind`, a `ProjectKind` spelling ("Unknown kind: <kind>", `undefined` when
    /// missing). The registration goes to the engine's builder, which checks the base and writes the registry, and
    /// the request waits for it with no timer. The result is the `RegisteredProject` record the builder wrote.
    /// Internal errors: no builder on the engine ("the server has no index builder"), a builder that cannot help
    /// ("the index builder is not running"), and the builder's failure with its message unchanged.
    pub(super) fn project_register(
        &self,
        params: Option<&Value>,
    ) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
        if !self.control_client {
            let message = "ccting/projectRegister is only for the ccting CLI".to_string();
            return Err((ErrorCode::InvalidRequest, message, None));
        }
        let unnamed = |(code, message): (ErrorCode, String)| (code, message, None);
        let root = absolute_param(params, "root").map_err(unnamed)?;
        let base = absolute_param(params, "base").map_err(unnamed)?;
        let kind = project_kind(params.and_then(|p| p.get("kind"))).map_err(unnamed)?;
        let internal = |message: &str| Err((ErrorCode::InternalError, message.to_string(), None));
        let Some(builder) = &self.engine.builder else {
            return internal("the server has no index builder");
        };
        match builder.register(root, &base.to_string_lossy(), kind) {
            None => internal("the index builder is not running"),
            Some(Ok(record)) => {
                serde_json::to_value(record).map_err(|e| (ErrorCode::InternalError, e.to_string(), None))
            }
            Some(Err(
                WatchSyncError::LockUnavailable(m) | WatchSyncError::Failed(m) | WatchSyncError::NotHeld(m),
            )) => Err((ErrorCode::InternalError, m, None)),
        }
    }
}

/// The `ProjectKind` `kind` spells, or the invalid-params error "Unknown kind: <kind>" (`undefined` when missing).
fn project_kind(kind: Option<&Value>) -> Result<ProjectKind, (ErrorCode, String)> {
    let unknown = |shown: String| Err((ErrorCode::InvalidParams, format!("Unknown kind: {shown}")));
    match kind {
        None => unknown("undefined".to_string()),
        Some(Value::String(spelled)) => {
            ProjectKind::try_from(spelled.clone()).or_else(|_| unknown(spelled.clone()))
        }
        Some(other) => unknown(other.to_string()),
    }
}

impl Session {
    /// The `result` of `ccting/releaseProject {root}`, or the error to reply with: a missing, non-string or
    /// blank `root` is invalid params ("Missing root"); otherwise the engine lets go of the project at `root`
    /// (`OpenProjects::release`) and the answer is `{"released": true}`, given only once it has, whether or not
    /// the engine held it. As the fork's session: the request is the server's control surface (a CLI asks
    /// before it takes a project's writer lock), not a tool call, so `root` names any project the server may
    /// hold for any session and is not checked against this session's anchor.
    pub(super) fn release_project(&self, params: Option<&Value>) -> Result<Value, (ErrorCode, String)> {
        let root = match params.and_then(|p| p.get("root")).and_then(Value::as_str) {
            Some(root) if !root.trim().is_empty() => root,
            _ => return Err((ErrorCode::InvalidParams, "Missing root".to_string())),
        };
        self.engine.projects.release(Path::new(root));
        Ok(json!({"released": true}))
    }
}
