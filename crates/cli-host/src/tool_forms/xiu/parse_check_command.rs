use super::super::ask_tool_form::ask_tool_form;
use super::parse_xiu_cli_args::parse_xiu_cli_args;
use super::render_parse_check_text::render_parse_check_text;
use super::write_xiu_answer::write_xiu_answer;
use super::xiu_form::XiuForm;
use super::xiu_help::xiu_help;
use ::cli_support::{write_building_answer, write_lineage_guidance, CalledTool, Glyphs};
use ::shared::git::resolve_path;
use serde_json::{Map, Value};
use std::io::{Read, Write};
use std::path::Path;

const FORM: XiuForm = XiuForm {
    command: "parse-check",
    tool: "parse_check",
    operands: &["path"],
    variadic: false,
    tool_args,
    render: render_parse_check_text,
};

fn tool_args(operands: &[String]) -> Map<String, Value> {
    Map::from_iter([("path".to_string(), Value::from(operands.first().cloned()))])
}

pub fn parse_check_command(
    args: &[String],
    cwd: &Path,
    _glyphs: &Glyphs,
    stdin: &mut dyn Read,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let parsed = match parse_xiu_cli_args(&FORM, args) {
        Ok(parsed) => parsed,
        Err(line) => {
            let _ = writeln!(err, "{line}");
            return 1;
        }
    };
    if parsed.help {
        return xiu_help(FORM.command, out, err);
    }
    let mut bytes = Vec::new();
    if let Err(error) = stdin.read_to_end(&mut bytes) {
        let _ = writeln!(err, "✗ cannot read stdin: {error}");
        return 1;
    }
    let start = resolve_path(cwd, Path::new(parsed.path.as_deref().unwrap_or(".")));
    let mut arguments = (FORM.tool_args)(&parsed.operands);
    arguments.insert("content".to_string(), Value::String(String::from_utf8_lossy(&bytes).into_owned()));
    let operand = &parsed.operands[0];
    match ask_tool_form(FORM.tool, arguments, &start, err) {
        Ok(CalledTool { guidance: Some(text), .. }) => {
            write_lineage_guidance(&text, parsed.json, out).unwrap_or(1)
        }
        Ok(CalledTool { building: Some(root), queue_place, .. }) => {
            write_building_answer(&root, queue_place, parsed.json, out).unwrap_or(1)
        }
        Ok(CalledTool { result, .. }) => {
            let render = |answer: &Value| format!("{operand}  {}", (FORM.render)(answer));
            write_xiu_answer(&result, parsed.json, &render, out, err)
        }
        Err(line) => {
            let _ = writeln!(err, "{line}");
            1
        }
    }
}
