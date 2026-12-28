//! Bounded named call paths, runtime boundaries and source-derived branch labels.

mod branch_guard;
use branch_guard::BranchGuard;
mod branch_rules;
use branch_rules::BranchRules;
mod branch_rules_for;
use branch_rules_for::branch_rules_for;
mod branch_written_condition;
use branch_written_condition::branch_written_condition;
mod branch_condition_text;
#[cfg(test)]
mod branch_written_condition_tests;
use branch_condition_text::branch_condition_text;
mod branch_guard_label;
use branch_guard_label::branch_guard_label;
mod branch_always_exits;
use branch_always_exits::branch_always_exits;
mod branch_if_parts;
use branch_if_parts::branch_if_parts;
mod branch_early_guards;
use branch_early_guards::branch_early_guards;
mod branch_enclosing_guards;
use branch_enclosing_guards::branch_enclosing_guards;
mod branch_if_guards;
use branch_if_guards::branch_if_guards;
mod branch_boolean_guard;
use branch_boolean_guard::branch_boolean_guard;
mod branch_case_guard;
use branch_case_guard::branch_case_guard;
mod branch_guards_in_source;
pub(crate) use branch_guards_in_source::branch_guards_in_source;
mod flow_branch_label;
pub(crate) use flow_branch_label::flow_branch_label;
mod boundary_candidate;
pub(crate) use boundary_candidate::BoundaryCandidate;
mod boundary_shortlist;
pub(crate) use boundary_shortlist::BoundaryShortlist;
mod build_dynamic_boundaries;
pub(crate) use build_dynamic_boundaries::build_dynamic_boundaries;
mod build_flow_narrative;
pub(crate) use build_flow_narrative::build_flow_narrative;
mod build_polymorphic_boundaries;
pub(crate) use build_polymorphic_boundaries::build_polymorphic_boundaries;
mod collect_synth_links;
pub(crate) use collect_synth_links::collect_synth_links;
mod container_of;
pub(crate) use container_of::container_of;
mod explore_flow;
pub(crate) use explore_flow::ExploreFlow;
mod flow_edge_marks;
pub(crate) use flow_edge_marks::flow_edge_marks;
mod flow_step;
pub(crate) use flow_step::FlowStep;
mod longest_named_chain;
pub(crate) use longest_named_chain::longest_named_chain;
mod member_declaration;
pub(crate) use member_declaration::MemberDeclaration;
mod polymorphic_section;
pub(crate) use polymorphic_section::polymorphic_section;
mod polymorphic_section_due;
pub(crate) use polymorphic_section_due::polymorphic_section_due;
mod resolve_named_flow;
pub(crate) use resolve_named_flow::resolve_named_flow;
mod shortlist_boundary_candidates;
pub(crate) use shortlist_boundary_candidates::shortlist_boundary_candidates;
mod supertype_member_status;
pub(crate) use supertype_member_status::supertype_member_status;
mod synth_edge_note;
pub(crate) use synth_edge_note::synth_edge_note;
#[cfg(test)]
mod branch_always_exits_tests;
#[cfg(test)]
mod branch_boolean_guard_tests;
#[cfg(test)]
mod branch_case_guard_tests;
#[cfg(test)]
mod branch_condition_text_tests;
#[cfg(test)]
mod branch_early_guards_tests;
#[cfg(test)]
mod branch_enclosing_guards_tests;
#[cfg(test)]
mod branch_fixture_tests;
#[cfg(test)]
mod branch_guard_label_tests;
#[cfg(test)]
mod branch_guards_in_source_tests;
#[cfg(test)]
mod branch_if_guards_tests;
#[cfg(test)]
mod branch_if_parts_tests;
#[cfg(test)]
mod branch_rules_for_tests;
#[cfg(test)]
mod branch_rules_native_tests;
mod branch_rules_web;
#[cfg(test)]
mod branch_rules_web_tests;
#[cfg(test)]
mod build_dynamic_boundaries_tests;
#[cfg(test)]
mod build_flow_narrative_tests;
#[cfg(test)]
mod build_polymorphic_boundaries_tests;
mod cases;
#[cfg(test)]
mod collect_synth_links_tests;
#[cfg(test)]
mod container_of_tests;
#[cfg(test)]
mod flow_branch_label_integration_tests;
#[cfg(test)]
mod flow_branch_label_tests;
#[cfg(test)]
mod flow_edge_marks_tests;
#[cfg(test)]
mod focus_named_flow_tests;
#[cfg(test)]
mod longest_named_chain_tests;
#[cfg(test)]
mod polymorphic_section_due_tests;
#[cfg(test)]
mod polymorphic_section_tests;
#[cfg(test)]
mod resolve_named_flow_tests;
#[cfg(test)]
mod shortlist_boundary_candidates_tests;
#[cfg(test)]
mod supertype_member_status_tests;
#[cfg(test)]
mod synth_edge_note_tests;
pub(crate) use branch_rules_web::branch_rules_web;
mod branch_rules_native;
pub(crate) use branch_rules_native::branch_rules_native;
mod focus_named_flow;
pub(crate) use focus_named_flow::focus_named_flow;
