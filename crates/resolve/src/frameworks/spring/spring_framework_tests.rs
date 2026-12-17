// codechi:test rit
use super::spring_framework::SpringFramework;
use crate::frameworks::FrameworkResolver;
use ::resolve_base::context::MemoryContext;
use ::shared::Language;

// Fork java.ts:12-22.
#[test]
fn zut_identity_languages_and_prefix_claims() {
    assert_eq!(SpringFramework.name(), "spring");
    assert_eq!(SpringFramework.languages(), Some(&[Language::Java, Language::Kotlin, Language::Yaml, Language::Properties][..]));
    assert_eq!(SpringFramework.resolve_languages(), None);
    assert!(SpringFramework.claims_reference("app.cache:prefix"));
    assert!(!SpringFramework.claims_reference("app.cache"));
    assert!(!SpringFramework.claims_reference("app:prefix.other"));
}

// Fork java.ts:24-59.
#[test]
fn zut_detection_accepts_root_spring_build_files() {
    for file in ["pom.xml", "build.gradle", "build.gradle.kts"] {
        for marker in ["spring-boot", "springframework"] {
            let mut ctx = MemoryContext::default();
            ctx.add_disk_file(file, marker);
            assert_eq!(SpringFramework.detect(&ctx), Ok(true), "{file} {marker}");
        }
    }
}

// Fork java.ts:42-59.
#[test]
fn zut_detection_accepts_only_indexed_java_annotation_fallback() {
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

mod integration {
    use super::*;

    #[test]
    fn zit_extract_stamps_every_node_with_the_same_clock_time() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let before = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        let result = SpringFramework.extract("src/main/resources/application.yml", "app:\n  cache:\n    enabled: true\n    size: 10\n");
        let after = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        assert_eq!(result.nodes.len(), 2);
        let timestamp = result.nodes[0].updated_at;
        assert!(before <= timestamp && timestamp <= after);
        for node in result.nodes {
            assert_eq!(node.updated_at, timestamp);
        }
    }

    // Fork java.ts:214-225; frameworks-integration.test.ts:638-692.
    #[test]
    fn zit_framework_extract_dispatches_config_keys() {
        let result = SpringFramework.extract("src/main/resources/application.yml", "app:\n  cache:\n    enabled: true\n");
        assert_eq!(result.nodes.len(), 1);
        assert_eq!(result.nodes[0].id, "spring-config:src/main/resources/application.yml:3:app.cache.enabled");
        assert!(result.references.is_empty());
    }
}
