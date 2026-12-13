//! `ExactNameMemo`: the files and scans exact-name matching reads, kept for one resolver.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use resolve_csharp_memo::CsharpMemo;
use resolve_dart_memo::DartMemo;
use crate::python_memo::PythonMemo;
use crate::file_text::FileText;
use crate::kotlin_file_scope::KotlinFileScope;
use resolve_ruby_scope::RubyMemo;
use resolve_ts_declarations::TsFieldMemo;

/// What the exact-name candidate filters and the receiver step's guesses read, one per resolver beside `RustMemo` (the
/// fork's per-context memos of `name-matcher.ts` at 4fdda779): each file's text and lines, read once per path, whether
/// each reference site has a receiver on its line (shared by C#'s and CFML's scope filters), the project's Scala
/// package objects, scanned once, C#'s and Dart's scope evidence (`csharp`, `dart`), Python's bare-call evidence
/// (`python`), Ruby's scope reading (`ruby`), per JS/TS file whether it is a sealed module and the names its export
/// lists give, per file and name whether the file binds that name itself, per Kotlin file its package and imports
/// (`kotlin_file_scopes`), and the TS/JS `this`-field walk's class lines, field declarations and named classes
/// (`ts_field`; its class lines only for the latest `TS_CLASS_LINES_KEEP` (32) class ranges). A file that cannot be
/// read is kept as `None`, so it is not asked for again. `clear` drops everything, `ts_field` included, when the graph
/// or the files change. A memo serves one context.
#[derive(Debug, Default)]
pub struct ExactNameMemo {
    /// Per file: its text and lines (`None` for a file that cannot be read).
    pub(crate) files: Mutex<HashMap<String, Option<Arc<FileText>>>>,
    /// `NO_RECEIVER_LINES` (`name-matcher.ts:8820`): whether a reference has no receiver on its line, by its file,
    /// line, column and name (the fork keys it by the reference object); read by `has_no_receiver_on_line`.
    pub no_receiver_lines: Mutex<HashMap<(String, u32, u32, String), bool>>,
    /// Every Scala `package object`, by name, with the simple names it extends (`scala_package_objects`).
    pub(crate) package_objects: Mutex<Option<Arc<HashMap<String, Vec<String>>>>>,
    /// Per file, whether it is a module that exports nothing (fork `SEALED_MODULES`, `name-matcher.ts:1959`); read by
    /// `is_sealed_module`.
    pub sealed_modules: Mutex<HashMap<String, bool>>,
    /// Per file, the names its export lists give, or `None` for a file that is no ES module (fork `ESM_EXPORT_LISTS`,
    /// `:2145`); read by `is_unexported_module_binding`.
    pub esm_export_lists: Mutex<HashMap<String, Option<Arc<HashSet<String>>>>>,
    /// Per file and name, whether the file binds the name itself (fork `LOCAL_BINDING_MEMO`,
    /// `name-matcher.ts:14086-14099`); read by `is_js_locally_bound`.
    pub local_bindings: Mutex<HashMap<(String, String), bool>>,
    /// Per Kotlin file, its package and what its imports bring in (fork `KOTLIN_FILE_SCOPES`,
    /// `name-matcher.ts:9109`); read by `kotlin_file_scope`.
    pub(crate) kotlin_file_scopes: Mutex<HashMap<String, Arc<KotlinFileScope>>>,
    /// C#'s exact-name scope evidence.
    pub csharp: CsharpMemo,
    /// Dart's scope evidence.
    pub dart: DartMemo,
    /// Python's bare-call evidence: the module index, built once per memo (until `clear`), and per-file code lines,
    /// imports and bindings.
    pub python: PythonMemo,
    /// Ruby's scope reading: mixins, ancestries, method owners and file scopes (fork `name-matcher.ts:8852-9039`).
    pub ruby: RubyMemo,
    /// The TS/JS `this`-field walk's class lines, field declarations and named classes (fork `name-matcher.ts:
    /// 30097-30125,30312-30326,30919-30938`).
    pub ts_field: TsFieldMemo,
}
