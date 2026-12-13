//! Port of workspace-nested-globs.test.ts (the loader cases) and the manifest-entry reading of
//! workspace-package-entries.test.ts: members by glob, negation, nesting, path dependencies, declared entries.

use serde_json::json;

use resolve_base_packages::{load_workspace_packages, PackageEntries};
use resolve_base_model::context::MemoryContext;
use resolve_base_model::test_support::disk_context;

fn pkg(name: &str) -> String {
    json!({ "name": name }).to_string()
}

fn pnpm(globs: &[&str]) -> String {
    let items: Vec<String> = globs.iter().map(|g| format!("  - '{g}'")).collect();
    format!("packages:\n{}\n", items.join("\n"))
}

fn workspace(files: &[(&str, String)]) -> MemoryContext {
    disk_context(files)
}

fn members(ctx: &MemoryContext) -> Vec<String> {
    let ws = load_workspace_packages(ctx);
    ws.map(|w| {
        w.by_name
            .iter()
            .map(|(n, d)| format!("{n} -> {d}"))
            .collect()
    })
    .unwrap_or_default()
}

#[test]
fn reaches_pnpms_nested_members_through_packages_globstar_star() {
    let ctx = workspace(&[
        ("package.json", pkg("root")),
        ("pnpm-workspace.yaml", pnpm(&["apps/*", "packages/**/*"])),
        ("apps/web/package.json", pkg("@acme/web")),
        ("packages/cli/package.json", pkg("@acme/cli")),
        ("packages/internal/utils/package.json", pkg("@acme/utils")),
        ("packages/internal/ui/package.json", pkg("@acme/ui")),
        ("packages/internal/AGENTS.md", "# not a package\n".into()),
    ]);
    assert_eq!(
        members(&ctx),
        [
            "@acme/cli -> packages/cli",
            "@acme/ui -> packages/internal/ui",
            "@acme/utils -> packages/internal/utils",
            "@acme/web -> apps/web"
        ]
    );
}

#[test]
fn reaches_npms_nested_members_and_a_lone_globstar_counts_the_folder_itself() {
    let ctx = workspace(&[
        (
            "package.json",
            json!({"name": "root", "workspaces": ["libs/**/*", "tools/**"]}).to_string(),
        ),
        ("libs/common/package.json", pkg("@bw/common")),
        (
            "libs/tools/generator/core/package.json",
            pkg("@bw/generator-core"),
        ),
        ("tools/package.json", pkg("@bw/tools")),
        ("tools/lint/package.json", pkg("@bw/lint")),
    ]);
    assert_eq!(
        members(&ctx),
        [
            "@bw/common -> libs/common",
            "@bw/generator-core -> libs/tools/generator/core",
            "@bw/lint -> tools/lint",
            "@bw/tools -> tools"
        ]
    );
}

#[test]
fn matches_part_of_a_folder_name_a_choice_of_names_and_folders_below_the_wildcard() {
    let ctx = workspace(&[
        (
            "package.json",
            json!({"name": "root", "workspaces": ["packages/plugin-*", "{apps,sites}/*/web"]})
                .to_string(),
        ),
        ("packages/plugin-a/package.json", pkg("plugin-a")),
        ("packages/core/package.json", pkg("core")),
        ("apps/shop/web/package.json", pkg("shop-web")),
        ("apps/shop/package.json", pkg("shop")),
        ("sites/blog/web/package.json", pkg("blog-web")),
    ]);
    assert_eq!(
        members(&ctx),
        [
            "blog-web -> sites/blog/web",
            "plugin-a -> packages/plugin-a",
            "shop-web -> apps/shop/web"
        ]
    );
}

#[test]
fn leaves_out_what_a_negated_glob_matches_wherever_it_is_listed() {
    let yaml = "packages:\n  - '!packages/legacy'\n  - packages/*\n  - \"apps/**\"\n  - \"!**/example\"\n  - '!examples/with-*'\n  - examples/*\n";
    let ctx = workspace(&[
        ("package.json", pkg("root")),
        ("pnpm-workspace.yaml", yaml.into()),
        ("packages/core/package.json", pkg("core")),
        ("packages/legacy/package.json", pkg("legacy")),
        ("apps/mobile/package.json", pkg("mobile")),
        (
            "apps/mobile/native/example/package.json",
            pkg("mobile-example"),
        ),
        ("examples/basic/package.json", pkg("example-basic")),
        ("examples/with-nx/package.json", pkg("example-nx")),
    ]);
    assert_eq!(
        members(&ctx),
        [
            "core -> packages/core",
            "example-basic -> examples/basic",
            "mobile -> apps/mobile"
        ]
    );
}

mod membership;
mod entries;
