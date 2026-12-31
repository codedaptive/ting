// codechi:test rit
//! Fork `csharpNamespaceScope` (`name-matcher.ts:8052-8072`), outside any project (no project root).

use std::collections::{HashMap, HashSet};

use super::csharp_namespace_scope::CsharpNamespaceScope;
use super::csharp_namespace_scope_of::csharp_namespace_scope_of;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

#[test]
fn csharp_namespace_scope_reads_namespaces_usings_and_aliases() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "src/Main.cs",
        "using System.Text;\nglobal using Shared;\nusing static A.Tools;\n\
         using License = AutoMapper.Licensing.License;\n// using Commented.Out;\n/* namespace Hidden; */\nnamespace App.Web\n{\n  namespace Inner { }\n}\n",
    );
    ctx.add_file("lib/Usings.cs", "global using Lib.Support;\nglobal using static Lib.Assert;\n");
    let scope = csharp_namespace_scope_of("src/Main.cs", &ctx, &ExactNameMemo::default());
    let expected = CsharpNamespaceScope {
        namespaces: vec!["App.Web".into(), "Inner".into()],
        usings: HashSet::from(["System.Text".into(), "Shared".into(), "Lib.Support".into()]),
        aliases: HashMap::from([("License".into(), "AutoMapper.Licensing.License".into())]),
    };
    assert_eq!(*scope, expected);
}

#[test]
fn csharp_namespace_scope_of_an_unreadable_file_still_has_the_global_usings() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Usings.cs", "global using Lib.Support;\n");
    let scope = csharp_namespace_scope_of("Missing.cs", &ctx, &ExactNameMemo::default());
    assert!(scope.namespaces.is_empty() && scope.aliases.is_empty());
    assert_eq!(scope.usings, HashSet::from(["Lib.Support".into()]));
}
