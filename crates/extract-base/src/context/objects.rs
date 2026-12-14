use crate::context::NativeWalker;
use ::shared_files::{is_generated_file, is_minified_content};
use shared_model::Language;
use ::tree_sitter::Node;

/// The object-literal syntax kinds whose members the walker treats as an object's own (f2b04c92
/// tree-sitter.ts:2777, 3372): only `object` and `object_expression`.
pub fn is_owned_object_kind(kind: &str) -> bool {
    matches!(kind, "object" | "object_expression")
}

/// Only static object keys can name owned functions; computed members stay with the owner.
/// Returns the function and the key that names it (f2b04c92 tree-sitter.ts:3358-3367).
pub fn owned_member(member: Node) -> Option<(Node, Node)> {
    let (key, function) = match member.kind() {
        "method_definition" => (member.child_by_field_name("name")?, member),
        "pair" => {
            let function = member.child_by_field_name("value")?;
            if !matches!(
                function.kind(),
                "arrow_function" | "function_expression" | "generator_function"
            ) {
                return None;
            }
            (member.child_by_field_name("key")?, function)
        }
        _ => return None,
    };
    matches!(key.kind(), "property_identifier" | "string" | "number").then_some((function, key))
}

/// Recognizes TS/JS object literals with static function members (f2b04c92 #2300); callers apply the file gate.
pub(crate) fn owned_object(node: Node, language: Language) -> Option<Node> {
    if !matches!(
        language,
        Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx | Language::Arkts
    ) || !is_owned_object_kind(node.kind())
    {
        return None;
    }
    (0..node.named_child_count())
        .filter_map(|i| node.named_child(i))
        .any(|n| owned_member(n).is_some())
        .then_some(node)
}

impl NativeWalker<'_> {
    /// The object literal a declaration owns, gated per file (f2b04c92 tree-sitter.ts:3347-3378). Files flagged by
    /// the shared generated-path or minified-content detectors cannot own these members, avoiding bundle symbol noise.
    pub(crate) fn owned_object_value<'t>(&self, value: Node<'t>) -> Option<Node<'t>> {
        let owns = *self
            .owns_objects
            .get_or_init(|| !is_generated_file(self.file_path) && !is_minified_content(self.file_path, self.source));
        owns.then(|| owned_object(value, self.extractor.language())).flatten()
    }
}
