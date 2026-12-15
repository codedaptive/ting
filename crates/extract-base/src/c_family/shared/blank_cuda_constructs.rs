//! `blank_cuda_constructs`: the fork's `blankCudaConstructs`.

use ::source_model::js::is_js_space;
use ::source_model::js::is_word;
use ::source_model::js::js_view;
use ::source_model::js::word_end;

const SPECIFIERS: [&[u8]; 10] = [
    b"__global__",
    b"__device__",
    b"__host__",
    b"__constant__",
    b"__shared__",
    b"__managed__",
    b"__grid_constant__",
    b"__forceinline__",
    b"__noinline__",
    b"__launch_bounds__",
];

/// Blank the CUDA constructs tree-sitter-cpp cannot read (#387): `__launch_bounds__(…)` with its arguments, the
/// execution-space and storage specifiers (`__global__`, `__shared__`, …), and a kernel launch's `<<<…>>>` config
/// (so `step<<<grid, block>>>(args)` parses as a call). Each becomes spaces of the same length. A launch config is
/// at most 400 units without a `;` and is blanked only when its braces balance, so a merge-conflict marker is left
/// alone; its newlines stay.
pub fn blank_cuda_constructs(units: &[u16]) -> Vec<u16> {
    let mut out = units.to_vec();
    if units.windows(2).any(|w| w == [u16::from(b'_'); 2]) {
        let view = js_view(&out);
        for (start, end) in launch_bounds(&view) {
            out[start..end].fill(u16::from(b' '));
        }
        let view = js_view(&out);
        let mut at = 0;
        while at < view.len() {
            if is_word(view[at]) && (at == 0 || !is_word(view[at - 1])) {
                let end = word_end(&view, at);
                if SPECIFIERS.contains(&&view[at..end]) {
                    out[at..end].fill(u16::from(b' '));
                }
                at = end;
            } else {
                at += 1;
            }
        }
    }
    let view = js_view(&out);
    let mut at = 0;
    while let Some(k) = view[at.min(view.len())..].windows(3).position(|w| w == b"<<<") {
        let start = at + k;
        let body = start + 3;
        let close = (0..=400).map(|n| body + n).take_while(|&q| q <= view.len() && !view[body..q].contains(&b';'));
        let Some(q) = close.into_iter().find(|&q| view[q..].starts_with(b">>>")) else {
            at = start + 1;
            continue;
        };
        let end = q + 3;
        let mut depth = 0i32;
        let balanced = view[start..end].iter().all(|&b| {
            depth += i32::from(b == b'{') - i32::from(b == b'}');
            depth >= 0
        }) && depth == 0;
        if balanced {
            for (k, unit) in out[start..end].iter_mut().enumerate() {
                if view[start + k] != b'\n' {
                    *unit = u16::from(b' ');
                }
            }
        }
        at = end;
    }
    out
}

/// The spans of `\b__launch_bounds__\s*\([^()\n]*\)`.
fn launch_bounds(view: &[u8]) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut at = 0;
    while let Some(k) = view[at..].windows(17).position(|w| w == b"__launch_bounds__") {
        let start = at + k;
        at = start + 1;
        if start > 0 && is_word(view[start - 1]) {
            continue;
        }
        let mut i = start + 17;
        while i < view.len() && is_js_space(view[i]) {
            i += 1;
        }
        if view.get(i) != Some(&b'(') {
            continue;
        }
        let Some(len) = view[i + 1..].iter().position(|&b| matches!(b, b'(' | b')' | b'\n')) else { continue };
        if view[i + 1 + len] == b')' {
            spans.push((start, i + 1 + len + 1));
            at = i + 1 + len + 1;
        }
    }
    spans
}
