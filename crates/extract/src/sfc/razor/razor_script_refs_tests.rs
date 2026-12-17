// codechi:test rit
//! Fork `processScriptBlocks` reference collection.

use super::razor_script_refs::razor_script_refs;
use ::shared::Language;

fn refs(source: &str) -> ::shared::ExtractionResult {
    razor_script_refs(
        "Views/Test.cshtml",
        &source.encode_utf16().collect::<Vec<_>>(),
        "component",
    )
}

#[test]
fn comment_blanked_script_is_skipped() {
    assert!(refs("@* <script>hidden();</script> *@")
        .unresolved_references
        .is_empty());
}

#[test]
fn non_javascript_type_is_skipped() {
    assert!(refs("<script type='text/html'>hidden();</script>")
        .unresolved_references
        .is_empty());
}

#[test]
fn own_name_is_suppressed_across_blocks() {
    let r = refs("<script>ownName(); external();</script>\n<script>function ownName() {}</script>");
    assert!(r
        .unresolved_references
        .iter()
        .all(|x| x.reference_name != "ownName"));
    assert!(r
        .unresolved_references
        .iter()
        .any(|x| x.reference_name == "external"));
    assert!(r.nodes.is_empty() && r.edges.is_empty() && r.errors.is_empty());
}

#[test]
fn script_reference_line_is_moved_and_owner_and_path_set() {
    let r = refs("before\n<script>\n  external();\n</script>");
    assert!(r
        .unresolved_references
        .iter()
        .any(|x| x.reference_name == "external"
            && x.line == 3
            && x.from_node_id == "component"
            && x.file_path.as_deref() == Some("Views/Test.cshtml")
            && x.language == Some(Language::Javascript)));
}

#[test]
fn typescript_attribute_sets_reference_language() {
    let r = refs("<script lang='ts'>const n: number = typedHelper(1);</script>");
    assert!(r
        .unresolved_references
        .iter()
        .any(|x| x.reference_name == "typedHelper" && x.language == Some(Language::Typescript)));
}

#[test]
fn a_self_closing_script_does_not_swallow_the_following_inline_script() {
    let r = refs("<script src=\"/external.js\" />\n<script>\n  inlineCall();\n</script>");
    assert!(r.unresolved_references.iter().any(|x| x.reference_name == "inlineCall"
        && x.line == 3
        && x.from_node_id == "component"
        && x.language == Some(Language::Javascript)));
}
