use ::resolve_base::context::ResolutionContext;

pub(crate) fn vb_project_file(dir: &str, ctx: &dyn ResolutionContext) -> Option<String> {
    let is_project = |name: &String| name.to_ascii_lowercase().ends_with(".vbproj");
    if let Some(source) = ctx.file_source() {
        return source
            .list_directory(&ctx.project_root()?.join(dir))
            .ok()?
            .entries
            .into_iter()
            .map(|entry| entry.name)
            .filter(is_project)
            .min();
    }
    let listing = std::fs::read_dir(ctx.project_root()?.join(dir)).ok()?;
    listing
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(is_project)
        .min()
}
