// codechi:test zut
use super::test_support::{decorators, refs, run};
use ::shared::EdgeKind;

const DECORATED: &str = "@Entry
@Component
struct Screen {
  @State count: number = 0
  @Prop @Watch('x') v: string = ''
  @Builder renderItem() {}
  plain() {}
}
@Component export struct Exported {}
@Builder function makeItem() {}
class C { @Deco m() {} }
";

fn owned(names: &[&str]) -> Option<Vec<String>> {
    Some(names.iter().map(|name| name.to_string()).collect())
}

// structs, fields, methods and functions carry their decorator names; an undecorated method carries none.
#[test]
fn zut_decorated_declarations_carry_their_decorator_names() {
    let result = run(DECORATED);
    for (name, expected) in [
        ("Screen", owned(&["Entry", "Component"])),
        ("count", owned(&["State"])),
        ("v", owned(&["Prop", "Watch"])),
        ("renderItem", owned(&["Builder"])),
        ("plain", None),
        ("Exported", owned(&["Component"])),
        ("makeItem", owned(&["Builder"])),
        ("m", owned(&["Deco"])),
    ] {
        assert_eq!(decorators(&result, name), expected, "{name}");
    }
}

// TypeScript's metadata hooks: signature, export, async, static and visibility.
#[test]
fn zut_typescripts_metadata_comes_through() {
    let source = "export async function load(x: number): Promise<void> {}\nclass Svc {\n  private n: number = 1\n  static make() {}\n}\n";
    let result = run(source);
    let node = |name: &str| result.nodes.iter().find(|n| n.name == name).unwrap();
    let load = node("load");
    assert_eq!(
        (load.signature.as_deref(), load.is_exported, load.is_async, load.is_static),
        (Some("(x: number): Promise<void>"), Some(true), Some(true), Some(false))
    );
    assert_eq!(node("make").is_static, Some(true));
    assert_eq!(node("n").visibility, Some(::shared::Visibility::Private));
}

// TypeScript's `decorates` references still come through, and a struct gets none.
#[test]
fn zut_typescripts_decorates_references_are_kept() {
    let decorates: Vec<_> = refs(&run(DECORATED), EdgeKind::Decorates)
        .into_iter()
        .map(|(name, line, column, from)| format!("{name}@{line}:{column}<{from}"))
        .collect();
    assert_eq!(
        decorates,
        ["State@4:2<count", "Prop@5:2<v", "Watch@5:8<v", "Builder@6:2<renderItem", "Builder@10:0<makeItem", "Deco@11:10<m"]
    );
}
