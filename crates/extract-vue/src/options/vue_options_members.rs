//! `vue_options_members`: the fork's `vueOptionsMembers` (`src/extraction/vue-options-api.ts`).

use ::source_files::js::index_of;
use ::source_files::js::js_trim;
use ::source_files::js::js_view;
use super::{is_function_value, object_members, options_object_start, OptionsMember};

/// The options a component declares as functions of its own (Nuxt 2's `asyncData` to `middleware` included).
const COMPONENT_FUNCTIONS: [&str; 24] = [
    "data", "setup", "render", "beforeCreate", "created", "beforeMount", "mounted", "beforeUpdate", "updated",
    "activated", "deactivated", "beforeDestroy", "destroyed", "beforeUnmount", "unmounted", "errorCaptured",
    "renderTracked", "renderTriggered", "serverPrefetch", "asyncData", "fetch", "head", "validate", "middleware",
];

/// The groups whose every entry is a function (or, for `computed` and `watch`, an object of them).
const MEMBER_GROUPS: [&str; 3] = ["methods", "computed", "watch"];

/// Every function a Vue Options API component declares in `script` (UTF-16), in source order: in the options
/// object the script default-exports (`options_object_start`), each component function (`data`, `setup`, the
/// lifecycle hooks) whose value is a function, and each entry of `methods`, `computed` and `watch` whose value is
/// a function, or for `computed` and `watch` an object (`{ get() {}, set() {} }`, `{ handler() {} }`); a watcher
/// naming a method (`z: 'onZ'`) is not one. A group is read only when its value is an object literal.
pub(crate) fn vue_options_members(script: &[u16]) -> Vec<OptionsMember> {
    let view = js_view(script);
    let Some(open) = options_object_start(&view) else { return Vec::new() };
    let mut out = Vec::new();
    for member in object_members(script, &view, open) {
        if COMPONENT_FUNCTIONS.contains(&member.name.as_str()) && is_function_value(&view, &member) {
            out.push(OptionsMember { name: member.name, start: member.start, end: member.end });
            continue;
        }
        if !MEMBER_GROUPS.contains(&member.name.as_str()) || member.shorthand {
            continue;
        }
        let Some(value_open) = index_of(&view, b"{", member.value_at) else { continue };
        if value_open >= member.end || !js_trim(&view[member.value_at..value_open]).is_empty() {
            continue;
        }
        for entry in object_members(script, &view, value_open) {
            let value = js_trim(&view[entry.value_at.min(entry.end)..entry.end]);
            if is_function_value(&view, &entry) || (member.name != "methods" && value.starts_with(b"{")) {
                out.push(OptionsMember { name: entry.name, start: entry.start, end: entry.end });
            }
        }
    }
    out
}
