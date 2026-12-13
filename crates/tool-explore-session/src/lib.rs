//! Keep bounded source history for each project in a session.

mod coalesce_ranges;
mod explore_call_record;
mod explore_emission;
mod explore_file_emission;
mod explore_line_range;
mod explore_project_key;
mod explore_project_state;
mod explore_session_limits;
mod explore_session_state;
mod explore_session_state_call_count;
mod explore_session_state_clear;
mod explore_session_state_for_project;
mod explore_session_state_record;
mod explore_session_state_snapshot;
mod explore_session_state_view;
mod explore_session_view;
mod ranges_cover;
mod view_for_project;

pub use coalesce_ranges::coalesce_ranges;
pub use explore_call_record::ExploreCallRecord;
pub use explore_emission::ExploreEmission;
pub use explore_file_emission::ExploreFileEmission;
pub use explore_line_range::ExploreLineRange;
pub use explore_project_key::explore_project_key;
pub use explore_project_state::ExploreProjectState;
pub use explore_session_limits::EXPLORE_SESSION_LIMITS;
pub use explore_session_state::ExploreSessionState;
pub use explore_session_view::ExploreSessionView;
pub use ranges_cover::ranges_cover;
pub use view_for_project::view_for_project;
