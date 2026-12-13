//! Distinguish untracked from the first call of a tracked project.
use crate::{explore_project_key, ExploreProjectState, ExploreSessionView};
pub fn view_for_project(view: Option<&ExploreSessionView>, root: &str) -> Option<ExploreProjectState> {
    let view = view?;
    let key = explore_project_key(root)?;
    Some(
        view.projects
            .iter()
            .find(|p| explore_project_key(&p.project_root).as_ref() == Some(&key))
            .cloned()
            .unwrap_or_else(|| ExploreProjectState {
                project_root: root.into(),
                call_count: 0,
                response_bytes: 0,
                calls: Vec::new(),
            }),
    )
}
