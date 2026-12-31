use crate::layer_file::OverrideCause;
use crate::row::RowError;

pub(super) struct OverrideCauseText;

impl OverrideCauseText {
    pub(super) fn encode(cause: &OverrideCause) -> String {
        match cause {
            OverrideCause::Name(name) => format!("name:{name}"),
            OverrideCause::ModuleConfigurationFile(path) => format!("module-config:{path}"),
            OverrideCause::UnpairedNode(id) => format!("node:{id}"),
        }
    }

    pub(super) fn decode(text: &str) -> Result<OverrideCause, RowError> {
        let unknown = || RowError::UnknownValue { column: "cause", value: text.into() };
        match text.split_once(':') {
            Some(("name", name)) => Ok(OverrideCause::Name(name.into())),
            Some(("module-config", path)) => Ok(OverrideCause::ModuleConfigurationFile(path.into())),
            Some(("node", id)) => Ok(OverrideCause::UnpairedNode(id.into())),
            _ => Err(unknown()),
        }
    }
}
