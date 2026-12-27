use super::Session;
use ::server_core::protocol::{ErrorCode, PROJECT_REGISTER_MESSAGE};
use serde_json::{json, Value};

impl Session {
    pub(super) fn project_register(
        &self,
        _params: Option<&Value>,
    ) -> Result<Value, (ErrorCode, String, Option<&'static str>)> {
        if !self.control_client {
            let message = "ccting/projectRegister is only for the ccting CLI".to_string();
            return Err((ErrorCode::InvalidRequest, message, None));
        }
        Ok(json!({"message": PROJECT_REGISTER_MESSAGE}))
    }
}
