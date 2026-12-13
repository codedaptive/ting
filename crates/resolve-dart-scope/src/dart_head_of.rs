//! `DartHead::of`.

use std::sync::LazyLock;
use regex::Regex;
use resolve_base_model::context::file_lines;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// How many lines past its first a declaration's head is read (fork `name-matcher.ts:6188`).
const HEAD_LINES: u32 = 40;
/// Fork `DART_HEAD_WORDS` (`name-matcher.ts:6174`).
const HEAD_WORDS: [&str; 4] = ["extends", "with", "implements", "on"];

static BLOCK_COMMENT: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"(?s)/\*.*?\*/").ok());
static LINE_COMMENT: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"//[^\n]*").ok());
static KEYWORD: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)(class|mixin|extension|enum)(?-u:\b)").ok());
static CLAUSE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"(?s)(?:(?-u:\b)(?:extends|with|implements|on)(?-u:\b)|=)(.*)$").ok());
static IDENTIFIER: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"[A-Za-z_$][0-9A-Za-z_$]*").ok());
static EXTENSION_TYPE: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^extension\s+type(?-u:\b)").ok());

/// The head text with type arguments dropped, up to the body (`{`) or the end of a mixin application (`;`).
fn flat_head(text: &str) -> String {
    let mut depth = 0u32;
    let mut flat = String::new();
    for ch in text.chars() {
        match ch {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            '{' | ';' if depth == 0 => break,
            _ if depth == 0 => flat.push(ch),
            _ => {}
        }
    }
    flat
}

impl DartHead {
    /// Reads the head of `decl` from its source: its first line and up to 40 more within it, comments and type
    /// arguments dropped, so riverpod's `class $NotifierProviderElement< // … NotifierT extends $Notifier<ValueT>,
    /// ValueT > extends $ClassProviderElement<…> with ElementWithFuture<…>` reads as `extends $ClassProviderElement
    /// with ElementWithFuture`, and `class A = B with C;` as its mixin application.
    pub fn of(decl: &Node, ctx: &dyn ResolutionContext) -> DartHead {
        let regexes = (
            BLOCK_COMMENT.as_ref(),
            LINE_COMMENT.as_ref(),
            KEYWORD.as_ref(),
            CLAUSE.as_ref(),
            IDENTIFIER.as_ref(),
            EXTENSION_TYPE.as_ref(),
        );
        let (Some(block), Some(line), Some(keyword), Some(clause), Some(identifier), Some(extension_type)) = regexes
        else {
            return DartHead::default();
        };
        let from = decl.start_line.saturating_sub(1) as usize;
        let to = decl.end_line.min(decl.start_line.saturating_add(HEAD_LINES)) as usize;
        let text = file_lines(ctx, &decl.file_path)
            .unwrap_or_default()
            .iter()
            .skip(from)
            .take(to.saturating_sub(from))
            .cloned()
            .collect::<Vec<_>>()
            .join("\n");
        let text = block.replace_all(&text, " ");
        let flat = flat_head(&line.replace_all(&text, " "));
        let found = keyword.captures(&flat);
        let head = found.as_ref().and_then(|c| c.get(0)).map_or(flat.as_str(), |m| &flat[m.start()..]);
        let listed = clause.captures(head).and_then(|c| c.get(1)).map_or("", |m| m.as_str());
        DartHead {
            supers: identifier
                .find_iter(listed)
                .map(|m| m.as_str())
                .filter(|w| !HEAD_WORDS.contains(w))
                .map(str::to_owned)
                .collect(),
            extension: found.and_then(|c| c.get(1)).is_some_and(|k| k.as_str() == "extension")
                && !extension_type.is_match(head),
        }
    }
}

/// A Dart type declaration's head (fork `dartHeadOf`, `name-matcher.ts:6185-6209`). Read by `DartHead::of`.
#[derive(Debug, Default, PartialEq)]
pub struct DartHead {
    /// The simple names it extends, mixes in, implements, or (an extension or mixin) sits `on`, in order.
    pub supers: Vec<String>,
    /// Whether it is an `extension` (not an `extension type`), whose one supertype is the type it extends.
    pub extension: bool,
}
