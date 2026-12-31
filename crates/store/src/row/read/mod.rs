//! Reading one column with the fork's conventions (`src/db/queries.ts`, its `rowTo*` functions), one function per
//! file. Shared by the `*_from_row` functions.

mod coordinate;
mod flag;
mod integer;
mod json;
mod optional_integer;
mod optional_parsed;
mod optional_text;
mod parsed;
mod required;
mod text;
pub(in crate::row) use coordinate::coordinate;
pub(in crate::row) use flag::flag;
pub(crate) use integer::integer;
pub(in crate::row) use json::json;
pub(in crate::row) use optional_integer::optional_integer;
pub(in crate::row) use optional_parsed::optional_parsed;
pub(crate) use optional_text::optional_text;
pub(in crate::row) use parsed::parsed;
pub(crate) use text::text;
#[cfg(test)]
mod coordinate_tests;
#[cfg(test)]
mod flag_tests;
#[cfg(test)]
mod integer_tests;
#[cfg(test)]
mod json_tests;
#[cfg(test)]
mod optional_integer_tests;
#[cfg(test)]
mod optional_parsed_tests;
#[cfg(test)]
mod optional_text_tests;
#[cfg(test)]
mod parsed_tests;
#[cfg(test)]
mod required_tests;
#[cfg(test)]
mod text_tests;
