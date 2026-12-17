//! Java and Kotlin import statements read into mappings (fork `extractJavaImports`, import-resolver.ts:2418-2445).

use resolve_base_imports::extract_import_mappings;
use ::shared_model::Language;

/// Each mapping as `local<exported@source`, plus ` default` or ` ns` when flagged.
fn mappings(source: &str, language: Language) -> Vec<String> {
    extract_import_mappings("src/A.java", source, language)
        .iter()
        .map(|m| {
            let default = if m.is_default { " default" } else { "" };
            let ns = if m.is_namespace { " ns" } else { "" };
            format!("{}<{}@{}{default}{ns}", m.local_name, m.exported_name, m.source)
        })
        .collect()
}

#[test]
fn zut_extract_java_imports_table() {
    let cases: [(&str, Language, &str, &[&str]); 6] = [
        ("plain", Language::Java, "package p;\nimport org.lucee.lucli.StringOutput;\n", &["StringOutput<StringOutput@org.lucee.lucli.StringOutput"]),
        ("static", Language::Java, "import static com.acme.Util.helper;\n", &["helper<helper@com.acme.Util.helper"]),
        ("kotlin alias, no semicolon", Language::Kotlin, "import com.acme.Foo as Bar\nimport com.acme.Baz\n", &["Bar<Foo@com.acme.Foo", "Baz<Baz@com.acme.Baz"]),
        ("wildcard skipped", Language::Java, "import com.acme.*;\nimport com.acme.Kept;\n", &["Kept<Kept@com.acme.Kept"]),
        ("line comment skipped", Language::Java, "// import com.acme.Gone;\nimport com.acme.Kept;\n", &["Kept<Kept@com.acme.Kept"]),
        ("block comment skipped", Language::Kotlin, "/*\nimport com.acme.Gone\n*/\nimport com.acme.Kept\n", &["Kept<Kept@com.acme.Kept"]),
    ];
    for (name, language, source, expected) in cases {
        assert_eq!(mappings(source, language), expected, "{name}");
    }
}
