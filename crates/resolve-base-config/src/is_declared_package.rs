//! `ProjectConfig::is_declared_package`: is a specifier a package from outside the repository?

use super::node_builtins::is_node_builtin;
use super::project_config::ProjectConfig;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths::dir_of;

/// The package a specifier names: `@scope/name` or the first segment.
fn package_name(source: &str) -> String {
    let mut parts = source.split('/');
    let first = parts.next().unwrap_or("");
    match (source.starts_with('@'), parts.next()) {
        (true, Some(second)) => format!("{first}/{second}"),
        _ => first.to_string(),
    }
}

/// The framework a virtual specifier belongs to: SvelteKit's `$app/...`, Astro's `astro:...`.
fn framework_provider(source: &str) -> Option<&'static str> {
    if source.starts_with("astro:") {
        return Some("astro");
    }
    let sveltekit = ["$app", "$env", "$service-worker"].iter().any(|p| {
        source == *p
            || source
                .strip_prefix(p)
                .is_some_and(|rest| rest.starts_with('/'))
    });
    sveltekit.then_some("@sveltejs/kit")
}

impl ProjectConfig {
    /// Whether `source` is a package from outside the repository: the file's `package.json` (or an enclosing one)
    /// declares it, or it is a Node built-in or a runtime's virtual module. A specifier nothing declares is an alias
    /// the resolver does not know (SvelteKit's `$lib/...`, a nested app's own `@/...`) and stays the project's.
    pub fn is_declared_package(
        &self,
        ctx: &dyn ResolutionContext,
        source: &str,
        from_file: &str,
    ) -> bool {
        let runtime = ["node:", "bun:", "jsr:", "npm:", "http:", "https:"]
            .iter()
            .any(|p| source.starts_with(p));
        if runtime || source.starts_with("@std/") || is_node_builtin(source) {
            return true;
        }
        let name = package_name(source);
        let scope = self.manifest_scope(ctx, dir_of(from_file));
        if scope.own.contains(&name) {
            return false;
        }
        if scope.deps.contains(&name) {
            return true;
        }
        framework_provider(source).is_some_and(|provider| {
            !scope.own.contains(provider)
                && !self
                    .workspace(ctx)
                    .is_some_and(|ws| ws.by_name.contains_key(provider))
        })
    }
}
