//! Query-time dynamic dispatch detection; no graph mutation or persistence.

mod boundary_comment_lang;
mod boundary_form;
mod boundary_forms;
mod boundary_match;
mod boundary_snippet;
mod derive_boundary_key;
mod is_runtime_import_argument;
mod match_balanced_paren;
mod max_matches_per_body;
mod record_boundary;
mod scan_dynamic_dispatch;
mod scan_python_getattr;
mod single_string_literal;

use boundary_comment_lang::boundary_comment_lang;
use boundary_form::BoundaryForm;
use boundary_forms::BOUNDARY_FORMS;
pub use boundary_match::BoundaryMatch;
use boundary_snippet::boundary_snippet;
use derive_boundary_key::derive_boundary_key;
use is_runtime_import_argument::is_runtime_import_argument;
use match_balanced_paren::match_balanced_paren;
use max_matches_per_body::MAX_MATCHES_PER_BODY;
use record_boundary::record_boundary;
pub use scan_dynamic_dispatch::scan_dynamic_dispatch;
use scan_python_getattr::scan_python_getattr;
use single_string_literal::single_string_literal;
