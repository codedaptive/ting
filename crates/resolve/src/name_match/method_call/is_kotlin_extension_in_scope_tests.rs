// codechi:test rit
//! Whether the calling file can see a Kotlin method found by name.

use crate::name_match::ExactNameMemo;
use super::is_kotlin_extension_in_scope::is_kotlin_extension_in_scope;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn add(ctx: &mut MemoryContext, id: &str, kind: NodeKind, qn: &str, file: &str, language: Language, lines: (u32, u32)) {
    let name = qn.rsplit("::").next().unwrap();
    let mut n = node(id, kind, name, qn, file, language, lines.0);
    n.end_line = lines.1;
    ctx.add_node(n);
}

/// `com.r`'s class `Result` with a member and, beside it, the top-level extension `fun Result.asErr()`; an extension
/// inside `object Ops`; one in a default-imported package; a Java method; and the calling files.
fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("lib/Result.kt", "package com.r\n\nclass Result {\n  fun member() {}\n}\nfun Result.asErr() = this\n");
    ctx.add_file("lib/Ops.kt", "package com.ops\nobject Ops {\n  fun Result.inside() = 1\n}\n");
    ctx.add_file("std/Ext.kt", "package kotlin.collections\nfun Result.dflt() = 1\n");
    ctx.add_file("lib/Plain.kt", "fun Result.bare() = 1\n");
    ctx.add_file("a/Imports.kt", "package com.a\nimport com.r.asErr\n");
    ctx.add_file("a/Star.kt", "package com.a\nimport com.r.*\n");
    ctx.add_file("a/Alias.kt", "package com.a\n  import com.r.asErr as toErr; // the alias\n");
    ctx.add_file("a/Backtick.kt", "package com.a\nimport com.r.`asErr`\n");
    ctx.add_file("a/None.kt", "package com.a\nimport com.r.Result\n");
    ctx.add_file("a/Commented.kt", "package com.a\n/* import com.r.asErr\n*/\n");
    ctx.add_file("a/Trailing.kt", "package com.a\nimport com.r.asErr.\n");
    ctx.add_file("a/Bare.kt", "package com.z\nimport bare\n");
    ctx.add_file("com/r/Same.kt", "/*\npackage com.other\n*/\npackage com.r\n");
    add(&mut ctx, "class", NodeKind::Class, "com.r::Result", "lib/Result.kt", Language::Kotlin, (3, 5));
    add(&mut ctx, "member", NodeKind::Method, "com.r::Result::member", "lib/Result.kt", Language::Kotlin, (4, 4));
    add(&mut ctx, "asErr", NodeKind::Method, "Result::asErr", "lib/Result.kt", Language::Kotlin, (6, 6));
    add(&mut ctx, "ops", NodeKind::Class, "com.ops::Ops", "lib/Ops.kt", Language::Kotlin, (2, 4));
    add(&mut ctx, "inside", NodeKind::Method, "Result::inside", "lib/Ops.kt", Language::Kotlin, (3, 3));
    add(&mut ctx, "dflt", NodeKind::Method, "Result::dflt", "std/Ext.kt", Language::Kotlin, (2, 2));
    add(&mut ctx, "bare", NodeKind::Method, "Result::bare", "lib/Plain.kt", Language::Kotlin, (1, 1));
    add(&mut ctx, "java", NodeKind::Method, "Result::asErr", "lib/Result.java", Language::Java, (1, 1));
    add(&mut ctx, "fn", NodeKind::Function, "Result::asErr", "lib/Fn.kt", Language::Kotlin, (1, 1));
    ctx
}

#[test]
fn zut_is_kotlin_extension_in_scope() {
    // name-matcher.ts:9120-9172: a member of a class in its file's package, an extension inside an enclosing
    // declaration, a node of another kind or language, or one in the calling file is always seen; a top-level
    // extension only from its package, a star import of it, an import of `<package>.<name>` (alias and trailing
    // comment allowed, backticks dropped, block comments not read) or a default-imported package.
    let ctx = project();
    for (id, from, seen) in [
        ("asErr", "a/Imports.kt", true),
        ("asErr", "a/Star.kt", true),
        ("asErr", "a/Alias.kt", true),
        ("asErr", "a/Backtick.kt", true),
        ("asErr", "a/None.kt", false),
        ("asErr", "a/Commented.kt", false),
        ("asErr", "a/Trailing.kt", false),
        ("asErr", "com/r/Same.kt", true),
        ("asErr", "lib/Result.kt", true),
        ("member", "a/None.kt", true),
        ("inside", "a/None.kt", true),
        ("dflt", "a/None.kt", true),
        ("bare", "a/None.kt", false),
        ("bare", "a/Bare.kt", true),
        ("java", "a/None.kt", true),
        ("fn", "a/None.kt", true),
    ] {
        let n = ctx.get_node_by_id(id).unwrap();
        let r = uref("c", "x.m", EdgeKind::Calls.into(), from, Language::Kotlin, 1);
        assert_eq!(is_kotlin_extension_in_scope(&n, &r, &ctx, &ExactNameMemo::default()), seen, "{id} from {from}");
    }
}
