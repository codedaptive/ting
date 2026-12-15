use super::*;

#[test]
fn walker_fallback_ts_class_fields_classification_and_call_owners() {
    let r = walk("fields.ts", "class Box { arrow = () => arrowCall(); func = function() { funcCall(); }; wrapped = throttle(() => wrappedCall()); value = 1; }", Language::Typescript);
    for (name, call) in [("arrow", "arrowCall"), ("func", "funcCall"), ("wrapped", "wrappedCall")] {
        let m = node(&r, NodeKind::Method, name);
        assert!(r.unresolved_references.iter().any(|x| x.from_node_id == m.id && x.reference_kind == ReferenceKind::Edge(::shared_model::EdgeKind::Calls) && x.reference_name == call));
    }
    node(&r, NodeKind::Property, "value");
}

// typescript.ts:193-207,254-285
#[test]
fn walker_fallback_ts_modifiers_abstract_members_and_enum() {
    let r = walk("modifiers.ts", "export abstract class Box { private hidden() {} protected static async run() {} abstract open(): void; } enum Color { Red, Blue = 2 }", Language::Typescript);
    assert_eq!(node(&r, NodeKind::Method, "hidden").visibility, Some(Visibility::Private));
    let run = node(&r, NodeKind::Method, "run");
    assert_eq!(run.visibility, Some(Visibility::Protected));
    assert_eq!(run.is_static, Some(true));
    assert_eq!(run.is_async, Some(true));
    node(&r, NodeKind::Method, "open");
    node(&r, NodeKind::Enum, "Color");
    node(&r, NodeKind::EnumMember, "Red");
    node(&r, NodeKind::EnumMember, "Blue");
}

// typescript.ts:108-183
#[test]
fn walker_fallback_ts_ambient_export_and_function_signatures() {
    let r = walk("ambient.d.ts", "declare module 'x' { interface X {} function fromModule(): void; }\ndeclare global { interface Window {} function globalFn(): void; }\nfunction declared(x: number): string;", Language::Typescript);
    for name in ["X", "Window"] { assert_eq!(node(&r, NodeKind::Interface, name).is_exported, Some(true)); }
    for name in ["fromModule", "globalFn", "declared"] { node(&r, NodeKind::Function, name); }
    let r = walk("overload.ts", "function f(x: number): string; function f(x: number) { return String(x); }", Language::Typescript);
    assert_eq!(r.nodes.iter().filter(|n| n.kind == NodeKind::Function && n.name == "f").count(), 1);
}

// typescript.ts:286-295
// extraction.test.ts:2896-2995
#[test]
fn walker_fallback_tsx_import_names_and_signatures() {
    let r = walk("app.tsx", "import React from 'react';\nimport { Bug, Database } from '@phosphor-icons/react';\nimport * as Icons from '@phosphor-icons/react';\nimport './styles.css';\nimport React2, { useState, useEffect } from 'react';\nimport type { FC, ReactNode } from 'react';\nimport { useState as useStateAlias } from 'react';\nimport { helper } from '../utils/helper';", Language::Tsx);
    let imports: Vec<_> = r.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| (n.name.as_str(), n.signature.as_deref().unwrap_or(""))).collect();
    for pair in [("react", "import React from 'react';"), ("@phosphor-icons/react", "import { Bug, Database } from '@phosphor-icons/react';"), ("@phosphor-icons/react", "import * as Icons from '@phosphor-icons/react';"), ("./styles.css", "import './styles.css';"), ("react", "import React2, { useState, useEffect } from 'react';"), ("react", "import type { FC, ReactNode } from 'react';"), ("react", "import { useState as useStateAlias } from 'react';"), ("../utils/helper", "import { helper } from '../utils/helper';")] { assert!(imports.contains(&pair), "missing {pair:?}"); }
    assert_eq!(imports.len(), 8);
}
