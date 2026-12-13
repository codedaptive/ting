//! Java and Kotlin imports name a declaration by its fully qualified name (`import com.example.Bar`), not a file: they
//! resolve through the qualified-name index (fork `resolveJvmImport`, `import-resolver.ts:2658-2697`), and so does a
//! dotted reference through an imported type (`resolveJavaImportedReference`, `:4113-4172`).

mod kmp_build_target;
mod kmp_source_set;
mod pick_closest_jvm_candidate;
mod pick_jvm_declaration;
mod resolve_java_imported_reference;
mod resolve_jvm_import;
pub use resolve_java_imported_reference::resolve_java_imported_reference;
pub use resolve_jvm_import::resolve_jvm_import;
