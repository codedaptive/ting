// codechi:test rit
use super::express_framework::ExpressFramework;
use crate::frameworks::FrameworkResolver;
use crate::rust::RustMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

mod integration {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn zit_extract_stamps_every_node_with_the_same_clock_time() {
        let before = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        let result = ExpressFramework.extract("app.js", "app.get('/a', h); router.post('/b', h);");
        let after = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
        assert_eq!(result.nodes.len(), 2);
        let timestamp = result.nodes[0].updated_at;
        assert!(before <= timestamp && timestamp <= after);
        for node in result.nodes {
            assert_eq!(node.updated_at, timestamp);
        }
    }

    // Fork express.ts:193-234.
    #[test]
    fn zit_extract_exposes_express_routes() {
        let result = ExpressFramework.extract("app.js", "app.get('/hello', handler)");
        assert_eq!(result.nodes[0].id, "route:app.js:1:GET:/hello");
        assert_eq!(result.references[0].reference_name, "handler");
    }
}

// Fork express.ts:113-115.
#[test]
fn zut_identity_and_languages() {
    assert_eq!(ExpressFramework.name(), "express");
    assert_eq!(ExpressFramework.languages(), Some(&[Language::Javascript, Language::Typescript][..]));
}

// Fork express.ts:117-119.
#[test]
fn zut_manifest_dependencies_detect() {
    for name in ["express", "fastify", "koa", "hapi", "@hapi/hapi"] {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("package.json", &format!(r#"{{"dependencies":{{"{name}":"1"}}}}"#));
        assert_eq!(ExpressFramework.detect(&ctx), Ok(true), "{name}");
    }
}

// Fork express.ts:121-136.
#[test]
fn zut_detect_requires_candidate_path_and_content() {
    for path in ["src/routes.js", "src/controllers/user.js", "src/middleware/auth.js"] {
        for marker in ["express", "app.get", "router.get"] {
            let mut ctx = MemoryContext::default();
            ctx.add_file(path, marker);
            assert_eq!(ExpressFramework.detect(&ctx), Ok(true), "{path} {marker}");
        }
    }
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/other.js", "express app.get router.get");
    ctx.add_file("src/routes.js", "nothing here");
    assert_eq!(ExpressFramework.detect(&ctx), Ok(false));
}

// Fork express.ts:139-191; resolution is not ported. The fork's Pattern 2 (express.ts:160-172, 694-706) would
// resolve `userController.list` to the same file's `function list`, whose path contains "user".
#[test]
fn zut_resolution_is_not_ported() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/user.js", "function list() {}\napp.get('/users', userController.list);");
    ctx.add_node(node("list", NodeKind::Function, "list", "list", "src/user.js", Language::Javascript, 1));
    let r = uref("caller", "userController.list", ReferenceKind::Edge(EdgeKind::Calls), "src/user.js", Language::Javascript, 2);
    assert!(ExpressFramework.resolve(&r, &ctx, &RustMemo::default()).is_none());
}
