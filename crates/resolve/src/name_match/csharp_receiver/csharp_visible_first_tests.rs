// codechi:test rit
//! The class candidates a C# call's namespaces can see, first. Expected values from fork name-matcher.ts:25115-25119.

use crate::name_match::ExactNameMemo;
use super::csharp_fixture::{cs, project};
use super::csharp_visible_first::csharp_visible_first;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

/// Each row: the candidates' qualified names in, and in the order kept.
#[test]
fn zut_csharp_visible_first() {
    let ctx = project(&[("App/Run.cs", "using Lib.Support;\nnamespace App\n{\n}\n")], vec![]);
    let r = uref("run", "Some.InformationEvent", EdgeKind::Calls.into(), "App/Run.cs", Language::Csharp, 3);
    let class = |qn: &str| cs(NodeKind::Class, qn, "Some.cs", 1, 2);
    let rows: [(&str, Vec<_>, Vec<&str>); 4] = [
        ("a used namespace's class moves first", vec![class("Perf::Some"), class("Lib.Support::Some")], vec!["Lib.Support::Some", "Perf::Some"]),
        ("the own namespace and the global one are seen", vec![class("Perf::Some"), class("App::Some"), class("Some")], vec!["App::Some", "Some", "Perf::Some"]),
        ("unseen ones keep their order", vec![class("Perf::Some"), class("Bench::Some")], vec!["Perf::Some", "Bench::Some"]),
        (
            "another language's class counts as seen",
            vec![class("Perf::Some"), node("Some.java", NodeKind::Class, "Some", "Perf::Some", "Some.java", Language::Java, 1)],
            vec!["Some.java", "Perf::Some"],
        ),
    ];
    for (label, classes, expected) in rows {
        let kept = csharp_visible_first(classes, "Some", &r, &ctx, &ExactNameMemo::default());
        assert_eq!(kept.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), expected, "{label}");
    }
}
