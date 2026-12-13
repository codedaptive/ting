//! `vb_project_of`: the VB.NET project a file belongs to.

use resolve_base_model::context::ResolutionContext;

/// The directory of the nearest directory holding a `.vbproj`, at or above `file`'s own directory, project-relative
/// with `""` for the root (fork `projectOf` and `projectOfDir`, vbnet-receivers.ts:609-635); `None` with no project
/// root, or when no directory up to the root holds one.
pub fn vb_project_of(file: &str, ctx: &dyn ResolutionContext) -> Option<String> {
    let mut dir = file.rfind('/').map_or("", |cut| &file[..cut]);
    loop {
        if vb_project_file(dir, ctx).is_some() {
            return Some(dir.to_string());
        }
        if dir.is_empty() {
            return None;
        }
        dir = dir.rfind('/').map_or("", |cut| &dir[..cut]);
    }
}

/// A VB.NET project's root namespace and project-wide imports, lowercased (fork `VbProjectInfo`,
/// vbnet-receivers.ts:643-648).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VbProjectInfo {
    /// The root namespace every file of the project declares its namespaces inside, as segments.
    pub root: Vec<String>,
    /// The namespaces the project imports into every file (`<Import Include="…" />`).
    pub imports: Vec<String>,
}

/// The name of a `.vbproj` file (the suffix matched case aside) directly in `dir` (project-relative, `""` for the
/// root), the first by name; `None` with no project root, no such file, or a directory that cannot be listed. The
/// directory is listed on disk under `ctx.project_root()`, as the fork lists it (`fs.readdirSync`,
/// vbnet-receivers.ts:617, :663): the graph holds no project files.
pub(crate) fn vb_project_file(dir: &str, ctx: &dyn ResolutionContext) -> Option<String> {
    let listing = std::fs::read_dir(ctx.project_root()?.join(dir)).ok()?;
    listing
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.to_ascii_lowercase().ends_with(".vbproj"))
        .min()
}
