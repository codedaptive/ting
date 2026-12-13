use super::GlobEvent;
use super::GlobSearch;
use super::GlobStep;

pub(super) fn step_glob_repeat<'a>(
    search: &mut GlobSearch<'a>,
    step: GlobStep<'a>,
) -> GlobEvent<'a> {
    match step {
        GlobStep::Repeat {
            body,
            arena,
            backwards,
            minimum,
            once,
            slots,
        } => {
            if minimum == 0 {
                search.choices.push(search.branch.clone());
            }
            // RepeatMatcher resets every capture enclosed by the quantified atom before each iteration.
            for slot in slots.iter() {
                search.branch.state.captures[*slot] = None;
            }
            search.branch.todo.push(GlobStep::After {
                body,
                arena,
                backwards,
                minimum,
                once,
                slots,
                start: search.branch.state.position,
            });
            search
                .branch
                .todo
                .push(GlobStep::Node(body, arena, backwards));
        }
        GlobStep::After {
            body,
            arena,
            backwards,
            minimum,
            once,
            start,
            slots,
        } => {
            if search.branch.state.position == start {
                return if minimum == 0 {
                    GlobEvent::Rejected
                } else {
                    GlobEvent::Continue
                };
            }
            if !once {
                search.branch.todo.push(GlobStep::Repeat {
                    body,
                    arena,
                    backwards,
                    minimum: 0,
                    once,
                    slots,
                });
            }
        }
        _ => return GlobEvent::Rejected,
    }
    GlobEvent::Continue
}
