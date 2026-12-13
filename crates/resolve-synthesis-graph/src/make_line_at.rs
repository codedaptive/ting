//! Indexed source-line lookup (fork 4fdda779, synth-utils.ts:makeLineAt).

use std::cell::OnceCell;

/// Base line plus newlines strictly before a byte index; builds the newline index lazily (4fdda779).
pub fn make_line_at(src: &str, base_line: u32) -> impl Fn(usize) -> u32 + '_ {
    let newlines = OnceCell::new();
    move |idx| {
        let newlines = newlines.get_or_init(|| {
            src.bytes()
                .enumerate()
                .filter(|(_, byte)| *byte == b'\n')
                .scan(base_line, |line, (pos, _)| {
                    *line += 1;
                    Some((pos, *line))
                })
                .collect::<Vec<_>>()
        });
        newlines[..newlines.partition_point(|(pos, _)| *pos < idx)]
            .last()
            .map_or(base_line, |(_, line)| *line)
    }
}
