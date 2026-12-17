use extract_recovery::walker_fallback;
use extract_base_context::ExtractCancel;
use extract_base::KernelError;
use shared_model::{ExtractionResult, Language, NodeKind};

const TORTURE: &str = include_str!("../../../extract-golden/tests/extract/fixtures/torture.lua");

fn walk(path: &str, source: &str) -> ExtractionResult {
    let result = walker_fallback(path, source, Language::Lua, KernelError::Defer("defer: test".into()), &ExtractCancel::new());
    assert!(result.is_ok(), "deferred file must be walked: {path}: {result:?}");
    result.unwrap()
}

#[test]
fn parity_with_both_line_endings() {
    let fixture = include_str!("../../../extract-golden/tests/extract/golden/torture.lua.json");
    let lf = TORTURE.replace("\r\n", "\n");
    for eol in ["\n", "\r\n"] {
        let mut expected: serde_json::Value = serde_json::from_str(fixture).unwrap();
        // A single block comment and a long string keep source line endings.
        // Separate comment nodes are joined with LF regardless of the input.
        for node in expected["nodes"].as_array_mut().unwrap() {
            match node["name"].as_str() {
                Some("localFn") => {
                    assert_eq!(node["docstring"], "Block comment doc\nspanning two lines");
                    node["docstring"] = format!("Block comment doc{eol}spanning two lines").into();
                }
                Some("s1") => {
                    assert_eq!(node["signature"], "= [[long\nstring]]");
                    node["signature"] = format!("= [[long{eol}string]]").into();
                }
                _ => {}
            }
        }
        let walker = walk("torture.lua", &lf.replace('\n', eol));
        assert!(walker.nodes.len() >= 20);
        assert!(extract_golden::matches(&walker, &expected), "Lua records differ for {eol:?}");
    }
}

#[test]
fn zit_walker_fallback_lua_sequential_parses() {
    for i in 0..8 {
        let r = walk(&format!("f{i}.lua"), &format!("local m = require(\"module.{i}\")\nreturn m\n"));
        let imports: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| &n.name).collect();
        assert_eq!(imports, [&format!("module.{i}")]);
    }
}
