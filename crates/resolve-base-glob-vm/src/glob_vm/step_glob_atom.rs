use super::backward_glob_leaf;
use super::evaluate_glob_leaf;
use super::GlobBranch;
use super::GlobEvent;
use super::GlobNode;
use super::GlobSearch;
use super::GlobState;
use super::GlobStep;

pub(super) fn step_glob_atom<'a>(
    search: &mut GlobSearch<'a>,
    node: &'a GlobNode,
    arena: &'a [GlobNode],
    backwards: bool,
    path: &[u16],
) -> GlobEvent<'a> {
    match node {
        GlobNode::Capture { body, slot } | GlobNode::NamedCapture { body, slot, .. } => {
            search
                .branch
                .todo
                .push(GlobStep::Save(*slot, search.branch.state.position));
            search
                .branch
                .todo
                .push(GlobStep::Node(body, arena, backwards));
        }
        GlobNode::Backref(slot) => {
            return backreference(&mut search.branch.state, Some(*slot), backwards, path)
        }
        GlobNode::NamedBackrefs(slots) => {
            let slot = slots
                .iter()
                .copied()
                .find(|slot| search.branch.state.captures[*slot].is_some());
            return backreference(&mut search.branch.state, slot, backwards, path);
        }
        GlobNode::Look { body, positive } | GlobNode::LookBehind { body, positive } => {
            return GlobEvent::Assert(
                GlobBranch {
                    state: search.branch.state.clone(),
                    todo: vec![GlobStep::Node(
                        body,
                        arena,
                        matches!(node, GlobNode::LookBehind { .. }),
                    )],
                },
                *positive,
            );
        }
        _ => {
            let states = if backwards {
                backward_glob_leaf(node, path, search.branch.state.clone())
            } else {
                evaluate_glob_leaf(node, path, search.branch.state.clone())
            };
            return choose(search, states);
        }
    }
    GlobEvent::Continue
}

fn backreference<'a>(
    state: &mut GlobState,
    slot: Option<usize>,
    backwards: bool,
    path: &[u16],
) -> GlobEvent<'a> {
    let Some((start, end)) = slot.and_then(|slot| state.captures[slot]) else {
        return GlobEvent::Continue;
    };
    let length = end - start;
    let begin = if backwards {
        state.position.checked_sub(length)
    } else {
        Some(state.position)
    };
    let Some(begin) =
        begin.filter(|begin| path.get(*begin..begin + length) == path.get(start..end))
    else {
        return GlobEvent::Rejected;
    };
    state.position = if backwards { begin } else { begin + length };
    GlobEvent::Continue
}

fn choose<'a>(search: &mut GlobSearch<'a>, states: Vec<GlobState>) -> GlobEvent<'a> {
    let mut states = states.into_iter();
    let Some(first) = states.next() else {
        return GlobEvent::Rejected;
    };
    for state in states.rev() {
        search.choices.push(GlobBranch {
            state,
            todo: search.branch.todo.clone(),
        });
    }
    search.branch.state = first;
    GlobEvent::Continue
}
