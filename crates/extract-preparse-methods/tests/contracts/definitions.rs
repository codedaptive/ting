use extract_preparse_methods::append_cpp_macro_methods;
use extract_preparse_text::pre_parse;
use ::kernel::ids::node_id;
use ::shared::Edge;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn node(id: &str, kind: NodeKind, name: &str, file_path: &str) -> Node {
    Node {
        id: id.into(),
        kind,
        name: name.into(),
        qualified_name: name.into(),
        file_path: file_path.into(),
        language: Language::Cpp,
        start_line: 1,
        end_line: 1,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

/// The pass on `text` as `m.h`, its braces read from the preParsed text, as `extract_file` runs it.
fn run(text: &str, nodes: &[Node]) -> (Vec<Node>, Vec<Edge>) {
    let parsed = pre_parse("m.h", text, Language::Cpp);
    let mut result = shared::ExtractionResult { nodes: nodes.to_vec(), ..Default::default() };
    append_cpp_macro_methods(&mut result, "m.h", text, &parsed);
    (result.nodes.split_off(nodes.len()), result.edges)
}

/// The minted methods as `qualifiedName:line`, sorted.
fn minted(text: &str) -> Vec<String> {
    let mut out: Vec<String> = run(text, &[]).0.iter().map(|n| format!("{}:{}", n.qualified_name, n.start_line)).collect();
    out.sort();
    out
}

fn lines(l: &[&str]) -> String {
    l.join("\n") + "\n"
}

const TEXT: &str = "#define GET(C) int C::get() const { return 0; }\nnamespace n {\n  GET(Box) GET(Box)\n}\n";

#[test]
fn mints_each_definition_with_a_free_id_and_its_holders() {
    let base = node_id("m.h", "method", "get", 3);
    let nodes = [node(&base, NodeKind::Function, "x", "m.h"), node("class:box", NodeKind::Class, "Box", "m.h"), node("class:o", NodeKind::Class, "Box", "o.h")];
    let (minted, edges) = run(TEXT, &nodes);
    let ids: Vec<&str> = minted.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, vec![format!("{base}:2"), format!("{base}:11")]);
    assert!(minted.iter().all(|n| n.qualified_name == "n::Box::get" && n.signature.as_deref() == Some("int Box::get() const")));
    assert_eq!((minted[1].start_column, minted[1].end_column), (11, 19));
    let pairs: Vec<(&str, &str)> = edges.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect();
    assert_eq!(pairs, vec![("file:m.h", ids[0]), ("class:box", ids[0]), ("file:m.h", ids[1]), ("class:box", ids[1])]);
}

#[test]
fn mints_nothing_without_balanced_braces_or_a_defining_macro() {
    assert!(minted("#define GET(C) int C::get() const { return 0; }\nnamespace n {\nGET(Box)\n").is_empty());
    assert!(minted("#define GET(C) int C::get() const;\nGET(Box)\n").is_empty());
    assert!(minted("#define GET(C) int C::get() const { return 0; }\nint f() { GET(Box) }\n").is_empty());
}

#[test]
fn a_pasted_method_name_and_an_anonymous_namespace() {
    let text = lines(&[
        "#include \"src/reflection.h\"", "#define DEFINE_PRIMITIVE_ACCESSORS(TYPENAME, TYPE)          \\",
        "  TYPE Reflection::Get##TYPENAME(int index) const {         \\",
        "    return TYPE();                                          \\",
        "  }                                                         \\",
        "  void Reflection::Set##TYPENAME(int index, TYPE value) const {}", "",
        "DEFINE_PRIMITIVE_ACCESSORS(Int32, int)", "DEFINE_PRIMITIVE_ACCESSORS(Bool, bool)",
        "#undef DEFINE_PRIMITIVE_ACCESSORS", "namespace {", "class Local {", " public:", "  int Get() const;", "};",
        "#define DEFINE_LOCAL_GET(C) inline int C::Get() const { return 1; }", "DEFINE_LOCAL_GET(Local)",
        "}  // namespace",
    ]);
    // An anonymous namespace qualifies nothing, as for a definition written out.
    assert_eq!(
        minted(&text),
        vec!["Local::Get:17", "Reflection::GetBool:9", "Reflection::GetInt32:8", "Reflection::SetBool:9", "Reflection::SetInt32:8"]
    );
}

#[test]
fn each_overload_carries_the_parameters_its_expansion_writes() {
    let text = lines(&[
        "class Getter {", " public:", "  int Get(int index) const;", "  int Get(const char* key) const;", "};",
        "#define DEFINE_GET(PARAM) \\", "  inline int Getter::Get(PARAM) const { return 0; }", "DEFINE_GET(int index)",
        "class Blocked {", " public:", "  int Get(double value) = delete;", "};", "DEFINE_GET(const char* key)",
    ]);
    let signatures: Vec<(u32, Option<String>)> = run(&text, &[]).0.into_iter().map(|n| (n.start_line, n.signature)).collect();
    assert_eq!(
        signatures,
        vec![
            (8, Some("inline int Getter::Get(int index) const".into())),
            (13, Some("inline int Getter::Get(const char* key) const".into())),
        ]
    );
}

#[test]
fn an_explicit_specialization_is_named_without_its_arguments() {
    let text = lines(&[
        "class Wire {", " public:", "  template <typename T, int Kind> static bool Read(T* value);", "};",
        "#define READ_PRIMITIVE(CPPTYPE, KIND) \\",
        "  template <> inline bool Wire::Read<CPPTYPE, KIND>(CPPTYPE* value) { return true; }",
        "READ_PRIMITIVE(int, 1)", "READ_PRIMITIVE(double, 2)",
    ]);
    assert_eq!(minted(&text), vec!["Wire::Read:7", "Wire::Read:8"]);
}

#[test]
fn what_is_not_a_method_a_macro_defines() {
    let text = lines(&[
        "class Widget {", " public:", "  Widget();", "  void Draw() const;", "  void Paint() const;", "  int Size() const;",
        "  static void Log(int x);", "};", "/*", "#define COMMENTED(C) inline void C::Draw() const {}", "*/",
        "#define DEFINE_DRAW(C) inline void C::Draw() const {}", "#define DEFINE_CTOR(C) inline C::C() {}",
        "#define DEFINE_FREE(NAME) inline void NAME##_fn() {}", "#define CALL_LOG(x) Widget::Log(x);",
        "#define DECLARE_SIZE(C) int C::Size() const;", "COMMENTED(Widget)", "DEFINE_CTOR(Widget)", "DEFINE_FREE(widget)",
        "DECLARE_SIZE(Widget)", "inline void Use() {", "  DEFINE_DRAW(Widget)", "  CALL_LOG(1)", "}", "struct Holder {",
        "  DEFINE_DRAW(Widget)", "};", "#undef DEFINE_DRAW", "DEFINE_DRAW(Widget)",
        "#define DEFINE_DRAW(C) inline void C::Paint() const {}", "DEFINE_DRAW(Widget)",
    ]);
    // Only the invocation of the redefined macro, at namespace scope, defines one (the fork's `Widget::Widget:3`
    // is the constructor its walker reads from the class, no node of this pass).
    assert_eq!(minted(&text), vec!["Widget::Paint:31"]);
}
