// codechi:test rit
use super::ts_injector::TsInjector;
use super::ts_injects_instance::ts_injects_instance;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

/// Whether `inject` is vouched for in a class file headed by `imports`.
fn inject_vouched(imports: &str) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.ts", &format!("{imports}\nclass A {{\n}}\n"));
    let cls = node("A", NodeKind::Class, "A", "A", "src/a.ts", Language::Typescript, 2);
    ts_injects_instance(&cls, TsInjector::Inject, &ctx, &JsImportResolver::new())
}

/// Whether `createInstance` is vouched for when `src/f.ts` holds `source` and declares it on line 1 as `kind`.
fn create_vouched(source: &str, kind: NodeKind, language: Language) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/f.ts", source);
    ctx.add_node(node("ci", kind, "createInstance", "createInstance", "src/f.ts", language, 1));
    let cls = node("A", NodeKind::Class, "A", "A", "src/a.ts", Language::Typescript, 1);
    ts_injects_instance(&cls, TsInjector::CreateInstance, &ctx, &JsImportResolver::new())
}

// Fork name-matcher.ts:30397-30398: Angular's `inject`, imported from `@angular/core`.
#[test]
fn zut_angular_inject_vouched() {
    assert!(inject_vouched("import { inject } from '@angular/core';"));
}
// Fork :30391-30392,30398: `inject` from elsewhere (Vue's), or not imported, is not.
#[test]
fn zut_other_inject_not_vouched() {
    assert!(!inject_vouched("import { inject } from 'vue';"));
    assert!(!inject_vouched("import { Component } from '@angular/core';"));
    assert!(!inject_vouched(""));
}
// Fork :30402-30405: a declaration returning `InstanceType<…>`, its head read over three lines.
#[test]
fn zut_instance_type_create_instance_vouched() {
    assert!(create_vouched("createInstance<T>(c: T): InstanceType<T> {}\n", NodeKind::Method, Language::Typescript));
    assert!(create_vouched("function createInstance<T>(\n c: T,\n): InstanceType <T> {}\n", NodeKind::Function, Language::Javascript));
}
// Fork :30403,30405: no `InstanceType<`, a word ending in it, another kind or a language outside ESM_FAMILY (:1921).
#[test]
fn zut_other_create_instance_not_vouched() {
    assert!(!create_vouched("createInstance<T>(c: T): Box<T> {}\n", NodeKind::Method, Language::Typescript));
    assert!(!create_vouched("createInstance<T>(c: T): MyInstanceType<T> {}\n", NodeKind::Method, Language::Typescript));
    assert!(!create_vouched("createInstance<T>(c: T): InstanceType<T> {}\n", NodeKind::Variable, Language::Typescript));
    assert!(!create_vouched("createInstance<T>(c: T): InstanceType<T> {}\n", NodeKind::Method, Language::Vue));
}
