//! Small call-local fixtures for controller sections and delivery proof.

use shared::{FileRecord, Language, NodeKind};
use source_files::hash_content;

use tool_support_project::test_project::{file_record, node, TestProject};
/// `src/a.ts` on disk. Its record carries this text's size and rule 33 hash, so the file is current, not stale.
pub const SOURCE: &str = "export function alphaFlow() { return 1; }\n";

pub fn project() -> TestProject {
    let p = TestProject::with_rows(
        "explore-controller",
        &[node("alphaFlow", NodeKind::Function, "src/a.ts", Language::Typescript)],
        &[],
        &[FileRecord {
            content_hash: hash_content(SOURCE),
            size: SOURCE.len() as u64,
            ..file_record("src/a.ts", Language::Typescript, 1)
        }],
        true,
    );
    std::fs::create_dir_all(p.root().join("src")).unwrap();
    std::fs::write(p.root().join("src/a.ts"), SOURCE).unwrap();
    p
}
