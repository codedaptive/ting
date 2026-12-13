//! The method a mapping annotation is written on (fork 4fdda779 src/resolution/frameworks/java.ts:567-577,663-733).

use crate::read_annotation::read_annotation;
use crate::read_annotation::read_identifier;
use crate::skip_group::skip_group;
use resolve_framework_object_literal::skip_js_space;
use ::shared_model::Language;

/// Java modifiers a method may carry before its type parameters and return type.
const JAVA_METHOD_MODIFIERS: &[&str] = &[
    "public", "protected", "private", "static", "final", "abstract", "synchronized", "native", "strictfp", "default",
];
/// Kotlin modifiers a function may carry before `fun`.
const KOTLIN_FUN_MODIFIERS: &[&str] = &[
    "public", "protected", "private", "internal", "open", "override", "final", "abstract", "suspend", "inline",
    "operator", "infix", "tailrec", "external", "actual", "expect",
];
/// Words that begin a declaration other than a method where a Java return type would stand.
const NOT_A_RETURN_TYPE: &[&str] = &["class", "interface", "enum", "record"];

/// Past the annotations and modifiers at `from`, which come in any order (`public @ResponseBody String x()`);
/// `None` when an annotation's arguments never close.
fn skip_annotations_and_modifiers(s: &str, from: usize, lang: Language, modifiers: &[&str]) -> Option<usize> {
    let mut i = from;
    loop {
        i = skip_js_space(s, i);
        if s.as_bytes().get(i) == Some(&b'@') {
            i = read_annotation(s, i, lang)?.end;
            continue;
        }
        match read_identifier(s, i) {
            Some(word) if modifiers.contains(&word) => i += word.len(),
            _ => return Some(i),
        }
    }
}

/// Past a Java return type starting at `i`: its qualifiers, type arguments and array dimensions. `None` when no
/// type is there, the word starts another declaration, or a group never closes.
fn skip_java_return_type(s: &str, mut i: usize) -> Option<usize> {
    let bytes = s.as_bytes();
    let ty = read_identifier(s, i).filter(|word| !NOT_A_RETURN_TYPE.contains(word))?;
    i += ty.len();
    loop {
        let j = skip_js_space(s, i);
        match bytes.get(j) {
            Some(b'<') => i = skip_group(s, j)?,
            Some(b'.') => {
                let k = skip_js_space(s, j + 1);
                i = k + read_identifier(s, k)?.len();
            }
            Some(b'[') if bytes.get(skip_js_space(s, j + 1)) == Some(&b']') => i = skip_js_space(s, j + 1) + 1,
            _ => return Some(i),
        }
    }
}

/// The name of the method the annotation at `at` is written on: past it and every annotation stacked with it, the
/// modifiers (none for a package-private Java method), the type parameters and the return type to `name(`; for
/// Kotlin, past the modifiers to `fun`, its type parameters and `name(`. `None` when the annotation sits on no
/// method: a field, a constructor, a class.
pub(crate) fn annotated_method_name(s: &str, at: usize, lang: Language) -> Option<String> {
    let bytes = s.as_bytes();
    let kotlin = lang == Language::Kotlin;
    let modifiers = if kotlin { KOTLIN_FUN_MODIFIERS } else { JAVA_METHOD_MODIFIERS };
    let mut i = skip_annotations_and_modifiers(s, at, lang, modifiers)?;
    if kotlin {
        if read_identifier(s, i) != Some("fun") {
            return None;
        }
        i = skip_js_space(s, i + 3);
        if bytes.get(i) == Some(&b'<') {
            i = skip_js_space(s, skip_group(s, i)?);
        }
    } else {
        if bytes.get(i) == Some(&b'<') {
            i = skip_group(s, i)?;
        }
        // Annotations on the return type: `<T> @Nullable T x()`.
        i = skip_annotations_and_modifiers(s, i, lang, modifiers)?;
        i = skip_js_space(s, skip_java_return_type(s, i)?);
    }
    let name = read_identifier(s, i)?;
    (bytes.get(skip_js_space(s, i + name.len())) == Some(&b'(')).then(|| name.to_string())
}
