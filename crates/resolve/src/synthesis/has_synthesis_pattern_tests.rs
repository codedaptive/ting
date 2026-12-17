// codechi:test zut
use super::has_synthesis_pattern;

#[test]
fn xml_extension_matches_even_when_empty() {
    // 4fdda779 callback-synthesizer.ts:5312
    assert!(has_synthesis_pattern("a.xml", ""));
    assert!(!has_synthesis_pattern("a.xmlx", ""));
}

#[test]
fn zut_a_svelte_path_always_feeds_synthesis() {
    // 4fdda779 callback-synthesizer.ts:5312
    for content in ["", "{data.title}", "hello"] {
        assert!(!has_synthesis_pattern("src/routes/+page.svelte.bak", content), "{content}");
        assert!(has_synthesis_pattern("src/routes/+page.svelte", content), "{content}");
    }
}

#[test]
fn zut_a_form_path_feeds_synthesis_even_when_empty() {
    // 4fdda779 callback-synthesizer.ts:5312: case-sensitive suffixes
    assert!(has_synthesis_pattern("a.dfm", ""));
    assert!(has_synthesis_pattern("a.fmx", ""));
    assert!(!has_synthesis_pattern("a.DFM", ""));
    assert!(!has_synthesis_pattern("a.dfmx", ""));
}

#[test]
fn zut_a_test_request_file_opens_synthesis_without_a_declaration_word() {
    // 4fdda779 callback-synthesizer.ts:5321, tier-synthesizer.ts:940-944
    let pest = "<?php\nuse function Pest\\Laravel\\get;\nit('ok', fn () => get('/'));\n";
    assert!(has_synthesis_pattern("tests/Feature/HomeTest.php", pest));
    assert!(!has_synthesis_pattern("app/Home.php", pest));
}

#[test]
fn jsx_markup_opens_synthesis() {
    // 4fdda779 callback-synthesizer.ts:5322
    assert!(has_synthesis_pattern("a.jsx", "</div>"));
    assert!(has_synthesis_pattern("a.jsx", "<Foo />"));
}

#[test]
fn uppercase_wrapper_arguments_open_synthesis() {
    // 4fdda779 callback-synthesizer.ts:75,5323-5324
    for content in ["styled(Button)", "memo( Card)", "forwardRef(Render)"] {
        assert!(has_synthesis_pattern("a.ts", content), "{content}");
    }
    assert!(!has_synthesis_pattern("a.ts", "styled(button)"));
}

#[test]
fn synthesis_wiring_go_paths_match_without_content() {
    assert!(has_synthesis_pattern("a.go", ""));
    assert!(has_synthesis_pattern("nested/main.go", "fn main() {}"));
    assert!(!has_synthesis_pattern("a.go.bak", ""));
}

#[test]
fn synthesis_wiring_each_declaration_word_matches() {
    for word in [
        "class", "interface", "protocol", "trait", "impl", "extends", "implements", "expect",
        "actual",
    ] {
        assert!(has_synthesis_pattern("a.rs", &format!("before ({word}) after")), "{word}");
    }
}

#[test]
fn synthesis_wiring_only_whole_case_sensitive_words_match() {
    for content in [
        "fn main() {}",
        "implementation",
        "className",
        "subinterface",
        "_trait",
        "expect2",
        "Actual",
        "",
    ] {
        assert!(!has_synthesis_pattern("a.rs", content), "{content}");
    }
    assert!(has_synthesis_pattern("a.rs", "impl S {}"));
}

#[test]
fn zut_a_const_alias_opens_synthesis_in_a_js_file_only() {
    // 4fdda779 callback-synthesizer.ts:5325, const-alias-synthesizer.ts:232-240
    assert!(has_synthesis_pattern("a.ts", "export const parse = marked;"));
    assert!(!has_synthesis_pattern("a.py", "export const parse = marked;"));
}
