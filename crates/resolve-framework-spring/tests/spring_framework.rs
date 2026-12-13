use resolve_framework_api::FrameworkResolver;
use ::resolve_base_model::context::MemoryContext;
use resolve_framework_spring::SpringFramework;

#[test]
fn detection_accepts_root_spring_build_files() {
    for file in ["pom.xml", "build.gradle", "build.gradle.kts"] {
        for marker in ["spring-boot", "springframework"] {
            let mut ctx = MemoryContext::default();
            ctx.add_disk_file(file, marker);
            assert_eq!(SpringFramework.detect(&ctx), Ok(true), "{file} {marker}");
        }
    }
}

#[test]
fn detection_accepts_only_indexed_java_annotation_fallback() {
    for marker in ["@SpringBootApplication", "@RestController", "@Service", "@Repository"] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("src/App.java", marker);
        assert_eq!(SpringFramework.detect(&ctx), Ok(true), "{marker}");
    }
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.kt", "@RestController");
    ctx.add_disk_file("nested/pom.xml", "spring-boot");
    ctx.add_file("src/Plain.java", "class Plain {}");
    assert_eq!(SpringFramework.detect(&ctx), Ok(false));
}

#[test]
fn framework_extract_dispatches_config_keys() {
    let result = SpringFramework.extract("src/main/resources/application.yml", "app:\n  cache:\n    enabled: true\n");
    assert_eq!(result.nodes.len(), 1);
    assert_eq!(result.nodes[0].id, "spring-config:src/main/resources/application.yml:3:app.cache.enabled");
    assert!(result.references.is_empty());
}
