//! `ts_class_head`: a TS/JS class's head, with its type parameters left out.

use resolve_base_cache::cached_regex::cached_regex;
use shared_model::Node;

/// A TS/JS class's (or interface's) head, from its `class` keyword to its body, with type parameter lists and type
/// arguments left out: the first `extends` in `class EditorPane<M extends object = object> extends Composite<M>` is a
/// constraint, not the class it extends (fork `tsClassHead`, name-matcher.ts:23174-23189). The head is read from the
/// declaration's line and the seven after it, so decorators above the keyword are skipped and the head may wrap. The
/// keyword is found as `class <name>` or `interface <name>`, else the first `class`, else the text's start; `\b` is
/// ASCII, as in JS, so a name such as `$s` ends at the space after it. A `>` after `=` is an arrow's, not a closing
/// angle.
pub fn ts_class_head(lines: &[String], cls: &Node) -> String {
    let from = (cls.start_line.max(1) as usize - 1).min(lines.len());
    let to = (cls.start_line as usize + 7).min(lines.len());
    let text = lines[from..to].join(" ");
    let named = format!(
        r"(?-u:\b)(?:class|interface)\s+{}(?-u:\b)",
        ::regex::escape(&cls.name)
    );
    let start = [named.as_str(), r"(?-u:\b)class(?-u:\b)"]
        .into_iter()
        .find_map(|p| cached_regex(p)?.find(&text).map(|m| m.start()))
        .unwrap_or(0);
    let mut head = String::new();
    let mut angles = 0u32;
    let mut prev = None;
    for c in text[start..].chars() {
        match c {
            '<' => angles += 1,
            '>' if angles > 0 && prev != Some('=') => angles -= 1,
            '{' if angles == 0 => break,
            _ if angles == 0 => head.push(c),
            _ => {}
        }
        prev = Some(c);
    }
    head
}
