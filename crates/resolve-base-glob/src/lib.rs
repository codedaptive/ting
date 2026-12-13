//! Cargo workspace glob matching follows picomatch 4.0.7's dot:false tokenizer and its non-unicode JS regex output.
//! UTF-16 expressions are deferred into an arena and evaluated with explicit backtracking/capture continuations.
//! Only the UTF-16 length limit and inputs for which picomatch throws return errors; invalid regex output never matches
//! except through picomatch's exact-string shortcut. This module does not provide picomatch's other option surfaces.

mod glob_group_prefix;
mod parse_glob_class_unit;
mod read_glob_class;
use glob_group_prefix::GlobGroupPrefix;
use parse_glob_class_unit::parse_glob_class_unit;
use read_glob_class::read_glob_class;
mod glob_parse;
mod parse_glob_segment;
use glob_parse::defer_glob;
use glob_parse::GlobParse;
use parse_glob_class_unit::legacy_glob_octal;
use parse_glob_segment::parse_glob_segment;
use parse_glob_class_unit::regex_glob_class;
mod cargo_glob;
mod fast_glob;
use fast_glob::fast_glob;
use fast_glob::token_fastpath;
mod parse_glob_atom;
mod parse_glob_brace;
mod parse_glob_class;
mod parse_glob_escape;
mod parse_glob_group;
mod parse_glob_star;
mod rewrite_repeated_extglob;
mod validate_glob;

use glob_group_prefix::balanced_end;
pub use cargo_glob::CargoGlob;
pub use cargo_glob::CargoGlobError;
use parse_glob_star::parse_glob;
use parse_glob_atom::parse_glob_atom;
use parse_glob_brace::parse_glob_brace;
use parse_glob_class::parse_glob_class;
use parse_glob_escape::parse_glob_escape;
use parse_glob_group::parse_glob_group;
use parse_glob_star::parse_glob_star;
use parse_glob_class_unit::posix_ranges;
use rewrite_repeated_extglob::rewrite_repeated_extglob;
use read_glob_class::split_glob;
use validate_glob::validate_glob;

use resolve_base_glob_vm::{evaluate_glob, GlobNode, GlobState};
