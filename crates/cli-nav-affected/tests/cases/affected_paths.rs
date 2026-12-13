use super::*;

#[test]
fn rit_path_spellings_find_transitive_test() {
    let dir = fork_paths("affected-paths");
    let absolute = dir.path.join("src/util.ts");
    for path in ["src/util.ts", "./src/util.ts", absolute.to_str().unwrap()] {
        assert_eq!(quiet(&dir.path, &[path]), ["src/helper.test.ts"]);
    }
}

#[test]
fn rit_depth_flag_bounds_the_walk() {
    let dir = fork_paths("affected-depth");
    assert!(quiet(&dir.path, &["src/util.ts", "--depth", "1"]).is_empty());
    assert_eq!(quiet(&dir.path, &["src/util.ts", "--depth", "2"]), ["src/helper.test.ts"]);
    assert_eq!(quiet(&dir.path, &["src/util.ts"]), ["src/helper.test.ts"]);
}

#[test]
fn test_conventions_cover_go_python_jvm_google_cpp_and_llvm() {
    let dir = conventions();
    assert_eq!(quiet(&dir.path, &["math.go"]), ["math_test.go"]);
    assert_eq!(quiet(&dir.path, &["pkg/calc.py"]), ["pkg/test_calc.py"]);
    assert_eq!(quiet(&dir.path, &["src/main/kotlin/app/Calc.kt"]), ["src/test/kotlin/app/CalcTest.kt"]);
    assert_eq!(quiet(&dir.path, &["src/wire_format.h", "src/wire_format.cc"]), ["src/wire_format_unittest.cc"]);
    assert_eq!(quiet(&dir.path, &["include/llvm/ADT/FoldingSet.h", "lib/Support/FoldingSet.cpp"]), ["unittests/ADT/FoldingSet.cpp"]);
}

#[test]
fn rit_explicit_filter_overrides_conventions() {
    let dir = conventions();
    assert_eq!(quiet(&dir.path, &["math.go", "--filter", "*_test.go"]), ["math_test.go"]);
    assert!(quiet(&dir.path, &["math.go", "--filter", "*.spec.ts"]).is_empty());
}

#[test]
fn filter_globs_respect_boundaries_anchors_and_directory_depth() {
    let dir = globs();
    assert_eq!(quiet(&dir.path, &["math_utils.py", "--filter", "tests/**/*.py"]), ["other/tests/test_math_utils.py", "tests/test_math_utils.py", "tests/unit/deep/test_math_utils.py", "tests/unit/test_math_utils.py"]);
    assert_eq!(quiet(&dir.path, &["tests/test_math_utils.py", "--filter", "tests/**/*.py"]), ["tests/test_math_utils.py"]);
    assert!(quiet(&dir.path, &["tests/test_math_utils.py.bak", "--filter", "tests/*.py"]).is_empty());
    assert_eq!(quiet(&dir.path, &["src/login.ts", "--filter", "e2e/*.spec.ts"]), ["apps/web/e2e/login.spec.ts", "e2e/login.spec.ts"]);
    assert_eq!(quiet(&dir.path, &["math_utils.py", "--filter", "tests/*.py"]), ["other/tests/test_math_utils.py", "tests/test_math_utils.py"]);
    for pattern in ["/tests/*.py", "./tests/*.py"] {
        assert_eq!(quiet(&dir.path, &["math_utils.py", "--filter", pattern]), ["tests/test_math_utils.py"]);
    }
    assert_eq!(quiet(&dir.path, &["math_utils.py", "--filter", "/tests/**/*.py"]), ["tests/test_math_utils.py", "tests/unit/deep/test_math_utils.py", "tests/unit/test_math_utils.py"]);
    assert_eq!(quiet(&dir.path, &["src/login.ts", "--filter", "/e2e/*.spec.ts"]), ["e2e/login.spec.ts"]);
    assert_eq!(quiet(&dir.path, &["math_utils.py", "--filter", "tests/"]), ["other/tests/test_math_utils.py", "tests/test_math_utils.py", "tests/unit/deep/test_math_utils.py", "tests/unit/test_math_utils.py"]);
    assert_eq!(quiet(&dir.path, &["math_utils.py", "--filter", "test_*.py"]), ["other/tests/test_math_utils.py", "tests/test_math_utils.py", "tests/unit/deep/test_math_utils.py", "tests/unit/test_math_utils.py"]);
    assert_eq!(quiet(&dir.path, &["src/login.ts", "--filter", "*.spec.ts"]), ["apps/web/e2e/login.spec.ts", "e2e/login.spec.ts", "xe2e/login.spec.ts"]);
    assert_eq!(quiet(&dir.path, &["math_utils.py", "--filter", "checks/*.py"]), ["checks/math_check.py"]);
    assert_eq!(quiet(&dir.path, &["tests/.hidden.py", "--filter", "tests/*.py"]), ["tests/.hidden.py"]);
}
