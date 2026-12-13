//! The Options API reader: the fork's `vue-options-api.ts`, the functions a Vue component declares in the options
//! object it default-exports, found with a bracket- and string-aware scan of the script block.

mod is_function_value;
mod match_close;
mod member_end;
mod member_head;
mod member_key;
mod object_members;
mod options_member;
mod options_object_start;
mod raw_member;
mod skip_quoted;
mod vue_options_members;
pub(crate) use is_function_value::is_function_value;
pub(crate) use match_close::match_close;
pub(crate) use member_end::member_end;
pub(crate) use member_head::member_head;
pub(crate) use member_key::MemberKey;
pub(crate) use object_members::object_members;
pub(crate) use options_member::OptionsMember;
pub(crate) use options_object_start::options_object_start;
pub(crate) use raw_member::RawMember;
pub(crate) use skip_quoted::skip_quoted;
pub(crate) use vue_options_members::vue_options_members;
