//! `ObjcShape`: how a bare Objective-C name is written at its site.

/// How a bare Objective-C name is written where it is used (fork `objcCallShape`'s answer).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjcShape {
    /// C call syntax, `completionBlock()`: a function, a block or a function pointer, never a method.
    CCall,
    /// A message to `self` or `[self class]`, whose receiver the extractor drops.
    SelfSend,
    /// A message to `super`.
    SuperSend,
}
