// codechi:test rit
use super::detect_spring::detect_spring;
use ::resolve_base::context::MemoryContext;

// Fork java.ts:25-40: the three root build files, either marker, anywhere in their text.
#[test]
fn zut_root_build_file_naming_spring_detects() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("build.gradle.kts", "implementation(\"org.springframework:spring-web\")");
    assert!(detect_spring(&ctx));
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("pom.xml", "<artifactId>spring-boot-starter</artifactId>");
    assert!(detect_spring(&ctx));
}

// Fork java.ts:25-40: a build file without either marker, or one below the root, says nothing.
#[test]
fn zut_build_files_without_marker_or_off_root_do_not_detect() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("pom.xml", "<artifactId>guava</artifactId>");
    ctx.add_disk_file("build.gradle", "apply plugin: 'java'");
    ctx.add_disk_file("service/build.gradle", "spring-boot");
    assert!(!detect_spring(&ctx));
}

// Fork java.ts:42-56: the annotation fallback reads indexed `.java` files only; Kotlin and unindexed files are not read.
#[test]
fn zut_annotation_fallback_reads_only_indexed_java_files() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/Repo.java", "@Repository\ninterface Repo {}");
    assert!(detect_spring(&ctx));
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.kt", "@SpringBootApplication\nclass App");
    ctx.add_disk_file("src/Api.java", "@RestController\nclass Api {}");
    ctx.add_file("src/Plain.java", "@Component\nclass Plain {}");
    assert!(!detect_spring(&ctx));
}
