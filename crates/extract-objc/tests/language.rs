use extract_base_context::contracts::language;
use extract_probes::memory_walk;
use shared_model::Language;

#[test]
fn objc_grammar() {
    language(
        &extract_objc::ObjcExtractor, Language::Objc, "a.m",
        "@interface Box\n- (int)size;\n@end\n", memory_walk,
    );
}
