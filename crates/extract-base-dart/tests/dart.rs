use ::shared::{ExtractionResult, Node};
use extract_base_dart::dart::DartExtractor;
use extract_base_walker::extract_tree_sitter;

fn node<'a>(result: &'a ExtractionResult, name: &str) -> &'a Node {
    result
        .nodes
        .iter()
        .find(|n| n.qualified_name == name)
        .unwrap_or_else(|| panic!("missing {name}: {:?}", result.nodes))
}

#[test]
fn dart_class_members_keep_owners_modifiers_docs_and_constructor_signatures() {
    let result = extract_tree_sitter(
        "service.dart",
        "class UserService {\n  void _privateMethod() {}\n}\n",
        &DartExtractor,
    );
    assert_eq!(node(&result, "UserService").kind.as_str(), "class");
    assert_eq!(node(&result, "UserService").visibility, Some("public".parse().unwrap()));
    assert_eq!(
        node(&result, "UserService::_privateMethod").visibility,
        Some("private".parse().unwrap())
    );

    let result = extract_tree_sitter("lib/user.dart", "abstract class Repository {\n  /// Loads the user with [id].\n  Future<User> load(String id);\n}\nclass User {\n  /// Creates a user from its parts.\n  User.parts(this.name) : id = 0;\n}\n", &DartExtractor);
    assert_eq!(
        node(&result, "Repository::load").docstring.as_deref(),
        Some("Loads the user with [id].")
    );
    assert_eq!(
        node(&result, "User::parts").docstring.as_deref(),
        Some("Creates a user from its parts.")
    );

    let result = extract_tree_sitter(
        "lib/counter.dart",
        "class Counter {\n  @protected\n  @mustCallSuper\n  void dispose() {}\n}\n",
        &DartExtractor,
    );
    let id = &node(&result, "Counter::dispose").id;
    let mut names: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| &r.from_node_id == id && r.reference_kind.as_str() == "decorates")
        .map(|r| r.reference_name.as_str())
        .collect();
    names.sort();
    assert_eq!(names, ["mustCallSuper", "protected"]);

    let result = extract_tree_sitter(
        "counter.dart",
        "class Todos {\n  static const marker = Riverpod();\n}\n",
        &DartExtractor,
    );
    assert_eq!(node(&result, "Todos::marker").kind.as_str(), "constant");

    let result = extract_tree_sitter("lib/bloc_provider.dart", "class BlocProvider<T> {\n  const BlocProvider.value({required T value}) : this._(value: value);\n  const BlocProvider._({T? value});\n}\n", &DartExtractor);
    let value = node(&result, "BlocProvider::value");
    assert_eq!(value.kind.as_str(), "method");
    assert_eq!(value.return_type.as_deref(), Some("BlocProvider"));
    assert_eq!(value.signature.as_deref(), Some("({required T value})"));
    assert_eq!(node(&result, "BlocProvider::_").kind.as_str(), "method");

    let result = extract_tree_sitter("lib/new_car_state.dart", "class NewCarState {\n  const factory NewCarState.loading() = _Loading;\n  const factory NewCarState() = _Loading.named;\n}\n", &DartExtractor);
    assert_eq!(node(&result, "NewCarState::loading").signature.as_deref(), Some("()"));
    assert!(!result.nodes.iter().any(|n| n.qualified_name == "NewCarState::NewCarState"));
    assert!(!result.nodes.iter().any(|n| n.qualified_name == "NewCarState::named"));
}

#[path = "dart/imports.rs"]
mod imports;

#[test]
fn zit_typedef_references_aliased_types_not_type_parameters() {
    let result = extract_tree_sitter(
        "lib/typedefs.dart",
        "typedef Mapper<T> = T Function(Report r);\ntypedef Reports = List<Report>;\n",
        &DartExtractor,
    );
    let mapper = &node(&result, "Mapper").id;
    let reports = &node(&result, "Reports").id;
    let mut refs: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind.as_str() == "references" && (&r.from_node_id == mapper || &r.from_node_id == reports))
        .map(|r| {
            (
                if &r.from_node_id == mapper { "Mapper" } else { "Reports" },
                r.reference_name.as_str(),
            )
        })
        .collect();
    refs.sort();
    assert_eq!(refs, [("Mapper", "Report"), ("Reports", "List"), ("Reports", "Report")]);
}

#[test]
fn zit_generic_calls_and_comparisons_have_fork_reference_positions() {
    let source = "int g(Ref ref) => ref.read<int>(1);\n\nvoid f(Ref ref) {\n  final a = ref.watch<int>(p);\n  ref.read<Repo>(repoProvider);\n  print(ref.watch<int>(p) + 1);\n  final b = a < B > (c);\n  final d = a<b>(c);\n}\n";
    let result = extract_tree_sitter("lib/providers.dart", source, &DartExtractor);
    let mut refs: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| matches!(r.reference_kind.as_str(), "calls" | "references"))
        .map(|r| {
            let owner = result.nodes.iter().find(|n| n.id == r.from_node_id).unwrap();
            format!(
                "{} {} {} {}:{}",
                owner.name,
                r.reference_kind.as_str(),
                r.reference_name,
                r.line,
                r.column
            )
        })
        .collect();
    refs.sort();
    assert_eq!(
        refs,
        [
            "f calls print 6:7",
            "f calls ref.read 5:10",
            "f calls ref.watch 4:21",
            "f calls ref.watch 6:17",
            "f references Ref 3:7",
            "f references Repo 5:11",
            "g calls ref.read 1:26",
            "g references Ref 1:6"
        ]
    );
}

#[path = "dart/declarations.rs"]
mod declarations;

#[path = "dart/member_reads.rs"]
mod member_reads;
