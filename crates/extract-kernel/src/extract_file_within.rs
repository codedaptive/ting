//! `extract_file_within`: one source file through the parsing kernel under a parse budget, decoded into the shared
//! data model.

use std::time::Instant;

use extract_kernel_errors::kernel_message_error;
use ::extract_base::commonjs::commonjs_require_refs;
use ::extract_base::decode::decode_tables;
use ::extract_base::KernelError;
use ::extract_base::KERNEL_LANGUAGES;
use extract_base::cpp_methods::append_cpp_macro_methods;
use extract_preparse_text::pre_parse;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;
use ::source_model::parse_timeout_result;
use ::source_model::resolve_parse_budget_ms;

/// Extract `content` (the text of `file_path`) as `language` with the kernel's walker for that language, then
/// decode its tables, with some of the fork's TypeScript-side steps around the kernel call: the offset-preserving
/// `preParse` first (`pre_parse`: C, C++ and C# blanking, Kotlin's rewrites), so for those languages the kernel
/// parses the bytes it parses in the fork, and after the decode what is read from the source as written: a CommonJS
/// `require` reference, and for C++ the methods the file's own macros define (`append_cpp_macro_methods`, which the
/// fork runs after `tryKernelExtract` returns). Not applied: the fork's `preParse` hooks for TypeScript/TSX and Swift,
/// and its restore of TypeScript re-export signatures from the source as written. The walk runs under the kernel's
/// stack guard and dispatches as upstream's `extract_file` (`kernel/src/lib.rs`) does, and every parse runs under
/// upstream's deadline (`parse_budget::with_budget`). The budget is the fork's `indexParseBudgetMs`:
/// `resolve_parse_budget_ms` of `parse_timeout_ms` and the pre-parsed text's UTF-16 length. A parse past it gives the
/// fork's `parseTimeoutResult` (`Ok`: no symbols, one `parse_error`), not an error and not a defer, so no walker runs
/// after it (in the fork, the wasm path would spend the budget again). The decode is the fork's
/// `decodeExtractBuffers`. `duration_ms` is the wall time up to the CommonJS references, as the fork's
/// `tryKernelExtract` measures it (the macro methods come after).
///
/// Errors: a language not in `KERNEL_LANGUAGES` is `Unsupported`; a kernel message starting `cancel:` is
/// `Cancelled`; else a kernel message containing `defer:` (parse errors, nesting deeper than the stack allows) is
/// `Defer`; any other kernel message is `Failed` (`kernel_message_error`); tables that do not decode are `Decode`.
pub fn extract_file_within(
    file_path: &str,
    content: &str,
    language: Language,
    parse_timeout_ms: u32,
) -> Result<ExtractionResult, KernelError> {
    if !KERNEL_LANGUAGES.contains(&language) {
        return Err(KernelError::Unsupported(language));
    }
    let started = Instant::now();
    let source = content;
    let pre = pre_parse(file_path, source, language);
    let budget_ms = resolve_parse_budget_ms(parse_timeout_ms, pre.encode_utf16().count());
    let content: &str = &pre;
    let lang = language.as_str();
    let mut tree = None;
    let mut save = |(tables, parsed)| { tree = Some(parsed); tables };
    let walked = ::kernel::parse_budget::with_budget(Some(budget_ms), || {
        ::kernel::stack::run_guarded(|| match lang {
            "java" => ::kernel::java::extract(file_path, content),
            "python" => ::kernel::python::extract_with_tree(file_path, content).map(&mut save),
            "go" => ::kernel::go::extract(file_path, content),
            "c" | "cpp" => ::kernel::ccpp::extract(file_path, content, lang),
            "rust" => ::kernel::rustlang::extract_with_tree(file_path, content).map(&mut save),
            "csharp" => ::kernel::csharp::extract(file_path, content),
            "ruby" => ::kernel::ruby::extract(file_path, content),
            "php" => ::kernel::php::extract(file_path, content),
            "swift" => ::kernel::swift::extract(file_path, content),
            "kotlin" => ::kernel::kotlin::extract(file_path, content),
            "r" => ::kernel::rlang::extract(file_path, content),
            "lua" | "luau" => ::kernel::lua::extract(file_path, content, lang),
            "scala" => ::kernel::scala::extract(file_path, content),
            "dart" => ::kernel::dart::extract(file_path, content),
            _ => ::kernel::tsjs::extract(file_path, content, lang),
        })
    });
    let out = match walked {
        Ok(out) => out,
        Err(message) if message.starts_with("timeout:") => return Ok(parse_timeout_result(file_path, budget_ms)),
        Err(message) => return Err(kernel_message_error(message)),
    };
    let mut result = decode_tables(&out, file_path, language)?;
    if let Some(tree) = tree {
        extract_unit_facts::record(&mut result, tree.root_node(), |node| &content[node.byte_range()]);
    }
    result.unresolved_references.extend(commonjs_require_refs(file_path, source, language));
    result.duration_ms = started.elapsed().as_secs_f64() * 1000.0;
    if language == Language::Cpp {
        append_cpp_macro_methods(&mut result, file_path, source, content);
    }
    Ok(result)
}
