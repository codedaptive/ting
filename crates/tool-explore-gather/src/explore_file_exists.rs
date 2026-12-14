//! Missing path pins are ordinary misses; failed filesystem probes are not.
use graph_disk::path_within_root;
use tool_protocol::ProjectHandle;
pub(crate) fn explore_file_exists(project: &dyn ProjectHandle, path: &str) -> Result<bool, String> {
    match project.sources().stat(&project.root().join(path)) {
        Ok(_) => Ok(path_within_root(project.root(), path).is_some()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        // SourceRead rejects non-files as InvalidInput. A NUL is an invalid path even before lookup.
        Err(error) if error.kind() == std::io::ErrorKind::InvalidInput && !path.contains('\0') => Ok(false),
        Err(error) => Err(format!("checking source `{path}`: {error}")),
    }
}
