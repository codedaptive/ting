//! `read_default_export`: the value of an `export default` statement.

use std::sync::OnceLock;
use regex::Regex;

fn declaration_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(concat!(
            r"^(?:async\s+)?function\b\s*(?:\*\s*)?([A-Za-z_$][A-Za-z0-9_$]*)?",
            r"|^(?:abstract\s+)?class\b(?:\s+([A-Za-z_$][A-Za-z0-9_$]*))?"
        ))
        .expect("static pattern")
    })
}

fn arrow_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^(?:async\s+)?(?:[A-Za-z_$][A-Za-z0-9_$]*\s*=>|\()").expect("static pattern")
    })
}

fn binding_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^([A-Za-z_$][A-Za-z0-9_$]*)\s*;?[ \t]*(?:\r?\n|$)").expect("static pattern")
    })
}

/// The value of the `export default` statement whose value starts at byte `at` of comment-blanked `code`: the name a
/// declaration or a binding gives it, `Anonymous` for a function, class or arrow function without one, `None` for any
/// other expression. Reads at most the next 2048 bytes.
pub fn read_default_export(code: &str, at: usize) -> Option<DefaultValue> {
    let mut end = (at + 2048).min(code.len());
    while !code.is_char_boundary(end) {
        end -= 1;
    }
    let rest = &code[at..end];
    if let Some(caps) = declaration_re().captures(rest) {
        let whole = &caps[0];
        // `class extends X` and `class implements X` name nothing: the keyword is not the class's name.
        let name = caps
            .get(1)
            .or_else(|| caps.get(2))
            .map(|m| m.as_str())
            .filter(|name| !matches!(*name, "extends" | "implements"));
        return Some(match name {
            Some(name) => DefaultValue::Named {
                name: name.to_string(),
                name_at: at + whole.len() - name.len(),
                declared: true,
            },
            None => DefaultValue::Anonymous,
        });
    }
    if let Some(arrow) = arrow_re().find(rest) {
        if !arrow.as_str().ends_with('(') {
            return Some(DefaultValue::Anonymous);
        }
        // A parenthesized list is an arrow function's parameters when `=>` or a return type (`(...): JSX.Element =>`)
        // follows it; otherwise it is an expression (`(Foo)`).
        let mut depth = 0;
        for (i, c) in rest
            .char_indices()
            .skip_while(|(i, _)| *i < arrow.end() - 1)
        {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        let after = rest[i + 1..].trim_start();
                        let params = after.starts_with("=>") || after.starts_with(':');
                        return params.then_some(DefaultValue::Anonymous);
                    }
                }
                _ => {}
            }
        }
        return None;
    }
    binding_re().captures(rest).map(|caps| DefaultValue::Named {
        name: caps[1].to_string(),
        name_at: at,
        declared: false,
    })
}

/// What an `export default` statement exports.
#[derive(Debug, Clone, PartialEq)]
pub enum DefaultValue {
    /// A function, class or arrow function with no name: no node stands for it.
    Anonymous,
    /// A declaration or binding with this name, whose name starts at byte `name_at` of the code.
    Named {
        name: String,
        name_at: usize,
        declared: bool,
    },
}
