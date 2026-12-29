use crate::rust::modules::rust_module_path;
use crate::rust::{RustCx, RustMemo};
use crate::{ModulePath, NotRead};
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_path::{build_python_module_index, python_dotted_name};

pub fn module_path(
    ctx: &dyn ResolutionContext,
    file: &str,
    language: &str,
) -> Result<Option<ModulePath>, NotRead> {
    Ok(match language {
        "rust" if file.ends_with(".rs") => {
            let memo = RustMemo::default();
            rust_module_path(file, RustCx { ctx, memo: &memo })
        }
        "python" if file.ends_with(".py") => python_dotted_name(file, &build_python_module_index(ctx))
            .map(|module_path| ModulePath { module_path, crate_name: None, parent: None }),
        _ => None,
    })
}
