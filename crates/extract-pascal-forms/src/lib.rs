//! Delphi form files (`.dfm`, `.fmx`): the fork's hand-written `DfmExtractor` and the path test that routes to it.

mod dfm_component;
mod dfm_event;
mod dfm_object;
mod extract_dfm;
mod is_dfm_end;
mod is_form_path;
mod multi_line_close;
mod space_end;
use dfm_component::dfm_component;
use dfm_event::dfm_event;
use dfm_object::dfm_object;
use is_dfm_end::is_dfm_end;
use multi_line_close::multi_line_close;
use space_end::space_end;

pub use extract_dfm::extract_dfm;
pub use is_form_path::is_form_path;
