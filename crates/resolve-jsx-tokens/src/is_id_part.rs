//! Whether a char can continue an identifier (4fdda779 jsx-code.ts:62).

use crate::is_id_start::is_id_start;

pub fn is_id_part(c: u32) -> bool {
    is_id_start(c) || (48..=57).contains(&c)
}
