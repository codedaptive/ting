use super::*;

/// The fork's definition-grouping project (`cli-definition-grouping.test.ts` beforeAll).
pub(super) fn grouping() -> Rc<Project> {
    let mut files: Vec<(String, String)> = Vec::new();
    for (dir, helper) in [("a", "alpha"), ("b", "beta")] {
        files.push((format!("{dir}/{helper}.js"), format!("export function {helper}() {{ return 1; }}\n")));
        files.push((
            format!("{dir}/svc.js"),
            format!("import {{ {helper} }} from './{helper}.js';\nexport function handle() {{ return {helper}(); }}\n"),
        ));
        files.push((
            format!("{dir}/main.js"),
            format!("import {{ handle }} from './svc.js';\nexport function {dir}Main() {{ return handle(); }}\nexport function {dir}Entry() {{ return {dir}Main(); }}\n"),
        ));
        files.push((
            format!("{dir}/work.js"),
            format!("import {{ shared }} from '../shared.js';\nimport {{ {helper} }} from './{helper}.js';\nexport function work() {{ shared(); return {helper}(); }}\n"),
        ));
        files.push((
            format!("{dir}/work-caller.js"),
            format!("import {{ work }} from './work.js';\nexport function {dir}Worker() {{ work(); }}\n"),
        ));
    }
    files.push((
        "a/site-target.js".into(),
        "import { siteTarget as bTarget } from '../b/site-target.js';\nexport function siteTarget() {\n  siteTarget();\n  bTarget();\n}\n".into(),
    ));
    files.push(("b/site-target.js".into(), "export function siteTarget() {}\n".into()));
    files.push((
        "site-caller.js".into(),
        "import { siteTarget as aTarget } from './a/site-target.js';\nimport { siteTarget as bTarget } from './b/site-target.js';\nexport function siteCaller() {\n  aTarget();\n  bTarget();\n  aTarget();\n}\n".into(),
    ));
    files.push(("shared.js".into(), "export function shared() {}\n".into()));
    files.push((
        "both.js".into(),
        "import { work as aWork } from './a/work.js';\nimport { work as bWork } from './b/work.js';\nexport function both() { aWork(); bWork(); }\n".into(),
    ));
    files.push(("quiet-a.js".into(), "export function quiet() {}\n".into()));
    files.push((
        "quiet-b.js".into(),
        "import { alpha } from './a/alpha.js';\nexport function quiet() { alpha(); }\nexport function wake() { quiet(); }\n".into(),
    ));
    files.push((
        "scopes.ts".into(),
        [
            "function leftOnly() {}",
            "function rightOnly() {}",
            "export class Left { run() { leftOnly(); } }",
            "export class Right { run() { rightOnly(); } }",
        ]
        .join("\n"),
    ));
    files.push((
        "Overloads.java".into(),
        [
            "public class Overloads {",
            "  static String stringIdentity(String value) { return value; }",
            "  static int intIdentity(int value) { return value; }",
            "  public static String convert(String value) { return stringIdentity(value); }",
            "  public static int convert(int value) { return intIdentity(value); }",
            "  public static void convertCaller() { convert(1); convert(\"value\"); }",
            "}",
        ]
        .join("\n"),
    ));
    for i in 0..55 {
        files.push((
            format!("crowd/def-{i}.js"),
            "import { shared } from '../shared.js';\nexport function crowded() { shared(); }\n".into(),
        ));
    }
    let refs: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
    Project::indexed_once("cli-nav-graph-grouping", &refs)
}
