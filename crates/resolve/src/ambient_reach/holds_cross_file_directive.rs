use crate::cpp::is_cpp_alias_file;
use ::shared::Language;

pub(crate) fn holds_cross_file_directive(language: Language, path: &str) -> bool {
    matches!(language, Language::Python | Language::Csharp | Language::Dart) || is_cpp_alias_file(path)
}
