// codechi:test zit
use super::pascal_probe_tests_support::with_pascal;
use super::PascalTextRoutine;
use std::collections::HashMap;

fn routine(line: u32, class_qn: Option<&str>, routine: Option<&str>, locals: &[(&str, Option<&str>)]) -> PascalTextRoutine {
    PascalTextRoutine {
        line,
        class_qn: class_qn.map(str::to_string),
        routine: routine.map(str::to_string),
        locals: locals.iter().map(|(name, ty)| (name.to_string(), ty.map(str::to_string))).collect::<HashMap<_, _>>(),
    }
}

// The fork's readPascalTextRoutines (tree-sitter.ts:9977-10028) called by node on this unit: the header's class and
// name, a nested routine under the outer's name seeing its names, the outer's `var` section back after it, the
// unit's code resuming after `end;` and at `initialization`.
#[test]
fn reads_routines_as_the_fork_does() {
    let source = "unit U;\nimplementation\nprocedure TFoo.Bar(A: TList);\nvar B: TPanel;\n  procedure Inner(C: TC);\n  \
                  var D: TD;\n  begin\n  end;\nvar E: TE;\nbegin\nend;\nfunction Free: Sys.TResult;\nbegin\nend;\n\
                  initialization\n  Run;\nend.";
    let found = with_pascal(source, |ctx, _| ctx.read_pascal_text_routines());
    let outer = [("a", Some("TList")), ("b", Some("TPanel")), ("result", None)];
    let inner = [("a", Some("TList")), ("b", Some("TPanel")), ("c", Some("TC")), ("d", Some("TD")), ("result", None)];
    let resumed = [("a", Some("TList")), ("b", Some("TPanel")), ("e", Some("TE")), ("result", None)];
    let expected = [
        routine(3, Some("TFoo"), Some("bar"), &outer),
        routine(5, Some("TFoo"), Some("bar"), &inner),
        routine(9, Some("TFoo"), Some("bar"), &resumed),
        routine(11, None, None, &[]),
        routine(12, None, Some("free"), &[("result", Some("TResult"))]),
        routine(14, None, None, &[]),
        routine(15, None, None, &[]),
    ];
    assert_eq!(found, expected);
}

// The same on CRLF lines: generic groups leave the class's name; a body indented less than a nested header resumes
// the routine it is nested in.
#[test]
fn generic_names_and_resumed_bodies() {
    let source = "unit U;\nimplementation\nprocedure TList<T>.Add<U>(X: T);\r\n  procedure A;\r\n    procedure B;\r\n    \
                  begin end;\r\n  begin end;\r\n  procedure C;\r\n  begin end;\r\nbegin\r\nend;\nend.";
    let found = with_pascal(source, |ctx, _| ctx.read_pascal_text_routines());
    let locals = [("result", None), ("x", Some("T"))];
    let expected = [
        routine(3, Some("TList"), Some("add"), &locals),
        routine(4, Some("TList"), Some("add"), &locals),
        routine(5, Some("TList"), Some("add"), &locals),
        routine(7, Some("TList"), Some("add"), &locals),
        routine(8, Some("TList"), Some("add"), &locals),
        routine(10, Some("TList"), Some("add"), &locals),
        routine(11, None, None, &[]),
    ];
    assert_eq!(found, expected);
}
