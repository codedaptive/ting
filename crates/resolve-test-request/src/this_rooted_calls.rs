//! `this_rooted_calls`: whether a `->` ends a `$this` call chain (fork 4fdda779, tier-synthesizer.ts:1087-1117).

use crate::close_paren::close_paren;
use resolve_framework_object_literal::skip_js_space;

/// Whether the `->` at `arrow` ends a chain rooted at `$this` that only calls methods
/// (`$this->actingAs($u)->withHeaders([…])->`), so `$this->app->get('config')`, a container lookup through a
/// property, is never a request. Tries the four nearest `$this` before `arrow` (4fdda779 :1087-1117).
pub(crate) fn this_rooted_calls(s: &str, arrow: usize) -> bool {
    let b = s.as_bytes();
    let mut from = arrow;
    for _ in 0..4 {
        // JavaScript's `lastIndexOf('$this', from - 1)`: the last start at or before `from - 1`.
        let last_start = from.saturating_sub(1).min(b.len().saturating_sub(5));
        let Some(root) = (0..=last_start)
            .rev()
            .find(|&at| b[at..].starts_with(b"$this"))
        else {
            return false;
        };
        if chain_reaches(s, root + 5, arrow) {
            return true;
        }
        from = root;
    }
    false
}

/// Whether `->name(…)` calls, from `i`, lead exactly to `arrow`.
fn chain_reaches(s: &str, mut i: usize, arrow: usize) -> bool {
    let b = s.as_bytes();
    loop {
        i = skip_js_space(s, i);
        if i == arrow {
            return true;
        }
        if !b[i..].starts_with(b"->") {
            return false;
        }
        i = skip_js_space(s, i + 2);
        // The fork reads the name from the next 64 characters only.
        let name = b[i..]
            .iter()
            .take(64)
            .take_while(|c| c.is_ascii_alphanumeric() || **c == b'_')
            .count();
        if name == 0 {
            return false;
        }
        i = skip_js_space(s, i + name);
        if b.get(i) != Some(&b'(') {
            return false;
        }
        let Some(close) = close_paren(s, i) else {
            return false;
        };
        i = close + 1;
    }
}
