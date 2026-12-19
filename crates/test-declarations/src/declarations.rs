use crate::declarations_tokens::tokens;
use crate::{Declaration, Syntax};

pub fn declarations(text: &str, syntax: Syntax, names: &[&str]) -> Vec<Declaration> {
    let function = match syntax {
        Syntax::Rust => "fn",
        Syntax::Swift => "func",
    };
    let mut found = Vec::new();
    let mut blocks = Vec::new();
    let mut pending = Header::default();
    let mut input = tokens(text, syntax).peekable();
    let mut previous = "";
    while let Some((token, _)) = input.next() {
        match token {
            _ if pending.nested() => pending.read(syntax, previous, token, None),
            "{" => blocks.push(std::mem::take(&mut pending).name),
            "}" => {
                pending = Header::default();
                blocks.pop();
            }
            ";" => pending = Header::default(),
            _ if token == function => {
                if let Some((name, line)) = input
                    .peek()
                    .and_then(|&(word, line)| identifier(word).map(|name| (name, line)))
                {
                    input.next();
                    pending = Header::default();
                    if names.contains(&name) {
                        found.push(Declaration {
                            name: name.to_owned(),
                            line,
                            owner: blocks.iter().rev().flatten().next().map(|s| s.to_string()),
                        });
                    }
                }
            }
            _ => pending.read(syntax, previous, token, input.peek().map(|t| t.0)),
        }
        previous = token;
    }
    found
}

fn identifier(token: &str) -> Option<&str> {
    let name = token.strip_prefix("r#").unwrap_or(token).trim_matches('`');
    name.starts_with(|c: char| c == '_' || c.is_alphabetic())
        .then_some(name)
}

#[derive(Default)]
struct Header<'a> {
    kind: &'a str,
    name: Option<&'a str>,
    depth: usize,
}

impl<'a> Header<'a> {
    fn nested(&self) -> bool {
        !self.kind.is_empty() && self.depth > 0
    }

    fn read(&mut self, syntax: Syntax, previous: &str, token: &'a str, next: Option<&str>) {
        if self.kind.is_empty() {
            if is_owner(syntax, previous, token, next) {
                self.kind = token;
            }
            return;
        }
        match token {
            "<" | "[" | "(" | "{" => self.depth += 1,
            ">" if previous == "-" => {}
            ">" | "]" | ")" | "}" => self.depth = self.depth.saturating_sub(1),
            _ if self.depth > 0 => {}
            "where" => self.kind = "",
            "for" if self.kind == "impl" => self.name = None,
            "mut" | "dyn" if self.kind == "impl" => {}
            ":" if self.kind == "extension" => self.kind = "",
            _ => {
                if let Some(name) = identifier(token) {
                    self.name = Some(name);
                    if !matches!(self.kind, "impl" | "extension") {
                        self.kind = "";
                    }
                }
            }
        }
    }
}

fn is_owner(syntax: Syntax, previous: &str, token: &str, next: Option<&str>) -> bool {
    match (syntax, token) {
        (Syntax::Rust, "trait") => true,
        (Syntax::Rust, "impl") => {
            matches!(previous, "" | "{" | "}" | ";" | "]" | "unsafe" | "default")
        }
        (Syntax::Swift, "struct" | "enum" | "actor" | "extension" | "class") => {
            !matches!(previous, "(" | ",") && next.is_some_and(declared_name)
        }
        _ => false,
    }
}

fn declared_name(word: &str) -> bool {
    identifier(word).is_some()
        && !matches!(
            word,
            "func"
                | "var"
                | "let"
                | "subscript"
                | "init"
                | "deinit"
                | "override"
                | "final"
                | "static"
                | "convenience"
                | "required"
                | "typealias"
                | "open"
                | "public"
                | "private"
                | "internal"
                | "fileprivate"
                | "package"
                | "dynamic"
                | "nonisolated"
                | "isolated"
                | "mutating"
                | "nonmutating"
        )
}
