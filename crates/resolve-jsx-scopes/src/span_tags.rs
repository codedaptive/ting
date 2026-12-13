//! `SpanTags`: what a parent's span holds (4fdda779 callback-synthesizer.ts:2299-2305).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

/// Each tag's name with the line of its first tag (0 while only type argument or parameter lists name it,
/// `opens_tag`), in the order the span first names them; the names it also writes outside a tag (`written_bare`);
/// its code; and, filled as asked, whether that code destructures a name by a line (`destructured_by`).
pub struct SpanTags {
    pub tags: Vec<(String, u32)>,
    pub bare: HashSet<String>,
    pub src: String,
    pub destructured: RefCell<HashMap<(usize, String), bool>>,
}
