//! `JS_BUILT_INS`: the JS runtime globals a receiver can be constructed from.

/// The fork's `JS_BUILT_INS` (js-builtins.ts:2-8): runtime globals a receiver can be constructed from. The driver
/// also drops a bare use of one the calling file does not import (fork index.ts:3748-3753).
pub const JS_BUILT_INS: [&str; 30] = [
    "console", "window", "document", "global", "process", "Promise", "Array", "Object", "String", "Number",
    "Boolean", "Date", "Math", "JSON", "RegExp", "Error", "Map", "Set", "WeakMap", "WeakSet", "setTimeout",
    "setInterval", "clearTimeout", "clearInterval", "fetch", "require", "module", "exports", "__dirname",
    "__filename",
];
