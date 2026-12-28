//! Ranked source reservations, whole-line rendering and conservative delivery proof.

mod adaptive;
mod adaptive_decision;
pub(crate) use adaptive_decision::AdaptiveDecision;
mod adaptive_source;
pub(crate) use adaptive_source::AdaptiveSource;
mod assemble_cluster_parts;
pub(crate) use assemble_cluster_parts::assemble_cluster_parts;
mod bare_section_text;
pub(crate) use bare_section_text::bare_section_text;
mod body_focus_lines;
pub(crate) use body_focus_lines::body_focus_lines;
mod build_adaptive_section;
pub(crate) use build_adaptive_section::build_adaptive_section;
mod build_adaptive_source;
pub(crate) use build_adaptive_source::build_adaptive_source;
mod build_cluster_plan;
pub(crate) use build_cluster_plan::build_cluster_plan;
mod build_cluster_section;
pub(crate) use build_cluster_section::build_cluster_section;
mod build_whole_source;
pub(crate) use build_whole_source::build_whole_source;
mod built_source;
pub(crate) use built_source::BuiltSource;
mod cluster_focus_lines;
pub(crate) use cluster_focus_lines::cluster_focus_lines;
mod cluster_plan;
pub(crate) use cluster_plan::ClusterPlan;
mod cluster_ranges;
pub(crate) use cluster_ranges::cluster_ranges;
mod cluster_render;
pub(crate) use cluster_render::ClusterRender;
mod dedupe_source_parts;
pub(crate) use dedupe_source_parts::dedupe_source_parts;
mod exact_importance;
pub(crate) use exact_importance::EXACT_IMPORTANCE;
mod explore_answer;
pub use explore_answer::ExploreAnswer;
mod explore_cluster;
pub(crate) use explore_cluster::ExploreCluster;
mod explore_range;
pub(crate) use explore_range::ExploreRange;
mod file_section;
pub(crate) use file_section::FileSection;
mod file_snapshot;
pub(crate) use file_snapshot::FileSnapshot;
mod finish_file_section;
pub(crate) use finish_file_section::finish_file_section;
mod note_cut_bodies;
pub(crate) use note_cut_bodies::note_cut_bodies;
mod parts_of_members;
pub(crate) use parts_of_members::parts_of_members;
mod plan_file_ranges;
pub(crate) use plan_file_ranges::plan_file_ranges;
mod prepare_file_section;
pub(crate) use prepare_file_section::prepare_file_section;
mod read_explore_file;
pub(crate) use read_explore_file::read_explore_file;
mod render_cluster;
pub(crate) use render_cluster::render_cluster;
mod render_context;
pub(crate) use render_context::RenderContext;
mod render_explore_files;
pub(crate) use render_explore_files::render_explore_files;
mod render_ledger;
pub(crate) use render_ledger::RenderLedger;
mod rendered_members_cost;
pub(crate) use rendered_members_cost::rendered_members_cost;
mod restore_suppressed_source;
pub(crate) use restore_suppressed_source::restore_suppressed_source;
mod section_ranges_of;
pub(crate) use section_ranges_of::section_ranges_of;
mod section_text;
pub(crate) use section_text::section_text;
mod select_source_clusters;
pub(crate) use select_source_clusters::select_source_clusters;
mod shrink_cluster;
pub(crate) use shrink_cluster::shrink_cluster;
mod spine_window_of;
pub(crate) use spine_window_of::spine_window_of;
mod wanted_from_nodes;
pub(crate) use wanted_from_nodes::wanted_from_nodes;
#[cfg(test)]
mod adaptive_signature_offsets_tests;
#[cfg(test)]
mod assemble_cluster_parts_tests;
#[cfg(test)]
mod bare_section_text_tests;
#[cfg(test)]
mod body_focus_lines_tests;
#[cfg(test)]
mod build_adaptive_section_tests;
#[cfg(test)]
mod build_adaptive_source_tests;
#[cfg(test)]
mod build_cluster_plan_tests;
#[cfg(test)]
mod build_cluster_section_tests;
#[cfg(test)]
mod build_whole_source_tests;
#[cfg(test)]
mod cluster_focus_lines_tests;
#[cfg(test)]
mod cluster_ranges_tests;
#[cfg(test)]
mod dedupe_source_parts_tests;
#[cfg(test)]
pub(crate) mod explore_render_fixture_tests;
#[cfg(test)]
mod finish_file_section_tests;
#[cfg(test)]
mod note_cut_bodies_tests;
#[cfg(test)]
mod parts_of_members_tests;
mod plan_explore_edge_ranges;
#[cfg(test)]
mod plan_explore_edge_ranges_tests;
#[cfg(test)]
mod plan_file_ranges_tests;
#[cfg(test)]
mod prepare_file_section_tests;
#[cfg(test)]
mod read_explore_file_tests;
#[cfg(test)]
mod read_explore_file_integration_tests;
#[cfg(test)]
mod prepare_file_section_integration_tests;
#[cfg(test)]
mod render_cluster_tests;
#[cfg(test)]
mod render_explore_files_tests;
#[cfg(test)]
mod rendered_members_cost_tests;
#[cfg(test)]
mod restore_suppressed_source_tests;
#[cfg(test)]
mod section_ranges_of_tests;
#[cfg(test)]
mod section_text_tests;
#[cfg(test)]
mod select_source_clusters_tests;
#[cfg(test)]
mod shrink_cluster_tests;
#[cfg(test)]
mod source_decode_tests;
#[cfg(test)]
mod spine_window_of_tests;
#[cfg(test)]
mod wanted_from_nodes_tests;
pub(crate) use plan_explore_edge_ranges::plan_explore_edge_ranges;
mod budget;
pub(crate) use budget::*;
