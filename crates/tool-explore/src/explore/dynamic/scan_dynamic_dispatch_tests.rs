// codechi:test zit
use super::*;
fn scan(body: &str, lang: &str) -> Vec<BoundaryMatch> {
    scan_dynamic_dispatch(body, lang, 1).unwrap()
}
#[test]
fn computed_keys_use_original_source_and_absolute_file_lines() {
    let hits = scan_dynamic_dispatch("function go(p) {\n  table['save'](p);\n}", "typescript", 10)
        .unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].form, "computed-call");
    assert_eq!(hits[0].key.as_deref(), Some("save"));
    assert_eq!(hits[0].line, 11);
    assert_eq!(hits[0].snippet, "table['save'](p);");
    let h = scan("this.handlers[action.type](payload)", "typescript");
    assert_eq!(h[0].key, None);
}
#[test]
fn comments_strings_plain_indexing_and_arrays_never_become_dispatch() {
    let text="function safe() {\n // this.table[key](p)\n const doc=\"handlers[key](p)\";\n const a=xs[0];const b=[1,2,3];return b[1];\n}";
    assert!(scan(text, "typescript").is_empty());
    assert!(scan("# table[key](p)\ntext = 'table[key](p)'", "python").is_empty());
}
#[test]
fn python_getattr_handles_nested_multiline_args_and_called_assignments() {
    assert_eq!(
        scan("return getattr(self, name)(1)", "python")[0].form,
        "getattr-call"
    );
    let h = scan(
        "handler = getattr(self, 'handle_' + kind)\nreturn handler(p)",
        "python",
    );
    assert_eq!(h[0].form, "getattr-assign");
    assert_eq!(h[0].key.as_deref(), Some("handle_"));
    assert!(scan(
        "handler = getattr(self, 'handle_' + kind)\nreturn handler",
        "python"
    )
    .is_empty());
    let h=scan("handler = getattr(self, request.method.lower(),\n  self.not_allowed)\nreturn handler(request)","python");
    assert_eq!(h[0].form, "getattr-assign");
}
#[test]
fn language_specific_forms_and_generic_message_dispatch_match_reference() {
    for (text, lang, form, key) in [
        (
            "target.send(:handle_save,1)",
            "ruby",
            "ruby-send",
            Some("handle_save"),
        ),
        ("$this->$method()", "php", "php-dynamic", None),
        (
            "o.getClass().getMethod(\"handlePing\").invoke(o)",
            "java",
            "reflection",
            Some("handlePing"),
        ),
        (
            "new Proxy(target, handler)",
            "typescript",
            "proxy-reflect",
            None,
        ),
        (
            "_mediator.Send(new CreateTodoItemCommand(c))",
            "csharp",
            "typed-bus",
            Some("CreateTodoItemCommand"),
        ),
        (
            "this.emitter.emit(name,data)",
            "typescript",
            "var-key-dispatch",
            None,
        ),
        (
            "#selector(Owner.handleSave)",
            "swift",
            "selector",
            Some("handleSave"),
        ),
        (
            "importlib.import_module(name)",
            "python",
            "dynamic-import",
            None,
        ),
    ] {
        let h = scan(text, lang);
        assert!(!h.is_empty(), "{text}");
        assert_eq!(h[0].form, form, "{text}");
        assert_eq!(h[0].key.as_deref(), key, "{text}");
    }
    assert_eq!(
        scan("bus.Send(new CreateCommand(c))", "csharp")[0].key_is_type,
        Some(true)
    );
    assert!(scan("emitter.emit('saved', data)", "typescript").is_empty());
    assert!(scan("target.send(:handle_save,1)", "go").is_empty());
}
#[test]
fn duplicate_form_and_key_sites_are_counted_and_the_result_is_bounded() {
    let h = scan(
        "this.table[a.type](a.p); this.table[a.kind](a.p); this.table[a.name](a.p);",
        "typescript",
    );
    assert_eq!(h.len(), 1);
    assert_eq!(h[0].more_sites, Some(2));
    assert_eq!(
        scan(
            "t['one']();t['two']();t['three']();t['four']();",
            "typescript"
        )
        .len(),
        3
    );
    let tail = format!("{}\nt['late']()", " ".repeat(60000));
    assert!(scan(&tail, "typescript").is_empty());
}
#[test]
fn runtime_imports_respect_complete_literals_escapes_options_and_trivia() {
    let static_args = [
        r#"'./fixed.js'"#,
        r#"`./fixed`"#,
        r#"`./plugins/\${name}`"#,
        r#"`./plugins/\\\${name}`"#,
        r#"`./plugins/\`fixed`"#,
        r#""./plugins/\"fixed""#,
        r#"'./plugins/\'fixed'"#,
        r#"/* before */ `./fixed` /* after */"#,
        "// before\n \"./fixed\" // after\n",
        r#"'./fixed', {with:{type:'json'}}"#,
        r#""./${name}""#,
    ];
    let runtime_args = [
        r#"`./plugins/${name}`"#,
        r#"`./plugins/\\${name}`"#,
        r#"`./plugins/\${literal}/${name}`"#,
        r#"`./plugins/${`nested-${name}`}`"#,
        r#"'./plugins/' + name"#,
        r#"'./plugins/'.concat(name)"#,
        r#"dir + '/index'"#,
        "// before\n `./plugins/${name}`, {with:{type:'json'}}",
    ];
    for call in ["import", "require"] {
        for arg in static_args {
            assert!(
                scan(&format!("{call}({arg})"), "typescript").is_empty(),
                "{call}({arg})"
            );
        }
        for arg in runtime_args {
            let h = scan(&format!("{call}({arg})"), "typescript");
            assert_eq!(h.len(), 1, "{call}({arg})");
            assert_eq!(h[0].form, "dynamic-import");
        }
    }
    for lang in [
        "javascript",
        "typescript",
        "jsx",
        "tsx",
        "vue",
        "svelte",
        "astro",
        "arkts",
    ] {
        assert_eq!(scan("import(`./${name}`)", lang)[0].form, "dynamic-import");
        assert!(scan("import(`./fixed`)", lang).is_empty());
    }
}
