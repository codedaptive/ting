//! `read_vb_project_info`: a file's VB.NET project's root namespace and project-wide imports.

use std::sync::LazyLock;

use resolve_base_model::context::ResolutionContext;
use regex::Regex;

use crate::vb_project_of::vb_project_file;
use crate::vb_project_of::vb_project_of;
use crate::vb_project_of::VbProjectInfo;

/// `<RootNamespace>…</RootNamespace>`; `[0-9A-Za-z_.]` is the fork's ASCII `[\w.]`.
static ROOT_NAMESPACE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"(?i)<RootNamespace>\s*([0-9A-Za-z_.]*)\s*</RootNamespace>").ok()
});

/// `<Import Include="…"`.
static IMPORT: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r#"(?i)<Import\s+Include\s*=\s*"([0-9A-Za-z_.]+)""#).ok());

/// The root namespace and project-wide imports of `file`'s VB.NET project, lowercased (fork `projectInfo`,
/// vbnet-receivers.ts:650-675). The root is the project file's `<RootNamespace>`, else the project file's name without
/// `.vbproj`, split at `.` with empty segments dropped; the imports are its `<Import Include="…" />` items in order.
/// Both are empty when the file is in no project or the project file cannot be read.
pub fn read_vb_project_info(file: &str, ctx: &dyn ResolutionContext) -> VbProjectInfo {
    let Some(dir) = vb_project_of(file, ctx) else {
        return VbProjectInfo::default();
    };
    let Some(name) = vb_project_file(&dir, ctx) else {
        return VbProjectInfo::default();
    };
    let path = if dir.is_empty() { name.clone() } else { format!("{dir}/{name}") };
    let Some(text) = ctx.read_file(&path) else {
        return VbProjectInfo::default();
    };
    let declared = ROOT_NAMESPACE
        .as_ref()
        .and_then(|re| re.captures(&text))
        .and_then(|caps| caps.get(1))
        .map(|m| m.as_str());
    // The listing matched the suffix case aside, so its last 7 bytes are `.vbproj` in some case.
    let root = declared.unwrap_or(&name[..name.len() - ".vbproj".len()]);
    VbProjectInfo {
        root: root.to_lowercase().split('.').filter(|s| !s.is_empty()).map(str::to_string).collect(),
        imports: IMPORT
            .as_ref()
            .map(|re| re.captures_iter(&text).map(|caps| caps[1].to_lowercase()).collect())
            .unwrap_or_default(),
    }
}
