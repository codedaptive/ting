use extract_base::KernelError;
use extract_base::kernel_parse::extract_file;
use shared_model::Language;
use std::path::Path;

#[test]
fn recovery_samples_reach_the_walker_as_deferrals() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../extract-golden/tests/extract/fixtures");
    for (language, folder, files) in [
        (Language::Dart, "walker_kotlin_dart", &["context.dart", "io_test.dart"][..]),
        (Language::Kotlin, "walker_kotlin_dart", &["TryTest.kt", "Application.kt", "ByteString.kt"]),
        (Language::Luau, "walker_lua_luau/rbxutil/modules", &[
            "buffer-util/DataTypeBuffer.luau", "buffer-util/Types.luau", "option/init.luau",
            "signal/init.luau", "silo/init.luau", "trove/init.luau", "typed-remote/init.luau",
        ]),
    ] {
        for path in files {
            let text = std::fs::read_to_string(root.join(folder).join(path)).unwrap();
            assert!(matches!(extract_file(path, &text, language), Err(KernelError::Defer(_))), "{path}");
        }
    }
}
