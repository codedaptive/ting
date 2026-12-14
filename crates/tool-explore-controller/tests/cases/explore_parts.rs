use crate::explore_test_fixture::project;
use explore_fixtures::ALPHA_SOURCE as SOURCE;
use tool_protocol::FreshSync;
use project_fake::session::RecordingSync;
use std::cell::RefCell;
use tool_explore_controller::explore_parts;

/// `src/a.ts` edited on disk after indexing: same length as the indexed text, different content.
const EDITED: &str = "export function alphaFlow() { return 2; }\n";

#[test]
fn explore_parts_catch_up_rows_and_stale_fallback() {
    let rows = [
        // (name, disk text, lent sync that catches up?, syncs asked, source shown, `Stale:` line)
        ("stale, catch_up brings it level: source shown", EDITED, Some(true), 1, true, false),
        ("stale, catch_up leaves it: stale fallback", EDITED, Some(false), 1, false, true),
        ("stale, no sync: no catch_up, stale fallback", EDITED, None, 0, false, true),
        ("fresh with a sync: no catch_up", SOURCE, Some(true), 0, true, false),
    ];
    for (name, on_disk, catches_up, syncs, shown, listed) in rows {
        let fixture = project();
        // The controller checks the checkout for pending changes. The renderer reads the project.
        let edit = |root: &std::path::Path, text: &str| {
            let path = root.join("src/a.ts");
            std::fs::write(&path, text).unwrap();
            fixture.sources.overwrite(&path, text, 1000).unwrap();
        };
        edit(&fixture.root, on_disk);
        let sync = catches_up.map(|catches_up| RecordingSync::new(move |root| {
            if catches_up {
                edit(root, SOURCE);
            }
            Ok(usize::from(catches_up))
        }));
        let files = RefCell::default();
        let (result, _) = explore_parts(
            &fixture,
            "alphaFlow",
            &serde_json::Map::new(),
            None,
            true,
            sync.as_ref().map(|s| s as &dyn FreshSync),
            &files,
        );
        let text = &result.content[0].text;
        assert!(!result.is_error, "{name}: {text}");
        assert_eq!(sync.map_or(0, |s| s.roots.lock().unwrap().len()), syncs, "{name}");
        assert_eq!(text.contains("alphaFlow() { return 1; }"), shown, "{name}: {text}");
        assert!(!text.contains("return 2;"), "{name}: {text}");
        assert_eq!(text.contains("\nStale: src/a.ts\n"), listed, "{name}: {text}");
        assert_eq!(text.contains("Stale:"), listed, "{name}: {text}");
        assert_eq!(files.into_inner(), ["src/a.ts"], "{name}: files noted");
    }
}
