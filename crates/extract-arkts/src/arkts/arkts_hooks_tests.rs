// codechi:test zut
use super::test_support::{refs, run};
use ::shared::{EdgeKind, NodeKind};

const TS: &str = "import { A, B as C } from './a'
export async function load(x: number): Promise<void> {}
export class Svc {
  private n: number = 1
  static make() {}
  handler = () => {}
}
";

// TypeScript's import hook: the module, then each binding under its local name.
#[test]
fn zut_typescripts_import_hook_comes_through() {
    let imports = refs(&run(TS), EdgeKind::Imports);
    let expected = [("./a", 1, 0), ("A", 1, 9), ("C", 1, 17)].map(|(n, l, c)| (n.to_string(), l, c, "Index.ets".to_string()));
    assert_eq!(imports, expected);
}

// TypeScript's class-member classification: a value field is a property, an arrow-function field a method.
#[test]
fn zut_typescripts_member_classification_comes_through() {
    let result = run(TS);
    let kinds: Vec<_> = result.nodes.iter().filter(|n| n.qualified_name.starts_with("Svc::")).map(|n| (n.name.as_str(), n.kind)).collect();
    assert_eq!(kinds, [("n", NodeKind::Property), ("make", NodeKind::Method), ("handler", NodeKind::Method)]);
}
