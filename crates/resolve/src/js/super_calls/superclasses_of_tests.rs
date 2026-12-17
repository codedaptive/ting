// codechi:test rit
use super::superclasses_of::superclasses_of;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::{context::MemoryContext, test_support::node};
use ::shared::{Language, Node, NodeKind};

const TYPED: &str = "class Base {}\nclass Peer {}\ninterface Shape {}\nclass Child extends Base implements Peer, Shape {\n}\n";

fn class(ctx: &mut MemoryContext, name: &str, kind: NodeKind, file: &str, language: Language, line: u32) -> Node {
    let mut n = node(name, kind, name, name, file, language, line);
    n.end_line = line + 1;
    ctx.add_node(n.clone());
    n
}

fn names(nodes: Vec<Node>) -> Vec<String> {
    nodes.into_iter().map(|n| n.id).collect()
}

fn one_line_class(ctx: &mut MemoryContext, name: &str, column: u32) -> Node {
    let mut n = node(name, NodeKind::Class, name, name, "t.js", Language::Javascript, 1);
    n.start_column = column;
    n.end_line = 1;
    ctx.add_node(n.clone());
    n
}

#[test]
fn zut_same_line_classes_read_their_own_extends_clause() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("t.js", "class A extends X{}class B extends Y{}\n");
    one_line_class(&mut ctx, "X", 0);
    one_line_class(&mut ctx, "Y", 0);
    let a = one_line_class(&mut ctx, "A", 0);
    let b = one_line_class(&mut ctx, "B", 19);
    for child in ["A", "B"] {
        ctx.record_supertype(child, "X");
        ctx.record_supertype(child, "Y");
    }
    let imports = JsImportResolver::new();
    assert_eq!(names(superclasses_of(&a, &ctx, &imports)), vec!["X".to_string()]);
    assert_eq!(names(superclasses_of(&b, &ctx, &imports)), vec!["Y".to_string()]);
}

#[test]
fn zut_same_line_classes_use_utf16_columns() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("t.js", "const s=\"😀😀😀😀😀😀😀😀😀😀\";class A extends X{}class B extends Y{}\n");
    one_line_class(&mut ctx, "X", 0);
    one_line_class(&mut ctx, "Y", 0);
    one_line_class(&mut ctx, "A", 31);
    let b = one_line_class(&mut ctx, "B", 50);
    ctx.record_supertype("B", "X");
    ctx.record_supertype("B", "Y");
    // B starts at UTF-16 column 50, but byte 50 is before A, whose header is the decoy.
    assert_eq!(names(superclasses_of(&b, &ctx, &JsImportResolver::new())), vec!["Y".to_string()]);
}

#[test]
fn zut_implemented_class_is_not_a_superclass() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("t.ts", TYPED);
    class(&mut ctx, "Base", NodeKind::Class, "t.ts", Language::Typescript, 1);
    class(&mut ctx, "Peer", NodeKind::Class, "t.ts", Language::Typescript, 2);
    let child = class(&mut ctx, "Child", NodeKind::Class, "t.ts", Language::Typescript, 4);
    ctx.record_supertype("Child", "Peer");
    ctx.record_supertype("Child", "Base");
    assert_eq!(names(superclasses_of(&child, &ctx, &JsImportResolver::new())), vec!["Base".to_string()]);
}

#[test]
fn zut_unreadable_header_keeps_every_class() {
    let mut ctx = MemoryContext::default();
    class(&mut ctx, "Base", NodeKind::Class, "gone.ts", Language::Typescript, 1);
    class(&mut ctx, "Peer", NodeKind::Class, "gone.ts", Language::Typescript, 2);
    class(&mut ctx, "Shape", NodeKind::Interface, "gone.ts", Language::Typescript, 3);
    let child = class(&mut ctx, "Child", NodeKind::Class, "gone.ts", Language::Typescript, 4);
    for parent in ["Base", "Shape", "Peer"] {
        ctx.record_supertype("Child", parent);
    }
    assert_eq!(names(superclasses_of(&child, &ctx, &JsImportResolver::new())), vec!["Base".to_string(), "Peer".to_string()]);
}

#[test]
fn zut_class_of_another_language_is_not_a_superclass() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.js", "class Child extends Base {\n}\n");
    class(&mut ctx, "Base", NodeKind::Class, "base.py", Language::Python, 1);
    let child = class(&mut ctx, "Child", NodeKind::Class, "a.js", Language::Javascript, 1);
    ctx.record_supertype("Child", "Base");
    assert!(superclasses_of(&child, &ctx, &JsImportResolver::new()).is_empty());
}

const REPO: &str = "class Repo {}\nexport default Repo;\n";
const OTHER: &str = "export default class Other {}\n";
const KID: &str = "import Data from './repo';\nimport Other from './other';\nclass Kid extends Data implements Other {\n}\n";

/// `Kid` of `KID`, with `Repo` (exported by `export default Repo;`) and `Other` (`export default class`) recorded as
/// its supertypes, as the index resolves `extends Data` and `implements Other`.
fn default_imports(ctx: &mut MemoryContext) -> Node {
    ctx.add_file("repo.ts", REPO);
    ctx.add_file("other.ts", OTHER);
    ctx.add_file("kid.ts", KID);
    class(ctx, "Repo", NodeKind::Class, "repo.ts", Language::Typescript, 1);
    class(ctx, "Other", NodeKind::Class, "other.ts", Language::Typescript, 1);
    let kid = class(ctx, "Kid", NodeKind::Class, "kid.ts", Language::Typescript, 3);
    ctx.record_supertype("Kid", "Repo");
    ctx.record_supertype("Kid", "Other");
    kid
}

// A default import names its module's default export, here one an `export default Repo;` statement names.
#[test]
fn zut_default_import_names_a_default_export_statement() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("repo.ts", REPO);
    ctx.add_file("users.ts", "import Data from './repo';\nclass Users extends Data {\n}\n");
    class(&mut ctx, "Repo", NodeKind::Class, "repo.ts", Language::Typescript, 1);
    let users = class(&mut ctx, "Users", NodeKind::Class, "users.ts", Language::Typescript, 2);
    ctx.record_supertype("Users", "Repo");
    assert_eq!(names(superclasses_of(&users, &ctx, &JsImportResolver::new())), vec!["Repo".to_string()]);
}

// Fork resolution/index.ts:1160-1170 reads only the resolved extends edge: the default import `Data` names `./repo`'s
// default export, Repo; Other, another module's default export that the class `implements`, is no parent.
#[test]
fn zut_default_import_beside_an_implemented_default_export() {
    let mut ctx = MemoryContext::default();
    let kid = default_imports(&mut ctx);
    assert_eq!(names(superclasses_of(&kid, &ctx, &JsImportResolver::new())), vec!["Repo".to_string()]);
}

/// A class named `name` with id `id`, declared at line `line` of the TypeScript file `file`, flagged exported as the
/// extractor flags an `export class`.
fn class_with_id(ctx: &mut MemoryContext, id: &str, name: &str, file: &str, line: u32, exported: bool) -> Node {
    let mut n = node(id, NodeKind::Class, name, name, file, Language::Typescript, line);
    n.end_line = line + 1;
    n.is_exported = Some(exported);
    ctx.add_node(n.clone());
    n
}

// A named import is the node its module exports under that name, matched by id: `S` names `./store`'s Store, not
// the class of the same name `./legacy` exports, which `Cache` only `implements` through `T`.
#[test]
fn zut_aliased_named_import_is_its_module_export_not_a_namesake() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("store.ts", "export class Store {}\n");
    ctx.add_file("legacy.ts", "export class Store {}\n");
    ctx.add_file(
        "cache.ts",
        "import { Store as S } from './store';\nimport { Store as T } from './legacy';\nclass Cache extends S implements T {\n}\n",
    );
    class_with_id(&mut ctx, "store.ts::Store", "Store", "store.ts", 1, true);
    class_with_id(&mut ctx, "legacy.ts::Store", "Store", "legacy.ts", 1, true);
    let cache = class_with_id(&mut ctx, "Cache", "Cache", "cache.ts", 3, false);
    ctx.record_supertype("Cache", "legacy.ts::Store");
    ctx.record_supertype("Cache", "store.ts::Store");
    assert_eq!(names(superclasses_of(&cache, &ctx, &JsImportResolver::new())), vec!["store.ts::Store".to_string()]);
}

// An import of a package outside the project resolves to no file: a named import matches the name it is exported
// under (`Model`, not the local `M`), and the class it `implements` is still no parent.
#[test]
fn zut_unresolved_named_import_matches_its_exported_name() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("user.ts", "import { Model as M } from 'orm';\nclass Peer {}\nclass User extends M implements Peer {\n}\n");
    class(&mut ctx, "Model", NodeKind::Class, "vendor.ts", Language::Typescript, 1);
    class(&mut ctx, "Peer", NodeKind::Class, "user.ts", Language::Typescript, 2);
    let user = class(&mut ctx, "User", NodeKind::Class, "user.ts", Language::Typescript, 3);
    ctx.record_supertype("User", "Peer");
    ctx.record_supertype("User", "Model");
    assert_eq!(names(superclasses_of(&user, &ctx, &JsImportResolver::new())), vec!["Model".to_string()]);
}

// An unresolved default import names no export: it matches its local word, and a default export elsewhere that the
// class `implements` is no parent.
#[test]
fn zut_unresolved_default_import_matches_its_local_word() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("other.ts", OTHER);
    ctx.add_file("w.ts", "import Base from 'kit';\nimport Other from './other';\nclass W extends Base implements Other {\n}\n");
    class(&mut ctx, "Base", NodeKind::Class, "vendor.ts", Language::Typescript, 1);
    class(&mut ctx, "Other", NodeKind::Class, "other.ts", Language::Typescript, 1);
    let w = class(&mut ctx, "W", NodeKind::Class, "w.ts", Language::Typescript, 3);
    ctx.record_supertype("W", "Other");
    ctx.record_supertype("W", "Base");
    assert_eq!(names(superclasses_of(&w, &ctx, &JsImportResolver::new())), vec!["Base".to_string()]);
}
