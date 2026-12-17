// codechi:test zut
//! Fork `blankRazorInScript` cases.

use super::blank_razor_in_script::blank_razor_in_script;

fn left(source: &str) -> String {
    String::from_utf16(&blank_razor_in_script(
        &source.encode_utf16().collect::<Vec<_>>(),
    ))
    .unwrap()
    .split_whitespace()
    .collect::<Vec<_>>()
    .join(" ")
}

#[test]
fn crlf_offsets_and_lines_are_preserved() {
    let source =
        "var id = @Model.Id;\r\n@if (Model.Show)\r\n{\r\n    <text>show();</text>\r\n}\r\ndone();";
    let input: Vec<u16> = source.encode_utf16().collect();
    let out = blank_razor_in_script(&input);
    assert_eq!(out.len(), input.len());
    for (i, c) in input.iter().enumerate() {
        if *c == 10 || *c == 13 {
            assert_eq!(out[i], *c);
        }
    }
    let text = String::from_utf16(&out).unwrap();
    assert_eq!(text.find("show();"), source.find("show();"));
    assert_eq!(text.find("done();"), source.find("done();"));
}

#[test]
fn no_razor_is_unchanged() {
    let s = "function save() { return fetch('/x'); }\n";
    let input: Vec<u16> = s.encode_utf16().collect();
    assert_eq!(blank_razor_in_script(&input), input);
}

#[test]
fn implicit_and_explicit_expressions_become_values() {
    for (input, expected) in [
        ("var id = @Model.Id;", "var id = 0 ;"),
        ("var sum = @(a + (b * 2));", "var sum = 0 ;"),
        ("var one = @Model.Items[0].Name;", "var one = 0 ;"),
        ("var safe = @Model?.Name;", "var safe = 0 ;"),
        (
            "var html = @Html.Raw(Json.Serialize(Model.Items));",
            "var html = 0 ;",
        ),
        (
            "var part = @await Html.PartialAsync(\"Row\");",
            "var part = 0 ;",
        ),
        (
            "var link = @Url.Action(\"Add\", new { id = 1, name = \")\" });",
            "var link = 0 ;",
        ),
        ("var typed = @Html.Partial<Row>(\"x\");", "var typed = 0 ;"),
    ] {
        assert_eq!(left(input), expected, "{input}");
    }
}

#[test]
fn expressions_inside_strings_keep_surroundings() {
    assert_eq!(
        left("$('#@Html.IdFor(m => m.Id)').hide();"),
        "$('#0 ').hide();"
    );
    assert_eq!(left("alert('@T(\"Saved\")');"), "alert('0 ');");
}

#[test]
fn email_and_escaped_at() {
    assert_eq!(
        left("var a = 'me@example.com';"),
        "var a = 'me@example.com';"
    );
    assert_eq!(left("var b = '@@scope/pkg';"), "var b = ' @scope/pkg';");
}

#[test]
fn comments_and_code_blocks_are_blank() {
    assert_eq!(left("a(); @* b(); *@ c();"), "a(); c();");
    assert_eq!(left("a(); @{ var x = \"}\"; Do(x); } c();"), "a(); c();");
}

#[test]
fn controls_keep_emitted_javascript() {
    for (input, expected) in [
        ("@if (Model.Show) { <text>show();</text> } else { var y = Compute(); }", "show();"),
        ("@if (a) { <text>one();</text> } else if (b) { <text>two();</text> } else { <text>three();</text> } after();", "one(); two(); three(); after();"),
        ("@foreach (var x in Model.Items) { @:add('@x.Name');\n } after();", "add('0 '); after();"),
        ("@try { Risky(); } catch (Exception e) { <text>failed();</text> } finally { Done(); }", "failed();"),
    ] { assert_eq!(left(input), expected, "{input}"); }
}

#[test]
fn nested_razor_in_emitted_text() {
    assert_eq!(
        left("@if (a) { <text>var id = @Model.Id; @if (b) { <text>nested();</text> } </text> }"),
        "var id = 0 ; nested();"
    );
}

#[test]
fn unclosed_constructs_follow_fork() {
    assert_eq!(left("a(); @if (open"), "a();");
    assert_eq!(left("a(); @(open"), "a(); @(open");
    assert_eq!(left("a(); @* open"), "a();");
}
