//! `append_cpp_macro_methods`: the fork's `appendCppMacroMethods` (`languages/cpp-macro-methods.ts`).

use super::cpp_macro_methods;
use super::macros::may_define_cpp_macro_methods;
use ::source_model::js::js_view;
use ::shared_model::ExtractionResult;

/// Add to `result` (a C++ file's extraction) the methods the file's own function-like macros define where the file
/// invokes them: protobuf's `PROTOBUF_DEFINE_ACCESSOR(FieldDescriptor, number, int)`, the macro being `inline TYPE
/// CLASS::FIELD() const { return FIELD##_; }`, mints `FieldDescriptor::number`, which the parser never sees. Each
/// is a method node spanning the invocation, named and qualified as an out-of-line definition (the enclosing
/// namespaces composed with the receiver), its signature the expanded head and its return type read from it, held
/// by the file and by the same-file class its receiver names. `source` is the file as written; `parsed` the text
/// the kernel parsed (after preParse), whose braces place each invocation. Nodes and edges go after the extracted
/// ones. A file whose text can't define such a method is left as it is.
pub fn append_cpp_macro_methods(result: &mut ExtractionResult, file_path: &str, source: &str, parsed: &str) {
    let units: Vec<u16> = source.encode_utf16().collect();
    let view = js_view(&units);
    if !may_define_cpp_macro_methods(&view) {
        return;
    }
    let parsed: Vec<u16> = parsed.encode_utf16().collect();
    let (nodes, edges) = cpp_macro_methods(file_path, &units, &view, &parsed, &result.nodes);
    result.nodes.extend(nodes);
    result.edges.extend(edges);
}
