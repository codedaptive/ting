//! Choose bodies and signatures for a file that cannot fit in full.

mod adaptive_bodies;
mod adaptive_body;
mod adaptive_body_priority;
mod adaptive_decision;
mod adaptive_eligible;
mod adaptive_roles;
mod adaptive_signature;
mod adaptive_signature_line;
mod adaptive_source;
mod build_adaptive_section;
mod build_adaptive_source;
mod collect_adaptive_roles;
mod emit_adaptive_source;
mod is_adaptive_callable;
mod is_oversize_spine_file;
mod rank_adaptive_bodies;
mod select_adaptive_bodies;

use adaptive_bodies::AdaptiveBodies;
use adaptive_body::AdaptiveBody;
use adaptive_body_priority::adaptive_body_priority;
pub use adaptive_decision::AdaptiveDecision;
use adaptive_eligible::adaptive_eligible;
use adaptive_roles::AdaptiveRoles;
use adaptive_signature::adaptive_signature;
use adaptive_signature_line::adaptive_signature_line;
use adaptive_source::AdaptiveSource;
pub use build_adaptive_section::build_adaptive_section;
use build_adaptive_source::build_adaptive_source;
use collect_adaptive_roles::collect_adaptive_roles;
use emit_adaptive_source::emit_adaptive_source;
use is_adaptive_callable::is_adaptive_callable;
use is_oversize_spine_file::is_oversize_spine_file;
use rank_adaptive_bodies::rank_adaptive_bodies;
use select_adaptive_bodies::select_adaptive_bodies;
