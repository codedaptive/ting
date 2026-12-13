use super::{Pass, ProjectKind};

/// Commander's `parseOptions` over `tokens` for the leaf named `leaf`, or for the project level when None. A leaf
/// takes a negative number as an operand (a command with subcommands takes it as an option); `list` declares
/// `-j`/`--json` and `register` its value options. A declared option is consumed even after an unknown one.
pub(super) fn parse_options(tokens: &[String], leaf: Option<&str>) -> Pass {
    let mut pass = Pass {
        operands: Vec::new(),
        unknown: Vec::new(),
        json: false,
        base: None,
        kind: ProjectKind::Overlay,
        value_error: None,
    };
    let json_declared = leaf == Some("list");
    let mut to_unknown = false;
    let mut rest: Vec<String> = tokens.iter().rev().cloned().collect();
    while let Some(arg) = rest.pop() {
        if arg == "--" {
            // Ends option parsing; the marker itself is kept only on the unknown list, for the leaf's own pass.
            if to_unknown {
                pass.unknown.push(arg);
            }
            let dest = if to_unknown { &mut pass.unknown } else { &mut pass.operands };
            dest.extend(rest.drain(..).rev());
            break;
        }
        if json_declared && (arg == "-j" || arg == "--json") {
            pass.json = true;
            continue;
        }
        if json_declared && arg.len() > 2 && arg.starts_with("-j") {
            // A short group such as `-jX`: `-j` is taken and the rest is read again as `-X`.
            pass.json = true;
            rest.push(format!("-{}", &arg[2..]));
            continue;
        }
        if leaf == Some("register") && take_value_option(&mut pass, &arg, &mut rest) {
            continue;
        }
        to_unknown |= arg.len() > 1 && arg.starts_with('-') && !(leaf.is_some() && is_negative_number(&arg));
        if to_unknown { pass.unknown.push(arg) } else { pass.operands.push(arg) }
    }
    pass
}

/// `register`'s `--base` or `--kind`, as `--name V` or `--name=V` (`rest` holds the tokens after `arg`, last
/// first), set on `pass`; false when `arg` names neither. The value is the next token whatever it starts with,
/// except help, which leaves it missing. A repeated option's last value wins; the first missing or invalid value is
/// kept as the leaf's error.
fn take_value_option(pass: &mut Pass, arg: &str, rest: &mut Vec<String>) -> bool {
    let (given, inline) = arg.split_once('=').map_or((arg, None), |(name, value)| (name, Some(value.to_string())));
    let Some(name) = ["--base", "--kind"].into_iter().find(|known| *known == given) else { return false };
    let label = format!("{name} <{}>", &name[2..]);
    let value = inline.or_else(|| rest.pop_if(|next| !is_help(next)));
    let error = match (name, value.as_deref()) {
        (_, None) => Some(format!("error: option '{label}' argument missing\n")),
        ("--base", Some(_)) => {
            pass.base = value.clone();
            None
        }
        (_, Some("overlay")) => {
            pass.kind = ProjectKind::Overlay;
            None
        }
        (_, Some("index")) => {
            pass.kind = ProjectKind::Index;
            None
        }
        (_, Some(kind)) => Some(format!(
            "error: option '{label}' argument '{kind}' is invalid. Allowed choices are overlay, index.\n"
        )),
    };
    pass.value_error = pass.value_error.take().or(error);
    true
}

pub(super) fn is_help(arg: &str) -> bool {
    arg == "-h" || arg == "--help"
}

/// Commander's negative number, `^-(\d+|\d*\.\d+)(e[+-]?\d+)?$`.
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
