//! Objective-C's `preParse` (`languages/objc.ts`), built from two of the passes C and C++ share.

mod pre_parse_objc;
pub use pre_parse_objc::pre_parse_objc;
