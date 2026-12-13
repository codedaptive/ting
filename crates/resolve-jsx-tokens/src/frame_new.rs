//! A new frame with no braces open (4fdda779 jsx-code.ts:141, 183, 210, 231, 300: `{ mode, braces: 0, name }`).

use crate::frame::Frame;
use crate::mode::Mode;

impl Frame {
    pub fn new(mode: Mode, name: (usize, usize)) -> Self {
        Frame {
            mode,
            braces: 0,
            name,
        }
    }
}
