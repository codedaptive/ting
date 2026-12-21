use super::grep_cli_args::GrepCliArgs;
use std::slice::Iter;

pub(crate) fn parse_grep_args(args: &[String]) -> Result<Option<GrepCliArgs>, String> {
    let mut parsed = GrepCliArgs::default();
    let mut positional: Vec<&str> = Vec::new();
    let mut help = false;
    let mut unknown = None;
    let mut tokens = args.iter();
    while let Some(arg) = tokens.next() {
        if arg == "--" {
            positional.extend(tokens.map(String::as_str));
            break;
        }
        if !arg.starts_with('-') || arg == "-" {
            positional.push(arg);
            continue;
        }
        let (flag, inline) = match arg.split_once('=') {
            Some((flag, value)) if arg.starts_with("--") => (flag, Some(value)),
            _ => (arg.as_str(), None),
        };
        if matches!(arg.as_str(), "-h" | "--help") {
            help = true;
        } else if !read_search_option(flag, inline, &mut tokens, &mut parsed)? {
            unknown.get_or_insert(arg);
        }
    }
    finish(parsed, help, unknown, &positional)
}

fn read_search_option(
    flag: &str,
    inline: Option<&str>,
    tokens: &mut Iter<'_, String>,
    parsed: &mut GrepCliArgs,
) -> Result<bool, String> {
    match flag {
        "--in" => parsed.in_prefix = Some(value(inline, tokens).ok_or("--in needs a path")?),
        "-p" | "--path" => {
            parsed.project_path = Some(value(inline, tokens).ok_or_else(|| format!("{flag} needs a project root"))?);
        }
        "--fixed" => parsed.fixed = true,
        "-i" | "--ignore-case" => parsed.ignore_case = true,
        "--strict" => parsed.strict = true,
        "--json" => parsed.json = true,
        "--limit" => parsed.limit = Some(read_limit(value(inline, tokens))?),
        _ => return Ok(false),
    }
    Ok(true)
}

fn read_limit(value: Option<String>) -> Result<usize, String> {
    let raw = value.ok_or("--limit needs a number")?;
    raw.parse::<std::num::NonZeroUsize>()
        .map(usize::from)
        .map_err(|_| format!("--limit must be a positive integer, got \"{raw}\"."))
}

fn finish(
    parsed: GrepCliArgs,
    help: bool,
    unknown: Option<&String>,
    positional: &[&str],
) -> Result<Option<GrepCliArgs>, String> {
    match (help, unknown, positional) {
        (true, _, _) => Ok(None),
        (_, Some(arg), _) => Err(format!("unknown option {arg}")),
        (_, _, []) => Err("missing <pattern>".into()),
        (_, _, [pattern]) => Ok(Some(GrepCliArgs { pattern: (*pattern).to_string(), ..parsed })),
        (_, _, many) => Err(format!("one pattern only (got {})", many.len())),
    }
}

fn value(inline: Option<&str>, tokens: &mut Iter<'_, String>) -> Option<String> {
    inline.map(str::to_string).or_else(|| tokens.next().cloned())
}
