//! `blank_cpp_inline_macros`: the fork's `blankCppInlineMacros`.

use ::source_files::js::is_js_space;
use ::source_files::js::is_word;
use ::source_files::js::js_view;
use ::source_files::js::word_end;

/// The curated inline-specifier and linkage macros (Unreal, pugixml, Godot, Boost, Qt, Folly, Abseil, LLVM, V8,
/// Eigen, rapidjson, Mozilla, protobuf, {fmt}, Hedley, GLM, Bullet, Skia, OpenCV, EASTL, Cocos2d-x, GLib, SQLite,
/// Windows calling conventions). A new codebase's macro is added by its exact token.
const INLINE_MACROS: &[&[u8]] = &[
    b"FORCEINLINE_DEBUGGABLE", b"FORCENOINLINE", b"FORCEINLINE", b"PUGI__FN_NO_INLINE", b"PUGI__FN",
    b"PUGIXML_FUNCTION", b"_ALWAYS_INLINE_", b"_FORCE_INLINE_", b"BOOST_FORCEINLINE", b"BOOST_NOINLINE",
    b"Q_INVOKABLE", b"Q_SCRIPTABLE", b"Q_ALWAYS_INLINE", b"Q_SLOT", b"Q_SIGNAL", b"FOLLY_ALWAYS_INLINE",
    b"FOLLY_NOINLINE", b"ABSL_ATTRIBUTE_ALWAYS_INLINE", b"ABSL_ATTRIBUTE_NOINLINE", b"LLVM_ATTRIBUTE_ALWAYS_INLINE",
    b"LLVM_ATTRIBUTE_NOINLINE", b"V8_INLINE", b"V8_NOINLINE", b"EIGEN_STRONG_INLINE", b"EIGEN_ALWAYS_INLINE",
    b"EIGEN_DEVICE_FUNC", b"RAPIDJSON_FORCEINLINE", b"MOZ_ALWAYS_INLINE", b"MOZ_NEVER_INLINE",
    b"PROTOBUF_ALWAYS_INLINE", b"PROTOBUF_NOINLINE", b"FMT_CONSTEXPR20", b"FMT_CONSTEXPR", b"FMT_INLINE",
    b"JSON_HEDLEY_ALWAYS_INLINE", b"JSON_HEDLEY_NEVER_INLINE", b"HEDLEY_ALWAYS_INLINE", b"HEDLEY_NEVER_INLINE",
    b"GLM_FUNC_QUALIFIER", b"GLM_FUNC_DECL", b"GLM_CONSTEXPR", b"GLM_INLINE", b"SIMD_FORCE_INLINE",
    b"SK_ALWAYS_INLINE", b"CV_ALWAYS_INLINE", b"CV_INLINE", b"EA_FORCE_INLINE", b"EA_NOINLINE", b"CC_INLINE",
    b"NEVER_INLINE", b"G_INLINE_FUNC", b"SQLITE_PRIVATE", b"SQLITE_API", b"STDMETHODCALLTYPE", b"WINAPIV",
    b"WINAPI", b"APIENTRY", b"ALWAYS_INLINE", b"FORCE_INLINE", b"NOINLINE",
];

/// Blank a known inline-specifier macro in front of a function's return type or name (`FORCEINLINE FString
/// GetName(…)`): not knowing it, tree-sitter glues the return type onto the name. Only the exact tokens of the list,
/// as whole words, and only in specifier position (whitespace, then an identifier), so a value use or a longer word
/// stays. Equal-length spaces. C++ only.
pub(crate) fn blank_cpp_inline_macros(units: &[u16]) -> Vec<u16> {
    let view = js_view(units);
    let mut out = units.to_vec();
    let mut at = 0;
    while at < view.len() {
        if !is_word(view[at]) || (at > 0 && is_word(view[at - 1])) {
            at += 1;
            continue;
        }
        let end = word_end(&view, at);
        if INLINE_MACROS.contains(&&view[at..end]) && specifier_follows(&view, end) {
            out[at..end].fill(u16::from(b' '));
        }
        at = end;
    }
    out
}

/// `(?=\s+[A-Za-z_])`.
fn specifier_follows(view: &[u8], end: usize) -> bool {
    let next = end + view[end..].iter().take_while(|&&b| is_js_space(b)).count();
    next > end && view.get(next).is_some_and(|&b| b.is_ascii_alphabetic() || b == b'_')
}
