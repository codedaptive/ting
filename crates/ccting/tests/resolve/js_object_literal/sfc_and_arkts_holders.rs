// codechi:test zut
//! Object-literal holders in a Vue component's script block and an ArkTS file, through the real index and resolver.

use super::{check, Case};

cases! {
    // Fork OBJECT_LITERAL_LANGUAGES :15396 and matchMethodCall :25082-25086: a Vue script block's holder.
    rit_vue_script_holder_member_is_called: Case {
        files: &[("src/Panel.vue", "<template><div/></template>\n<script>\nconst api = { call() {} };\napi.call();\n</script>\n")],
        source_file: "src/Panel.vue", source: None, line: 4,
        target_file: "src/Panel.vue", target: "api::call", present: true,
        resolution: Some((0.85, "instance-method")),
    },
    // Fork OBJECT_LITERAL_LANGUAGES :15396 and matchMethodCall :25082-25086: an ArkTS file's holder.
    rit_arkts_holder_member_is_called: Case {
        files: &[("entry/src/main/ets/pages/Index.ets", "const api = { call() {} };\napi.call();\n")],
        source_file: "entry/src/main/ets/pages/Index.ets", source: None, line: 2,
        target_file: "entry/src/main/ets/pages/Index.ets", target: "api::call", present: true,
        resolution: Some((0.85, "instance-method")),
    },
}
