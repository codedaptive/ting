use super::step_glob;
use super::GlobBranch;
use super::GlobEvent;
use super::GlobNode;
use super::GlobSearch;
use super::GlobState;
use super::GlobStep;

/// Depth-first backtracking preserves JS branch/quantifier priority and makes successful lookarounds atomic.
pub(in super::super) fn run_glob(
    node: &GlobNode,
    path: &[u16],
    state: GlobState,
) -> Vec<GlobState> {
    let mut searches = vec![GlobSearch {
        branch: GlobBranch {
            state,
            todo: vec![GlobStep::Node(node, &[], false)],
        },
        choices: Vec::new(),
        assertion: None,
        failed: false,
    }];
    loop {
        let Some(search) = searches.last_mut() else {
            return Vec::new();
        };
        match step_glob(search, path) {
            GlobEvent::Continue => {}
            GlobEvent::Assert(branch, positive) => searches.push(GlobSearch {
                branch,
                choices: Vec::new(),
                assertion: Some(positive),
                failed: false,
            }),
            event => {
                let accepted = matches!(event, GlobEvent::Accepted);
                if !accepted {
                    if let Some(branch) = search.choices.pop() {
                        search.branch = branch;
                        search.failed = false;
                        continue;
                    }
                }
                let Some(finished) = searches.pop() else {
                    return Vec::new();
                };
                let Some(positive) = finished.assertion else {
                    return if accepted {
                        vec![finished.branch.state]
                    } else {
                        Vec::new()
                    };
                };
                if let Some(parent) = searches.last_mut() {
                    parent.failed = accepted != positive;
                    if accepted && positive {
                        parent.branch.state.captures = finished.branch.state.captures;
                    }
                }
            }
        }
    }
}
