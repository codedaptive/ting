// codechi:test rit
//! A Kotlin file's package and imports, read from its header. Expected values from the fork's `kotlinFileScope`
//! patterns (name-matcher.ts:9120-9136).

use crate::name_match::ExactNameMemo;
use super::kotlin_file_scope::kotlin_file_scope;
use ::resolve_base::context::MemoryContext;

fn sorted(set: std::collections::HashSet<String>) -> Vec<String> {
    let mut all: Vec<String> = set.into_iter().collect();
    all.sort();
    all
}

#[test]
fn zut_kotlin_file_scope() {
    let mut ctx = MemoryContext::default();
    let rows: [(&str, &str, &str, &[&str], &[&str]); 8] = [
        ("Plain.kt", "package com.a\nimport com.r.asErr\n", "com.a", &["com.r.asErr"], &[]),
        ("Star.kt", "package com.a\nimport com.r.*\n", "com.a", &[], &["com.r"]),
        ("Alias.kt", "package com.a\n  import com.r.asErr as toErr; // the alias\n", "com.a", &["com.r.asErr"], &[]),
        ("Backtick.kt", "package com.a\nimport com.r.`asErr`\n", "com.a", &["com.r.asErr"], &[]),
        ("Commented.kt", "package com.a\n/* import com.r.asErr\n*/\n", "com.a", &[], &[]),
        ("Trailing.kt", "package com.a\nimport com.r.asErr.\n", "com.a", &["com.r.asErr."], &[]),
        ("Same.kt", "/*\npackage com.other\n*/\npackage com.r\n", "com.r", &[], &[]),
        ("Bad.kt", "packagecom.a\nimportcom.r.asErr\nimport com.r.asErr as\n", "", &[], &[]),
    ];
    for (file, text, _, _, _) in rows {
        ctx.add_file(file, text);
    }
    for (file, _, pkg, imports, stars) in rows.into_iter().chain([("Missing.kt", "", "", &[][..], &[][..])]) {
        let scope = kotlin_file_scope(file, &ctx, &ExactNameMemo::default());
        assert_eq!(scope.pkg, pkg, "{file} package");
        assert_eq!(sorted(scope.imports.clone()), imports, "{file} imports");
        assert_eq!(sorted(scope.stars.clone()), stars, "{file} stars");
    }
}
