//! The fork's extraction-level cases (`__tests__/cpp-macro-defined-methods.test.ts`), through `extract_file`.

use ::extract_base::kernel_parse::extract_file;
use ::shared_model::EdgeKind;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;
use ::shared_model::NodeKind;

fn lines(l: &[&str]) -> String {
    let mut text = l.join("\n");
    text.push('\n');
    text
}

fn extract(file: &str, text: &str) -> ExtractionResult {
    extract_file(file, text, Language::Cpp).unwrap_or_else(|e| panic!("{file}: {e:?}"))
}

/// The methods of a result, as `qualifiedName:line`, sorted.
fn methods(result: &ExtractionResult) -> Vec<String> {
    let mut out: Vec<String> =
        result.nodes.iter().filter(|n| n.kind == NodeKind::Method).map(|n| format!("{}:{}", n.qualified_name, n.start_line)).collect();
    out.sort();
    out
}

/// protobuf's descriptor.h, in small: accessors declared in the class, defined by macros below it.
const DESCRIPTOR_H: &[&str] = &[
    "namespace google {", "namespace protobuf {", "class FieldDescriptor;", "class Descriptor {", " public:",
    "  absl::string_view name() const;", "  absl::string_view full_name() const;", "  int field_count() const;",
    "  const FieldDescriptor* field(int index) const;", "  const Descriptor* containing_type() const;", " private:",
    "  int field_count_;", "  const FieldDescriptor* fields_;", "  const Descriptor* containing_type_;", "};",
    "class FieldDescriptor {", " public:", "  int number() const;", "  const Descriptor* containing_type() const;",
    " private:", "  int number_;", "  const Descriptor* containing_type_;", "};", "",
    "#define PROTOBUF_DEFINE_ACCESSOR(CLASS, FIELD, TYPE) \\",
    "  inline TYPE CLASS::FIELD() const { return FIELD##_; }", "",
    "// Name and full name are stored in a single array to save space.",
    "#define PROTOBUF_DEFINE_NAME_ACCESSOR(CLASS)                                 \\",
    "  inline absl::string_view CLASS::name() const { return all_names_.name(); } \\",
    "  inline absl::string_view CLASS::full_name() const {                        \\",
    "    return all_names_.full_name();                                           \\", "  }", "",
    "#define PROTOBUF_DEFINE_ARRAY_ACCESSOR(CLASS, FIELD, TYPE) \\",
    "  inline TYPE CLASS::FIELD(int index) const {              \\",
    "    return FIELD##s_ + index;                              \\", "  }", "",
    "PROTOBUF_DEFINE_NAME_ACCESSOR(Descriptor)", "PROTOBUF_DEFINE_ACCESSOR(Descriptor, field_count, int)",
    "PROTOBUF_DEFINE_ARRAY_ACCESSOR(Descriptor, field, const FieldDescriptor*)",
    "PROTOBUF_DEFINE_ACCESSOR(Descriptor, containing_type,", "                         const Descriptor*)",
    "PROTOBUF_DEFINE_ACCESSOR(FieldDescriptor, number, int)",
    "PROTOBUF_DEFINE_ACCESSOR(FieldDescriptor, containing_type, const Descriptor*)", "",
    "#undef PROTOBUF_DEFINE_ACCESSOR", "}  // namespace protobuf", "}  // namespace google",
];

#[test]
fn protobuf_descriptor_accessors_are_methods_where_invoked() {
    let result = extract("src/descriptor.h", &lines(DESCRIPTOR_H));
    assert_eq!(
        methods(&result),
        vec![
            "google::protobuf::Descriptor::containing_type:43",
            "google::protobuf::Descriptor::field:42",
            "google::protobuf::Descriptor::field_count:41",
            "google::protobuf::Descriptor::full_name:40",
            "google::protobuf::Descriptor::name:40",
            "google::protobuf::FieldDescriptor::containing_type:46",
            "google::protobuf::FieldDescriptor::number:45",
        ]
    );
    let by_name = |q: &str| result.nodes.iter().find(|n| n.qualified_name == q).unwrap_or_else(|| panic!("{q}"));
    let number = by_name("google::protobuf::FieldDescriptor::number");
    assert_eq!(number.signature.as_deref(), Some("inline int FieldDescriptor::number() const"));
    assert_eq!(number.return_type, None);
    assert_eq!((number.start_column, number.end_line, number.end_column), (0, 45, 54));
    assert_eq!(by_name("google::protobuf::FieldDescriptor::containing_type").return_type.as_deref(), Some("Descriptor"));
    let spanning = by_name("google::protobuf::Descriptor::containing_type");
    assert_eq!((spanning.start_line, spanning.end_line, spanning.end_column), (43, 44, 43));
    let mut holders: Vec<&str> = result
        .edges
        .iter()
        .filter(|e| e.kind == EdgeKind::Contains && e.target == number.id)
        .filter_map(|e| result.nodes.iter().find(|n| n.id == e.source).map(|n| n.qualified_name.as_str()))
        .collect();
    holders.sort();
    assert_eq!(holders, vec!["google::protobuf::FieldDescriptor", "src/descriptor.h"]);
}

// The fork's other cases defer in the kernel (their trees have errors) and are read by its wasm walker before the
// pass runs; they are in `extract-preparse-methods`, on the pass itself.

#[test]
fn only_cpp_files_get_them_after_the_extracted_nodes() {
    let text = "#define A(C) int C##_f(void) { return 0; } int C::f(void) { return 1; }\nint y = A(x);\n";
    let cpp = extract("a.cpp", text);
    assert_eq!(methods(&cpp), vec!["x::f:2"]);
    assert_eq!(cpp.nodes.last().map(|n| n.qualified_name.as_str()), Some("x::f"));
    let c = extract_file("a.c", text, Language::C).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(c.nodes.iter().all(|n| n.kind != NodeKind::Method));
    let plain = extract("b.cpp", "struct S { int f() const; };\nint S::f() const { return 0; }\n");
    assert_eq!(methods(&plain), vec!["S::f:2"]);
}
