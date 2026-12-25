use super::project_args::ProjectArgs;
use super::project_help::project_help;

const SUBCOMMANDS: [&str; 6] = ["list", "seed", "register", "pin", "unpin", "remove"];

struct Pass {
    operands: Vec<String>,
    unknown: Vec<String>,
    json: bool,
    has_base: bool,
    value_error: Option<String>,
}

pub(crate) fn parse_project_args(args: &[String]) -> ProjectArgs {
    let top = parse_options(args, None);
    let first = top.operands.first().map(String::as_str);
    match first {
        Some(leaf) if SUBCOMMANDS.contains(&leaf) => return parse_leaf(leaf, &top.operands[1..], &top.unknown),
        Some("help") => return help_command(top.operands.get(1).map(String::as_str)),
        _ => {}
    }
    if top.unknown.iter().any(|arg| is_help(arg)) {
        return ProjectArgs::Help(project_help(None));
    }
    match (first, top.unknown.first()) {
        (Some(name), _) => ProjectArgs::Fail(format!("error: unknown command '{name}'\n")),
        (None, Some(option)) => ProjectArgs::Fail(format!("error: unknown option '{option}'\n")),
        (None, None) => ProjectArgs::Fail(project_help(None)),
    }
}

fn help_command(name: Option<&str>) -> ProjectArgs {
    match name {
        None => ProjectArgs::Help(project_help(None)),
        Some(name) if SUBCOMMANDS.contains(&name) => ProjectArgs::Help(project_help(Some(name))),
        Some(_) => ProjectArgs::Fail(project_help(None)),
    }
}

fn parse_leaf(name: &str, operands: &[String], unknown: &[String]) -> ProjectArgs {
    let pass = parse_options(unknown, Some(name));
    let operands: Vec<_> = operands.iter().chain(&pass.operands).collect();
    if pass.unknown.iter().any(|arg| is_help(arg)) {
        return ProjectArgs::Help(project_help(Some(name)));
    }
    if let Some(error) = pass.value_error {
        return ProjectArgs::Fail(error);
    }
    if let Some(option) = pass.unknown.first() {
        return ProjectArgs::Fail(format!("error: unknown option '{option}'\n"));
    }
    let expected = usize::from(name != "list");
    let count = operands.len();
    if count < expected {
        let argument = if name == "register" { "folder" } else { "path" };
        return ProjectArgs::Fail(format!("error: missing required argument '{argument}'\n"));
    }
    if count > expected {
        let plural = if expected == 1 { "" } else { "s" };
        return ProjectArgs::Fail(format!(
            "error: too many arguments for '{name}'. Expected {expected} argument{plural} but got {count}.\n"
        ));
    }
    match name {
        "register" if !pass.has_base => {
            ProjectArgs::Fail("error: required option '--base <base>' not specified\n".into())
        }
        "seed" | "register" | "pin" | "unpin" => ProjectArgs::Register,
        "remove" => ProjectArgs::Remove(operands[0].clone()),
        _ => ProjectArgs::List { json: pass.json },
    }
}

fn parse_options(tokens: &[String], leaf: Option<&str>) -> Pass {
    let mut pass = Pass {
        operands: Vec::new(),
        unknown: Vec::new(),
        json: false,
        has_base: false,
        value_error: None,
    };
    let mut to_unknown = false;
    let mut rest: Vec<String> = tokens.iter().rev().cloned().collect();
    while let Some(arg) = rest.pop() {
        if arg == "--" {
            if to_unknown {
                pass.unknown.push(arg);
            }
            let dest = if to_unknown { &mut pass.unknown } else { &mut pass.operands };
            dest.extend(rest.drain(..).rev());
            break;
        }
        if take_option(&mut pass, leaf, &arg, &mut rest) {
            continue;
        }
        to_unknown |= arg.len() > 1 && arg.starts_with('-') && !(leaf.is_some() && is_negative_number(&arg));
        if to_unknown { pass.unknown.push(arg) } else { pass.operands.push(arg) }
    }
    pass
}

fn take_option(pass: &mut Pass, leaf: Option<&str>, arg: &str, rest: &mut Vec<String>) -> bool {
    match leaf {
        Some("list") if arg == "--json" || arg.starts_with("-j") => {
            pass.json = true;
            if let Some(suffix) = arg.strip_prefix("-j").filter(|s| !s.is_empty()) {
                rest.push(format!("-{suffix}"));
            }
            true
        }
        Some("register") => take_value_option(pass, arg, rest),
        _ => false,
    }
}

fn take_value_option(pass: &mut Pass, arg: &str, rest: &mut Vec<String>) -> bool {
    let (given, inline) = arg.split_once('=').map_or((arg, None), |(name, value)| (name, Some(value.to_string())));
    let Some(name) = ["--base", "--kind"].into_iter().find(|known| *known == given) else { return false };
    let label = format!("{name} <{}>", &name[2..]);
    let value = inline.or_else(|| rest.pop_if(|next| !is_help(next)));
    let error = match (name, value.as_deref()) {
        (_, None) => Some(format!("error: option '{label}' argument missing\n")),
        ("--base", Some(_)) => {
            pass.has_base = true;
            None
        }
        (_, Some("overlay" | "index")) => None,
        (_, Some(kind)) => Some(format!(
            "error: option '{label}' argument '{kind}' is invalid. Allowed choices are overlay, index.\n"
        )),
    };
    pass.value_error = pass.value_error.take().or(error);
    true
}

fn is_help(arg: &str) -> bool {
    arg == "-h" || arg == "--help"
}

fn is_negative_number(arg: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let Some(number) = arg.strip_prefix('-') else { return false };
    let (mantissa, exponent) = match number.split_once('e') {
        Some((mantissa, exponent)) => (mantissa, Some(exponent)),
        None => (number, None),
    };
    let mantissa_ok = match mantissa.split_once('.') {
        Some((whole, fraction)) => (whole.is_empty() || digits(whole)) && digits(fraction),
        None => digits(mantissa),
    };
    let exponent_ok = exponent.is_none_or(|e| digits(e.strip_prefix(['+', '-']).unwrap_or(e)));
    mantissa_ok && exponent_ok
}
