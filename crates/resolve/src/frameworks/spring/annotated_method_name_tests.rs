// codechi:test zut
use super::annotated_method_name::annotated_method_name;
use ::shared::Language;

// Fork frameworks.test.ts:1204-1245; java.ts:663-733.
#[test]
fn zut_stacked_annotations_and_generic_types_identify_declared_method() {
    let java = "@GetMapping(\"/x\")\n@Operation(summary = \"List (all) items\")\nstatic <T extends Comparable<T>> java.util.Map<String, java.util.List<T>>[] typeParams() {}";
    assert_eq!(annotated_method_name(java, 0, Language::Java).as_deref(), Some("typeParams"));
    let kotlin = "@GetMapping(\"/x\")\n@ResponseBody\ninternal suspend fun <T> generic(): List<T> = emptyList()";
    assert_eq!(annotated_method_name(kotlin, 0, Language::Kotlin).as_deref(), Some("generic"));
}

// Fork frameworks.test.ts:1247-1259.
#[test]
fn zut_field_and_constructor_do_not_capture_following_method() {
    for decl in ["private final ItemService service;", "ItemController(ItemService service) { }"] {
        let src = format!("@GetMapping(\"/x\")\n{decl}\npublic String next() {{ return \"next\"; }}");
        assert_eq!(annotated_method_name(&src, 0, Language::Java), None);
    }
}
