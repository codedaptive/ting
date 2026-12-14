//! The common annotation gate from f2b04c92 tree-sitter.ts (TYPE_ANNOTATION_LANGUAGES).

use ::shared_model::Language;

pub fn type_annotations_enabled(language: Language) -> bool {
    matches!(
        language,
        Language::Typescript
            | Language::Tsx
            | Language::Arkts
            | Language::Dart
            | Language::Kotlin
            | Language::Swift
            | Language::Rust
            | Language::Go
            | Language::Java
            | Language::Csharp
            | Language::Scala
            | Language::Php
    )
}
