//! `swift_group`: a Swift type's same-name group of proven-equal type path (fork orphans.ts `group`, `typeKey`).

use super::file_text::file_parse;
use super::run_state::RunState;
use tool_orphans_model::OrphanNode;

/// The type nodes whose uses and conformances count as `t`'s. Only Swift groups: the same-named type nodes (a
/// declaration and its extensions are nodes of their own) whose full type path, read from the Swift parse, equals
/// `t`'s. A node whose path cannot be proven joins nothing and keeps only itself; a type of any other language is
/// alone. The group always holds `t`.
pub(super) fn swift_group(st: &mut RunState<'_>, t: &OrphanNode) -> Vec<OrphanNode> {
    if t.language != "swift" {
        return vec![t.clone()];
    }
    let Some(key) = type_key(st, t) else {
        return vec![t.clone()];
    };
    let all = st.groups.get(&(t.language.clone(), t.name.clone())).cloned().unwrap_or_default();
    let mut group: Vec<OrphanNode> = all.into_iter().filter(|x| type_key(st, x).as_deref() == Some(key.as_str())).collect();
    if !group.iter().any(|x| x.id == t.id) {
        group.insert(0, t.clone());
    }
    group
}

/// A Swift type node's full type path, from the declaration at its position in its file's parse, whatever the
/// node's kind; `None` when there is no parse or no declaration with a type path there. Cached by id.
fn type_key(st: &mut RunState<'_>, t: &OrphanNode) -> Option<String> {
    if let Some(key) = st.type_keys.get(&t.id) {
        return key.clone();
    }
    let key = t.start_line.checked_sub(1).and_then(|row| {
        let parse = file_parse(st, "swift", &t.path)?;
        let decls = parse.decls_at(row, Some(t.start_column), &t.name);
        decls.into_iter().find_map(|d| d.type_path.clone())
    });
    st.type_keys.insert(t.id.clone(), key.clone());
    key
}
