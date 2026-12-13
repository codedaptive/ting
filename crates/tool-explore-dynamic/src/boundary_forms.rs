//! The pinned scanner's form priority, which decides which three sites are reported.
use crate::BoundaryForm;
const JS: &[&str] = &["typescript", "javascript", "tsx", "jsx", "vue", "svelte", "astro", "arkts"];
pub(super) const BOUNDARY_FORMS: &[BoundaryForm] = &[
    BoundaryForm {
        form: "computed-call",
        label: "computed member call",
        languages: &[],
        pattern: r"[A-Za-z0-9_$)\]]\s*\[([^\[\]\n]{1,80})\]\s*\(",
        key_window: 0,
    },
    BoundaryForm {
        form: "dynamic-import",
        label: "dynamic import",
        languages: JS,
        pattern: r"(?-u:\b)(?:import|require)\s*\(",
        key_window: 0,
    },
    BoundaryForm {
        form: "dynamic-import",
        label: "dynamic import",
        languages: &["python"],
        pattern: r"(?-u:\b)importlib\.import_module\s*\(|(?-u:\b)__import__\s*\(",
        key_window: 0,
    },
    BoundaryForm {
        form: "ruby-send",
        label: "send dispatch",
        languages: &["ruby"],
        pattern: r"\.(?:public_)?send\s*\(\s*:?[A-Za-z0-9_]+|(?-u:\b)method\s*\(\s*:[A-Za-z0-9_]+\s*\)",
        key_window: 0,
    },
    BoundaryForm {
        form: "php-dynamic",
        label: "dynamic call",
        languages: &["php"],
        pattern: r"(?-u:\b)call_user_func(?:_array)?\s*\(|\$this\s*->\s*\$[A-Za-z0-9_]+\s*\(|\$[A-Za-z0-9_]+\s*\(",
        key_window: 80,
    },
    BoundaryForm {
        form: "reflection",
        label: "reflective dispatch",
        languages: &["java", "kotlin", "scala", "csharp", "go"],
        pattern: r"\.invoke\s*\(|\.get(?:Declared)?Method\s*\(|\.GetMethod\s*\(|MethodByName\s*\(|Activator\.CreateInstance|Class\.forName\s*\(",
        key_window: 80,
    },
    BoundaryForm {
        form: "proxy-reflect",
        label: "Proxy/Reflect dispatch",
        languages: JS,
        pattern: r"(?-u:\b)new\s+Proxy\s*\(|(?-u:\b)Reflect\.(?:get|apply|construct)\s*\(",
        key_window: 0,
    },
    BoundaryForm {
        form: "typed-bus",
        label: "typed message dispatch",
        languages: &[],
        pattern: r"\.(?:[Ss]end|[Pp]ublish|[Dd]ispatch|[Ee]xecute|[Pp]ost|[Ee]mit)(?:Async)?\s*(?:<[^<>\n]{0,80}>)?\s*\(\s*new\s+([A-Z][A-Za-z0-9_]*)",
        key_window: 0,
    },
    BoundaryForm {
        form: "var-key-dispatch",
        label: "string-keyed dispatch (runtime key)",
        languages: &[],
        pattern: r"\.(?:emit|dispatch|trigger|fire|publish|broadcast)\s*\(\s*[A-Za-z_$][A-Za-z0-9_$]*(?:\.[A-Za-z0-9_$]+){0,3}\s*[,)]",
        key_window: 0,
    },
    BoundaryForm {
        form: "selector",
        label: "selector dispatch",
        languages: &["swift", "objc", "objcpp", "objective-c"],
        pattern: r"#selector\s*\(\s*([A-Za-z0-9_.]+)|NSClassFromString\s*\(",
        key_window: 0,
    },
];
