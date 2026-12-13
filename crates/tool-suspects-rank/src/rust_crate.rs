//! `rust_crate`: the Cargo crate a Rust file belongs to (fork `rustCrate`).

use super::CargoMember;
use resolve::swift::module::ModuleOf;

/// The first member (longest directory first) whose `dir + "/"` prefixes the path, with `\` read as `/`; the root
/// member (`""`) matches every path. `None` when no member contains the file. The id is the member directory, the
/// name its crate name.
pub(crate) fn rust_crate(file_path: &str, members: &[CargoMember]) -> Option<ModuleOf> {
    let file = file_path.replace('\\', "/");
    members
        .iter()
        .find(|m| m.dir.is_empty() || file.strip_prefix(m.dir.as_str()).is_some_and(|rest| rest.starts_with('/')))
        .map(|m| ModuleOf { id: m.dir.clone(), name: m.name.clone() })
}
