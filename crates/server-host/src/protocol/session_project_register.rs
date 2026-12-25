//! `Session::project_register`: the `ccting/projectRegister` request.

use super::absolute_param::absolute_param;
use super::Session;
use ::builder::registry::ProjectKind;
use ::server_core::projects::folder_key;
use ::server_core::protocol::ErrorCode;
use ::watch_sync::WatchSyncError;
use serde_json::Value;

impl Session {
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
        let folder = params.and_then(|p| p.get("folder")).and_then(Value::as_str);
        let internal = |message: &str| Err((ErrorCode::InternalError, message.to_string(), None));
        let Some(builder) = &self.engine.builder else {
            return internal("the server has no index builder");
        };
        let key = folder_key(&root, folder);
        match builder.register(root, &base.to_string_lossy(), kind, key.as_deref()) {
            None => internal("the index builder is not running"),
            Some(Ok(record)) => serde_json::to_value(record).map_err(|e| (ErrorCode::InternalError, e.to_string(), None)),
            Some(Err(WatchSyncError::LockUnavailable(m) | WatchSyncError::Failed(m) | WatchSyncError::NotHeld(m))) => {
                Err((ErrorCode::InternalError, m, None))
            }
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
