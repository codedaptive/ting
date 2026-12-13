//! `ObjectEntries`: what `object_entries` answers, the fork's `{ props, spreads }` (4fdda779
//! frameworks/react.ts:1918). Named `object_entries_type.rs` because `object_entries.rs` holds the function of the
//! same name.

use std::collections::HashMap;

/// Each property name to its value's text (shorthand `a` to `a`, a method `a() {…}` to `function () {…}`), and the
/// spreads' texts, in order.
#[derive(Default)]
pub struct ObjectEntries {
    pub props: HashMap<String, String>,
    pub spreads: Vec<String>,
}
