use super::*;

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
            assert!(scan(&format!("{call}({arg})"), "typescript").is_empty(), "{call}({arg})");
        }
        for arg in runtime_args {
            let h = scan(&format!("{call}({arg})"), "typescript");
            assert_eq!(h.len(), 1, "{call}({arg})");
            assert_eq!(h[0].form, "dynamic-import");
        }
    }
    for lang in ["javascript", "typescript", "jsx", "tsx", "vue", "svelte", "astro", "arkts"] {
        assert_eq!(scan("import(`./${name}`)", lang)[0].form, "dynamic-import");
        assert!(scan("import(`./fixed`)", lang).is_empty());
    }
}
