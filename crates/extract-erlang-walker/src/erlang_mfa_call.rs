//! The first adjacent static module/function pair is the spawn/apply target, even in node/time-prefixed variants.

use super::{atom_text, named_arg_count};
use ::extract_base::tree_sitter::ExtractorContext;
use ::shared::EdgeKind;
use ::tree_sitter::Node;

pub(crate) fn erlang_mfa_call(node: Node, function: &str, module: Option<&str>, ctx: &mut ExtractorContext) {
    let family = module.map_or_else(|| function.to_string(), |m| format!("{m}:{function}"));
    if ![
        "spawn",
        "spawn_link",
        "spawn_monitor",
        "spawn_opt",
        "apply",
        "erlang:spawn",
        "erlang:spawn_link",
        "erlang:spawn_monitor",
        "erlang:spawn_opt",
        "erlang:apply",
        "proc_lib:spawn",
        "proc_lib:spawn_link",
        "proc_lib:spawn_opt",
        "proc_lib:start",
        "proc_lib:start_link",
        "timer:apply_after",
        "timer:apply_interval",
        "rpc:call",
        "rpc:cast",
        "rpc:async_call",
        "erpc:call",
        "erpc:cast",
    ]
    .contains(&family.as_str())
    {
        return;
    }
    let Some(args) = node.child_by_field_name("args") else {
        return;
    };
    let mut cursor = args.walk();
    let args: Vec<_> = args.named_children(&mut cursor).collect();
    for (index, pair) in args.windows(2).enumerate() {
        let (module, function) = (pair[0], pair[1]);
        if function.kind() != "atom" {
            continue;
        }
        let local = module.kind() == "macro_call_expr"
            && module.child_by_field_name("name").is_some_and(|n| ctx.walk_source().node_text(n) == "MODULE");
        if module.kind() != "atom" && !local {
            continue;
        }
        let function_name = atom_text(function, &ctx.walk_source());
        let mut name =
            if local { function_name } else { format!("{}::{function_name}", atom_text(module, &ctx.walk_source())) };
        if let Some(list) = args.get(index + 2).filter(|n| n.kind() == "list") {
            name.push_str(&format!("/{}", named_arg_count(Some(*list))));
        }
        ctx.add_ref(name, EdgeKind::Calls, function);
        break;
    }
}
