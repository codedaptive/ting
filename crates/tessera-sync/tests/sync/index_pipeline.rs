//! Indexing end to end: a multi-language cold build resolved into a store and read back, plus root-aware scan
//! configuration and explicit overrides across project builds, syncs and watcher scope.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use ::shared_model::ScanConfig;
use ::source_data::PROJECT_CONFIG_FILENAME;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::store_handle::Store;
use ::index_project::build_project_index;
use ::index_build::index_repo;
use ::index_project::sync_project_index;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::index_types::ResolutionOutcome;

use crate::support::{git, temp_tree, write};

const MAPPER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<mapper namespace=\"com.acme.UserMapper\">\n  <select id=\"findUser\">select * from users</select>\n</mapper>\n";

/// Rust (a module root, two modules with a call across them, and one file recovered by the walker), Swift,
/// TypeScript, yaml, a MyBatis mapper, extracted ArkTS, and a .txt file mapped to unknown, which no extractor serves.
fn repository(root: &std::path::Path) {
    write(root, "src/greet.rs", "use crate::helper::helper;\npub fn greet() {\n    helper();\n}\n");
    write(root, "src/lib.rs", "mod greet;\nmod helper;\n");
    write(root, "src/helper.rs", "pub fn helper() {}\n");
    write(root, "src/broken.rs", "fn broken( {\n");
    write(
        root,
        "Sources/App/Model.swift",
        "class Model {\n    func load() {}\n}\n",
    );
    write(
        root,
        "web/app.ts",
        "export function render(): void {}\nexport class Widget {}\n",
    );
    write(root, "config/settings.yaml", "server:\n  port: 8080\n");
    write(root, "res/UserMapper.xml", MAPPER);
    write(
        root,
        "app/Index.ets",
        "@Entry\n@Component\nstruct Index {\n  build() {\n    Text('hello')\n  }\n}\n",
    );
    write(root, "notes/todo.txt", "Remember this.\n");
}

/// Whether the index at `db` has a file record for `rel`.
fn indexed(db: &Path, rel: &str) -> bool {
    Store::open_reader(db).unwrap().file_by_path(rel).unwrap().is_some()
}

mod languages;
mod settings;
mod includes;

pub(crate) fn cases(cases: &mut crate::Cases) {
    languages::cases(cases);
    settings::cases(cases);
    includes::cases(cases);
}
