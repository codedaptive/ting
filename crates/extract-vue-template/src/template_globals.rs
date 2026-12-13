//! `TEMPLATE_GLOBALS`: the fork's `TEMPLATE_GLOBALS` (`src/extraction/vue-template-calls.ts`).

/// The globals a Vue template can reach: Vue's own allow-list (`isGloballyAllowed` in `@vue/shared`). Every other
/// name in a template is the component's: a script binding, a prop, an auto-import.
pub(crate) const TEMPLATE_GLOBALS: [&str; 27] = [
    "Infinity",
    "undefined",
    "NaN",
    "isFinite",
    "isNaN",
    "parseFloat",
    "parseInt",
    "decodeURI",
    "decodeURIComponent",
    "encodeURI",
    "encodeURIComponent",
    "Math",
    "Number",
    "Date",
    "Array",
    "Object",
    "Boolean",
    "String",
    "RegExp",
    "Map",
    "Set",
    "JSON",
    "Intl",
    "BigInt",
    "console",
    "Error",
    "Symbol",
];
