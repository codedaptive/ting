use std::sync::LazyLock;

use regex::Regex;

use super::extract_python_path_imports::extract_python_path_imports;
use super::js_space::JS_SPACE;
use super::python_from_imports::python_from_imports;
use crate::types::ImportMapping;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

static IMPORT: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(r"(?m)(?:^|[\r\x{2028}\x{2029}])import[ \t]+((?:[^\n\\;]|\\\r?\n)+)")
});

static ITEM: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^{s}*([A-Za-z0-9_.]+)(?:{s}+as{s}+([A-Za-z0-9_]+))?{s}*$",
        s = JS_SPACE
    ))
});

static CONTINUATION: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"\\\r?\n"));

pub(super) fn extract_python_imports(content: &str) -> Vec<ImportMapping> {
    let code = strip_comments_for_regex(content, CommentLang::Python);
    let mut out = extract_python_path_imports(&code);
    out.extend(python_from_imports(&code).into_iter().flat_map(|statement| {
        let source = statement.source;
        statement
            .names
            .into_iter()
            .map(move |(name, alias)| ImportMapping {
                local_name: alias,
                exported_name: name,
                source: source.clone(),
                is_default: false,
                is_namespace: false,
                resolved_path: None,
            })
    }));
    let (Ok(import), Ok(item), Ok(continuation)) = (&*IMPORT, &*ITEM, &*CONTINUATION) else {
        return out;
    };
    for m in import.captures_iter(&code) {
        let list = continuation.replace_all(&m[1], " ");
        for im in list.split(',').filter_map(|raw| item.captures(raw)) {
            let module = &im[1];
            let local = im.get(2).map_or_else(
                || module.rsplit('.').next().unwrap_or(module),
                |a| a.as_str(),
            );
            out.push(ImportMapping {
                local_name: local.to_string(),
                exported_name: "*".to_string(),
                source: module.to_string(),
                is_default: false,
                is_namespace: true,
                resolved_path: None,
            });
        }
    }
    out
}
