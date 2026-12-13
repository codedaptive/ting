use super::step_glob_node;
use super::step_glob_repeat;
use super::GlobEvent;
use super::GlobSearch;
use super::GlobStep;

pub(super) fn step_glob<'a>(search: &mut GlobSearch<'a>, path: &[u16]) -> GlobEvent<'a> {
    if search.failed {
        return GlobEvent::Rejected;
    }
    let Some(step) = search.branch.todo.pop() else {
        return GlobEvent::Accepted;
    };
    match step {
        GlobStep::Node(node, arena, backwards) => {
            step_glob_node(search, node, arena, backwards, path)
        }
        GlobStep::Save(slot, start) => {
            let end = search.branch.state.position;
            search.branch.state.captures[slot] = Some((start.min(end), start.max(end)));
            GlobEvent::Continue
        }
        step => step_glob_repeat(search, step),
    }
}
