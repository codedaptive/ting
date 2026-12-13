//! `MacroDirectiveEvent`: one preprocessor directive of a file, as the walk reads it.

/// A directive's syntax, never its conditional truth (fork `FileEvent`, cpp-macro-visibility.ts:32-36). Lines are the
/// file's own, 1-based.
pub(crate) enum MacroDirectiveEvent {
    /// `#define` (`defining`) or `#undef` of `name`; `value` is the text after `name` and its `(`, if any;
    /// `wraps_itself` is a function-like body that calls `name`.
    Definition {
        defining: bool,
        name: String,
        line: u32,
        function_like: bool,
        value: String,
        wraps_itself: bool,
    },
    /// `#include "spec"` (`quoted`) or `#include <spec>`.
    Include { quoted: bool, spec: String, line: u32 },
    /// `#if`, `#ifdef`, `#ifndef`, `#elif`, `#else` or `#endif` (`op`) with the text after it; `guard` is the
    /// include-guard idiom (`guards_itself`).
    Branch {
        op: String,
        expression: String,
        guard: bool,
        line: u32,
    },
    /// `#pragma once`.
    Once { line: u32 },
}
