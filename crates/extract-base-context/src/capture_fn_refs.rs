use crate::{ExtractorContext, FnRefCandidate, WalkedSyntaxIds};
use ::shared::{EdgeKind, Language, ReferenceKind};
use ::tree_sitter::Node;
use extract_base_markup::bare_ref;
use extract_base_references::{candidate_values, fn_ref_rule, function_ref_spec, normalize_fn_value};

impl ExtractorContext<'_> {
    pub fn capture_fn_refs(&mut self, node: Node) {
        let Some(spec) = function_ref_spec(self.extractor.language()) else {
            return;
        };
        let Some((mode, field)) = fn_ref_rule(self.extractor.language(), node.kind()) else {
            return;
        };
        let Some(owner) = self.node_stack.last().cloned() else {
            return;
        };
        if !self.dependencies.captured.insert((node.id(), owner.clone())) {
            return;
        }
        for value in candidate_values(node, mode, field, &self.walk_source()) {
            let explicit = !spec.ids.contains(&value.kind());
            for (name, syntax, skip_gate) in normalize_fn_value(value, &spec, &self.walk_source(), 0) {
                if name.is_empty()
                    || matches!(
                        name.as_str(),
                        "this"
                            | "self"
                            | "super"
                            | "null"
                            | "nil"
                            | "true"
                            | "false"
                            | "undefined"
                            | "new"
                            | "NULL"
                            | "nullptr"
                            | "None"
                    )
                {
                    continue;
                }
                let (line, column) = self.position(self.layer.start_position(syntax).row, self.layer.start_byte(syntax));
                let mut reference = bare_ref(&owner, name, EdgeKind::References, line, column);
                reference.reference_kind = ReferenceKind::FunctionRef;
                self.dependencies.candidates.push(FnRefCandidate {
                    reference,
                    mode,
                    explicit,
                    skip_gate,
                    container: self.layer.byte_range(node),
                });
            }
        }
    }

    /// Function-as-value candidates among the wrapper's arguments, from the component; the wrapped component
    /// (`base`) is what the component renders, so its candidate is dropped.
    pub fn capture_wrapper_argument_refs(&mut self, args: Node, base: Option<Node>) {
        let before = self.dependencies.candidates.len();
        self.capture_fn_refs(args);
        let Some(base) = base else {
            return;
        };
        let at = self.position(self.layer.start_position(base).row, self.layer.start_byte(base));
        let mut index = 0;
        self.dependencies.candidates.retain(|candidate| {
            index += 1;
            index <= before || (candidate.reference.line, candidate.reference.column) != at
        });
    }

    /// Captures function-as-value candidates without extracting nodes, imports or calls or changing scope. Skips
    /// the exact roots in `walked`, stops past depth 12, and stops at nested callables to leave their bodies to
    /// their own walks. The depth bound limits work in the capture-only fallback.
    pub fn scan_fn_refs_skipping(&mut self, node: Node, depth: usize, walked: Option<&WalkedSyntaxIds>) {
        if function_ref_spec(self.extractor.language()).is_none()
            || depth > 12
            || walked.is_some_and(|ids| ids.contains(&node.id()))
        {
            return;
        }
        let lua_function =
            matches!(self.extractor.language(), Language::Lua | Language::Luau) && node.kind() == "function_definition";
        let callable = self.extractor.function_types().contains(&node.kind())
            || lua_function
            || matches!(
                node.kind(),
                "arrow_function" | "function_expression" | "lambda_literal" | "lambda_expression"
            );
        if depth > 0 && callable {
            return;
        }
        self.capture_fn_refs(node);
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            self.scan_fn_refs_skipping(child, depth + 1, walked);
        }
    }

    /// The scan with no executed roots to skip.
    pub fn scan_fn_refs(&mut self, node: Node, depth: usize) {
        self.scan_fn_refs_skipping(node, depth, None);
    }
}
