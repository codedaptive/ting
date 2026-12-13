//! `VueTemplateCall`: the fork's `VueTemplateCall` (`src/extraction/vue-template-calls.ts`).

/// One call written in a Vue component's `<template>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VueTemplateCall {
    /// The callee as a script-side call names it: `useBar`, `store.fetchUsers`.
    pub name: String,
    /// The offset of the callee's first character in the component file, in UTF-16 units.
    pub offset: usize,
}
