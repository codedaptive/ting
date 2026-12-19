use super::render_unread_index::render_unread_index;
use cli_support::{Glyphs, ASCII_GLYPHS, PLAIN_COLORS};
use serde_json::{json, Value};
use std::path::Path;

#[test]
fn status_deadline_unread_index() {
    let glyphs = Glyphs { colors: PLAIN_COLORS, ..ASCII_GLYPHS };
    for json in [false, true] {
        let mut out = Vec::new();
        render_unread_index(
            Path::new("/repo"), Path::new("/repo/.data"), &["indexSync", "layerBuild"], json, &glyphs, &mut out,
        ).unwrap();
        if json {
            assert_eq!(serde_json::from_slice::<Value>(&out).unwrap(), json!({
                "initialized": true, "version": env!("CARGO_PKG_VERSION"),
                "projectPath": "/repo", "indexPath": "/repo/.data",
                "notReadInTime": ["index", "fileCount", "nodeCount", "edgeCount", "nodesByKind",
                    "languages", "filesByLanguage", "parsedFilesByLanguage", "unparsedLanguages", "pendingRefs",
                    "reindexRecommended", "frameworksChangedSinceIndex", "filesNeedingReindex", "filesWithParseErrors",
                    "pendingChanges", "layerBuild", "indexSync"]
            }));
        } else {
            assert_eq!(String::from_utf8(out).unwrap(), concat!(
                "\nTing Status\n\nProject: /repo\n",
                "Not read in time: index format and state, counts, file health, changes on disk, layer build, index sync\n"
            ));
        }
    }
}
