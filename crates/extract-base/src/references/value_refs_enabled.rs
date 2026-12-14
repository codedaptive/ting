//! Same-file value references use the pinned language gate and the caller-supplied `CCTING_VALUE_REFS` switch.

use ::shared_model::Language;

pub fn value_refs_enabled(language: Language, value_refs: bool) -> bool {
    use ::shared_model::language::Language::*;
    matches!(
        language,
        Typescript
            | Javascript
            | Tsx
            | Jsx
            | Arkts
            | Go
            | Python
            | Rust
            | Ruby
            | C
            | Java
            | Csharp
            | Php
            | Scala
            | Kotlin
            | Swift
            | Dart
            | Pascal
    ) && value_refs
}
