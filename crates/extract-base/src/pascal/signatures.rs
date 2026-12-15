use extract_base_context::Walker as _;
use crate::pascal::{declare_pascal_local, pascal_local_type, named_child_of_kind, pascal_scope_at, pascal_type_name};
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use crate::positions::WalkSource;
use std::collections::HashMap;

/// The hooks' signature of `header`, read from the source as written when the extractor asks for it (the
/// pre-parse may have blanked text the signature shows), else from the parsed source.
pub(crate) fn pascal_signature(ctx: &NativeWalker, header: Node) -> Option<String> {
    let text = if ctx.extractor.options().signature_as_written {
        ctx.source_as_written
    } else {
        ctx.source
    };
    // As-written text, sliced at parsed-text UTF-8 offsets: right where pre_parse keeps UTF-8 lengths.
    ctx.extractor
        .metadata()
        .signature(header, &WalkSource { text, layer: ctx.layer })
}

/// The names a routine (a `defProc`) or an anonymous method (a `lambda`) declares, lowercased, each with the class
/// or record type it is declared with: `result`, the parameters, and (without `header_only`) its `var` and
/// `const` sections. A nested routine's name is not among them: it is a routine to call.
pub(crate) fn pascal_routine_locals(ctx: &NativeWalker, routine: Node, header_only: bool) -> HashMap<String, Option<String>> {
    let header = if routine.kind() == "lambda" {
        Some(routine)
    } else {
        named_child_of_kind(routine, "declProc")
    };
    let mut names = HashMap::new();
    names.insert(
        "result".to_string(),
        pascal_type_name(ctx, header.and_then(|h| named_child_of_kind(h, "typeref"))),
    );
    if let Some(args) = header.and_then(|h| named_child_of_kind(h, "declArgs")) {
        let mut cursor = args.walk();
        for arg in args.named_children(&mut cursor).filter(|arg| arg.kind() == "declArg") {
            declare_pascal_local(ctx, &mut names, arg);
        }
    }
    if header_only {
        return names;
    }
    let mut cursor = routine.walk();
    for section in routine.named_children(&mut cursor) {
        if matches!(section.kind(), "declVars" | "declConsts") {
            let mut inner = section.walk();
            for decl in section.named_children(&mut inner) {
                declare_pascal_local(ctx, &mut names, decl);
            }
        }
    }
    names
}

/// A bare name the code assigns to (`Run := 0`) or passes first to `Inc`/`Dec` (any case) is a variable, a field
/// or a property wherever the same class's code reads it: it joins `assigned` under the routine's class (`""`:
/// none). Not learned: a name the routine declares, the function's own name (its result, in the old style), and
/// any name in a `with` body, which the `with` object may hold.
pub(crate) fn learn_pascal_variable(ctx: &mut NativeWalker, node: Node) {
    if ctx.pascal.with_depth > 0 {
        return;
    }
    let target = match node.kind() {
        "assignment" => node.named_child(0),
        "exprCall" => node
            .named_child(0)
            .filter(|callee| callee.kind() == "identifier" && is_inc_or_dec(ctx.walk_source().node_text(*callee)))
            .and_then(|_| named_child_of_kind(node, "exprArgs"))
            .and_then(|args| args.named_child(0)),
        _ => None,
    };
    let Some(target) = target.filter(|target| target.kind() == "identifier") else {
        return;
    };
    let Some(scope) = pascal_scope_at(ctx, target) else {
        return;
    };
    let name = ctx.walk_source().node_text(target).to_lowercase();
    if scope.routine.as_deref() == Some(name.as_str()) || pascal_local_type(ctx, &name, scope.text).is_some() {
        return;
    }
    ctx.pascal
        .assigned
        .entry(scope.class_qn.unwrap_or_default())
        .or_default()
        .insert(name);
}

/// `/^(?:inc|dec)$/i`.
fn is_inc_or_dec(name: &str) -> bool {
    name.eq_ignore_ascii_case("inc") || name.eq_ignore_ascii_case("dec")
}
