//! Bounded named call paths, runtime boundaries and source-derived branch labels.

mod build_flow_narrative;
mod build_polymorphic_boundaries;
mod collect_synth_links;
mod container_of;
mod member_declaration;
mod polymorphic_section;
mod polymorphic_section_due;
mod supertype_member_status;
mod synth_edge_note;

pub use build_flow_narrative::build_flow_narrative;
use build_polymorphic_boundaries::build_polymorphic_boundaries;
use collect_synth_links::collect_synth_links;
use container_of::container_of;
use member_declaration::MemberDeclaration;
use polymorphic_section::polymorphic_section;
use polymorphic_section_due::polymorphic_section_due;
use supertype_member_status::supertype_member_status;
use synth_edge_note::synth_edge_note;
