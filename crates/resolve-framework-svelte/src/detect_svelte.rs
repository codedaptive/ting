//! Svelte detection (fork 4fdda779 src/resolution/frameworks/svelte.ts:53-70): a truthy `svelte` or `@sveltejs/kit`
//! entry in `package.json`'s dependencies (devDependencies overriding, as the fork's object spread does), else any
//! `.svelte` file in the index.

use resolve_framework_syntax::is_truthy;
use ::resolve_base_model::context::ResolutionContext;
use serde_json::{Map, Value};

pub(crate) fn detect_svelte(ctx: &dyn ResolutionContext) -> bool {
    let declared = ctx
        .read_file("package.json")
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .is_some_and(|pkg| {
            let mut deps = Map::new();
            for section in ["dependencies", "devDependencies"] {
                if let Some(Value::Object(entries)) = pkg.get(section) {
                    deps.extend(entries.clone());
                }
            }
            ["svelte", "@sveltejs/kit"]
                .iter()
                .any(|name| deps.get(*name).is_some_and(is_truthy))
        });
    declared || ctx.get_all_files().iter().any(|file| file.ends_with(".svelte"))
}
