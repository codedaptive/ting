// codechi:test zit
use super::pascal_probe_tests_support::with_pascal;
use super::PascalRead;
use crate::markup::bare_ref;
use ::shared::EdgeKind;
use std::collections::HashSet;

fn read(name: &str, scope: &str) -> PascalRead {
    let reference = bare_ref("file:Test.pas", format!("{{read}}.{name}"), EdgeKind::References, 2, 0);
    PascalRead { reference, scope: scope.into(), name: name.to_lowercase() }
}

// tree-sitter.ts:9904-9909: a read passes on unless its class's code assigns to the name; the reads are emptied.
#[test]
fn reads_pass_on_unless_their_class_assigns_the_name() {
    let (names, left) = with_pascal("program P;\nbegin\nend.", |ctx, _| {
        ctx.pascal.assigned.insert("TFoo".into(), HashSet::from(["ready".to_string()]));
        ctx.pascal.reads = vec![read("Ready", "TFoo"), read("Ready", ""), read("Other", "TFoo")];
        ctx.flush_pascal_reads();
        let names: Vec<String> = ctx.result.unresolved_references.iter().map(|r| r.reference_name.clone()).collect();
        (names, ctx.pascal.reads.len())
    });
    assert_eq!(names, ["{read}.Ready", "{read}.Other"]);
    assert_eq!(left, 0);
}
