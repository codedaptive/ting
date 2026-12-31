// codechi:test rit
use super::detect_vapor::detect_vapor;
use ::resolve_base::context::MemoryContext;

#[test]
fn vapor_reads_the_root_package_or_a_swift_import() {
    for (file, text, expected) in [
        ("Package.swift", "vapor", true),
        ("Sub/Package.swift", "vapor", false),
        ("routes.swift", "import Vapor", true),
        ("routes.ts", "import Vapor", false),
        ("Package.swift", "Vapor", false),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_file(file, text);
        assert_eq!(detect_vapor(&ctx), expected, "{file}: {text}");
    }
}
