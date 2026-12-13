//! `JS_BUILTIN_METHODS`: JS method names a call needs receiver evidence for before it may bind a project method.

/// The fork's `JS_BUILTIN_METHODS` (js-builtins.ts:23-46): the Array, collection, String, Promise, Function, event
/// emitter, iterator and fetch body methods. `list.map()` or `cache.get()` on an untyped receiver is the runtime's, so
/// a receiver-name guess (`receiver_name_guesses`, name-matcher.ts:25183-25189) takes none of them.
pub const JS_BUILTIN_METHODS: &[&str] = &[
    "at", "concat", "copyWithin", "entries", "every", "fill", "filter", "find", "findIndex", "findLast",
    "findLastIndex", "flat", "flatMap", "forEach", "includes", "indexOf", "join", "keys", "lastIndexOf", "map", "pop",
    "push", "reduce", "reduceRight", "reverse", "shift", "slice", "some", "sort", "splice", "toReversed", "toSorted",
    "toSpliced", "unshift", "values", "with", "subarray", "get", "set", "has", "add", "delete", "clear", "charAt",
    "charCodeAt", "codePointAt", "endsWith", "localeCompare", "match", "matchAll", "normalize", "padEnd", "padStart",
    "repeat", "replace", "replaceAll", "search", "split", "startsWith", "substring", "substr", "toLowerCase",
    "toUpperCase", "toLocaleLowerCase", "toLocaleUpperCase", "trim", "trimStart", "trimEnd", "trimLeft", "trimRight",
    "toString", "toLocaleString", "valueOf", "then", "catch", "finally", "call", "apply", "bind", "addEventListener",
    "removeEventListener", "dispatchEvent", "on", "once", "off", "emit", "addListener", "removeListener",
    "removeAllListeners", "prependListener", "prependOnceListener", "listeners", "rawListeners", "listenerCount",
    "eventNames", "setMaxListeners", "getMaxListeners", "next", "return", "throw", "drop", "take", "toArray", "text",
    "json", "arrayBuffer", "blob", "formData",
];
