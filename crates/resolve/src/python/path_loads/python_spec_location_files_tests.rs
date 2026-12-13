use super::python_spec_location_files;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_spec_location_files() {
    let mut ctx = MemoryContext::default();
    for (i, path) in ["tests/x.py", "bin/xland_v55/x.py", "bin/land_v55/x.py", "tests/x.py"]
        .iter().enumerate()
    {
        ctx.add_node(node(&format!("f{i}"), NodeKind::File, "x.py", "x.py", path, Language::Python, 1));
    }
    for (location, expected) in [
        (r#"ROOT / "bin" / "land_v55" / "x.py""#, vec!["bin/land_v55/x.py"]),
        ("ROOT / 'bin/land_v55/x.py'", vec!["bin/land_v55/x.py"]),
        ("Path(__file__).with_name('x.py')", vec!["tests/x.py"]),
        ("'land_v55/x.py'", vec!["bin/land_v55/x.py"]),
        ("'x.py'", vec!["bin/land_v55/x.py", "bin/xland_v55/x.py", "tests/x.py"]),
        ("ROOT / name", vec![]),
        ("'missing.py'", vec![]),
    ] {
        assert_eq!(python_spec_location_files(location, "tests/test_x.py", &ctx), expected, "{location}");
    }
}
