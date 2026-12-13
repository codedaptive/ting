//! `vue_template_calls`: the fork's `vueTemplateCalls` (`src/extraction/vue-template-calls.ts`).

use ::source_files::js::js_view;
use super::{mask_sfc, root_template, scan_markup, VueTemplateCall};

/// Every call in the Vue component `source`'s root `<template>` (UTF-16), in source order, without a compiler.
/// `<script>` and `<style>` elements with a body and HTML comments are blanked (offsets kept); self-closing
/// elements' attributes are markup. `scan_markup` scans the expressions Vue compiles. None without a root template
/// or with a non-HTML one. Ties in offset keep the order they were found in.
pub fn vue_template_calls(source: &[u16]) -> Vec<VueTemplateCall> {
    let masked = mask_sfc(source);
    let view = js_view(&masked);
    let Some(root) = root_template(&view) else { return Vec::new() };
    let mut calls = Vec::new();
    scan_markup(&masked, &view, root, &mut calls);
    calls.sort_by_key(|c| c.offset);
    calls
}
