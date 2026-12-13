//! `blank_c_kernel_annotations`: the fork's `blankCKernelAnnotations`.

use ::source_files::js::is_js_space;
use ::source_files::js::is_word;
use ::source_files::js::js_view;
use ::source_files::js::word_end;

/// The Linux kernel and sparse annotations that sit between storage or type tokens and the declarator: a curated
/// list, since `__u32 count` (a typedef) and `__init foo` (an annotation) look the same.
const ANNOTATIONS: &[&[u8]] = &[
    b"__init", b"__exit", b"__initdata", b"__initconst", b"__exitdata", b"__devinit", b"__devexit", b"__cpuinit",
    b"__meminit", b"__meminitdata", b"__net_init", b"__net_exit", b"__net_initdata", b"__init_or_module", b"__user",
    b"__kernel", b"__iomem", b"__percpu", b"__rcu", b"__force", b"__nocast", b"__must_check", b"__maybe_unused",
    b"__always_unused", b"__used", b"__cold", b"__hot", b"__weak", b"__pure", b"__sched", b"__malloc", b"__visible",
    b"__deprecated", b"__ro_after_init", b"__read_mostly", b"__refdata", b"__latent_entropy", b"__randomize_layout",
    b"__no_randomize_layout", b"__bpf_kfunc", b"__function_aligned", b"__always_inline", b"__noreturn",
    b"__cacheline_aligned_in_smp", b"__cacheline_aligned", b"__cacheline_internodealigned_in_smp",
    b"____cacheline_aligned_in_smp", b"____cacheline_aligned", b"____cacheline_internodealigned_in_smp",
    b"__noclone", b"__lockfunc", b"__ref", b"__private", b"__bitwise", b"__nosavedata", b"__no_kcsan", b"__cpuidle",
    b"__ksym", b"__initdata_memblock", b"__initdata_or_meminfo",
];

/// Blank the listed annotations as whole words, unless an argument list follows (`__aligned(8)` would strand its
/// parentheses; `blank_c_parameterized_annotation_macros` takes those whole). Then, in `container_of(ptr, struct
/// T, member)`, blank the `struct`/`union` keyword of the type argument, which tree-sitter-c cannot read.
/// Equal-length spaces. C only.
pub(crate) fn blank_c_kernel_annotations(units: &[u16]) -> Vec<u16> {
    let mut out = units.to_vec();
    if !units.windows(2).any(|w| w == [u16::from(b'_'); 2]) {
        return out;
    }
    let view = js_view(units);
    let mut annotated = false;
    let mut at = 0;
    while at < view.len() {
        if !is_word(view[at]) || (at > 0 && is_word(view[at - 1])) {
            at += 1;
            continue;
        }
        let end = word_end(&view, at);
        let after = end + view[end..].iter().take_while(|&&b| is_js_space(b)).count();
        if ANNOTATIONS.contains(&&view[at..end]) && view.get(after) != Some(&b'(') {
            out[at..end].fill(u16::from(b' '));
            annotated = true;
        }
        at = end;
    }
    // The fork returns early when no annotation matched, so `container_of` is only rewritten alongside one.
    if !annotated {
        return out;
    }
    let view = js_view(&out);
    let mut at = 0;
    while let Some(k) = view[at..].windows(12).position(|w| w == b"container_of") {
        let start = at + k;
        at = start + 1;
        if start > 0 && is_word(view[start - 1]) {
            continue;
        }
        let open = start + 12 + view[start + 12..].iter().take_while(|&&b| is_js_space(b)).count();
        if view.get(open) != Some(&b'(') {
            continue;
        }
        if let Some((kw, kw_end)) = type_keyword_after_comma(&view, open + 1) {
            out[kw..kw_end].fill(u16::from(b' '));
            at = kw_end + view[kw_end..].iter().take_while(|&&b| is_js_space(b)).count();
        }
    }
    out
}

/// `[^;()]*?,\s*(struct|union)(\s+)` from `from`, lazily: the keyword's span.
fn type_keyword_after_comma(view: &[u8], from: usize) -> Option<(usize, usize)> {
    let mut i = from;
    while i < view.len() && !matches!(view[i], b';' | b'(' | b')') {
        if view[i] == b',' {
            let kw = i + 1 + view[i + 1..].iter().take_while(|&&b| is_js_space(b)).count();
            for word in [&b"struct"[..], b"union"] {
                if view[kw..].starts_with(word) && view.get(kw + word.len()).is_some_and(|&b| is_js_space(b)) {
                    return Some((kw, kw + word.len()));
                }
            }
        }
        i += 1;
    }
    None
}
