//! The declaration addresses a dotted Terraform expression names, from its head and its attribute segments.

/// `var.X`, `local.K`, `module.M` (plus `module.M:output.O` for a second segment and `module.M:remote-output.X`
/// for `module.M.outputs.X`), `data.T.N`, and `T.N` for any other head (a managed resource). A head without the
/// segments its address needs names nothing: a bare identifier is a function, iterator or template parameter.
///
/// The `:`-scoped spellings are for the fork's Terraform framework resolver, which bridges them across the module
/// boundary to the `output` node in the module's source directory, or to the remote-state component's own `output`
/// when that target is provably unique. Tessera does not have that resolver yet, so here they stay unresolved; a
/// plain qualified name instead would bind to a same-named symbol in an unrelated module.
pub(crate) fn qualify_reference(head: &str, attrs: &[String]) -> Vec<String> {
    let (first, second) = (attrs.first(), attrs.get(1));
    match (head, first) {
        (_, None) => Vec::new(),
        ("var", Some(x)) => vec![format!("var.{x}")],
        ("local", Some(k)) => vec![format!("local.{k}")],
        ("module", Some(m)) => {
            let mut refs = vec![format!("module.{m}")];
            if let Some(output) = second {
                refs.push(format!("module.{m}:output.{output}"));
            }
            if let (Some("outputs"), Some(x)) = (second.map(String::as_str), attrs.get(2)) {
                refs.push(format!("module.{m}:remote-output.{x}"));
            }
            refs
        }
        ("data", Some(t)) => second.map(|n| vec![format!("data.{t}.{n}")]).unwrap_or_default(),
        (_, Some(name)) => vec![format!("{head}.{name}")],
    }
}
