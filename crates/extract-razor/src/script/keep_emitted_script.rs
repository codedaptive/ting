//! `keep_emitted_script`: the fork's `keepEmittedScript` in `src/extraction/razor-script.ts`.

use super::{blank_razor::blank_razor, blanking::blank_span, closing_text::closing_text};

/// Retain recognized `<text>` and `@:` contents, blanking Razor within them and the surrounding C#.
pub(crate) fn keep_emitted_script(s: &[u8], out: &mut [u16], from: usize, to: usize) {
    let mut i = from;
    while i < to {
        let text_tag = s[i..]
            .windows(6)
            .position(|w| w == b"<text>")
            .map(|at| i + at);
        let line_tag = s[i..].windows(2).position(|w| w == b"@:").map(|at| i + at);
        let Some(next) = [text_tag, line_tag]
            .into_iter()
            .flatten()
            .filter(|&at| at < to)
            .min()
        else {
            blank_span(out, i, to);
            return;
        };
        blank_span(out, i, next);
        if Some(next) == line_tag {
            let stop = s[next..]
                .iter()
                .position(|&c| c == b'\n')
                .map_or(to, |end| to.min(next + end));
            blank_span(out, next, next + 2);
            blank_razor(s, out, next + 2, stop);
            i = stop;
        } else {
            let Some(close) = closing_text(s, next, to) else {
                blank_span(out, next, to);
                return;
            };
            blank_span(out, next, next + b"<text>".len());
            blank_razor(s, out, next + b"<text>".len(), close);
            blank_span(out, close, close + b"</text>".len());
            i = close + b"</text>".len();
        }
    }
}
