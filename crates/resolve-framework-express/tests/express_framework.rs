use resolve_framework_api::FrameworkResolver;
use ::resolve_base_model::context::MemoryContext;
use resolve_framework_express::ExpressFramework;

#[test]
fn extract_exposes_express_routes() {
    let result = ExpressFramework.extract("app.js", "app.get('/hello', handler)");
    assert_eq!(result.nodes[0].id, "route:app.js:1:GET:/hello");
    assert_eq!(result.references[0].reference_name, "handler");
}

#[test]
fn manifest_dependencies_detect() {
    for name in ["express", "fastify", "koa", "hapi", "@hapi/hapi"] {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("package.json", &format!(r#"{{"dependencies":{{"{name}":"1"}}}}"#));
        assert_eq!(ExpressFramework.detect(&ctx), Ok(true), "{name}");
    }
}

#[test]
fn detect_requires_candidate_path_and_content() {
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
