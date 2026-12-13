//! `SwiftTypes::extended_path`: the dotted path an `extension A.B {` names.

use std::sync::OnceLock;
use regex::Regex;
use crate::swift_types::SwiftTypes;
use shared_model::Node;
use resolve_swift_paths::declares_extension;
use shared_model::Language;
use shared_model::NodeKind;
use resolve_swift_paths::Chain;
use resolve_swift_paths::is_type_kind;

impl SwiftTypes<'_> {
    /// `extension API.PackageController {` gives `API::PackageController`; `None` for anything but an extension of a
    /// nested type (fork `extendedPath`). Read from the node's line (from its column) and the three after, string
    /// literals emptied.
    pub fn extended_path(&self, node: &Node) -> Option<String> {
        static STRING: OnceLock<Regex> = OnceLock::new();
        static WRITTEN: OnceLock<Regex> = OnceLock::new();
        let string = STRING.get_or_init(|| {
            Regex::new(r#""(?:[^"\\\n]|\\.)*""#).expect("the string pattern is a valid regex")
        });
        let written = WRITTEN.get_or_init(|| {
            Regex::new(r"(?-u:\b)extension\s+((?:[A-Za-z_]\w*\s*\.\s*)+[A-Za-z_]\w*)")
                .expect("the extension pattern is a valid regex")
        });
        if !self.is_extension(node) {
            return None;
        }
        let lines = self.lines_of(&node.file_path)?;
        let at = node.start_line as usize;
        let first = lines.get(at.saturating_sub(1)).map_or("", String::as_str);
        let first = first.get(node.start_column as usize..).unwrap_or("");
        let mut head = vec![first];
        head.extend(lines.iter().skip(at).take(3).map(String::as_str));
        let head = string.replace_all(&head.join(" "), "\"\"").into_owned();
        let found = written.captures(&head)?;
        let path: String = found[1].chars().filter(|c| !c.is_whitespace()).collect();
        Some(path.split('.').collect::<Vec<_>>().join("::"))
    }
}

impl SwiftTypes<'_> {
    /// Whether this Swift node is an `extension` of a type rather than its declaration. Extraction classifies an
    /// extension as a class (it is neither struct nor enum), so only class nodes are asked; the answer is read from
    /// the source and remembered.
    pub fn is_extension(&self, node: &Node) -> bool {
        if node.language != Language::Swift || node.kind != NodeKind::Class {
            return false;
        }
        if let Some(hit) = self.memo.extension.get(&node.id) {
            return hit;
        }
        let extension = self
            .lines_of(&node.file_path)
            .is_some_and(|lines| declares_extension(&lines, node));
        self.memo.extension.put(node.id.clone(), extension)
    }
}

impl SwiftTypes<'_> {
    /// The project's extensions of a type it does not declare, by the path each extends (fork `extensionsOnly`):
    /// `extension View2 {}` under `View2` when the index holds no declaration of `View2`. Empty when any project node of
    /// the name is a declaration: a conformance to it resolves to that declaration instead.
    pub fn extensions_only(&self, name: &str) -> Chain {
        let mut by_path: Chain = Vec::new();
        let typed: Vec<_> = self
            .ctx
            .get_nodes_by_name(name)
            .into_iter()
            .filter(|n| n.language == Language::Swift && is_type_kind(n.kind))
            .collect();
        if typed.is_empty() || !typed.iter().all(|n| self.is_extension(n)) {
            return by_path;
        }
        for n in typed {
            let path = self
                .extended_path(&n)
                .unwrap_or_else(|| n.qualified_name.clone());
            match by_path.iter_mut().find(|(p, _)| *p == path) {
                Some((_, at)) => at.push(n),
                None => by_path.push((path, vec![n])),
            }
        }
        by_path
    }
}
