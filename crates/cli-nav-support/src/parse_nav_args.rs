//! Commander-style parsing from each navigation command's option declarations.

use super::nav_args::NavArgs;
use std::collections::VecDeque;

/// Parses declared flags, short combinations and operands; missing values precede implicit help,
/// which precedes unknown-option and positional validation, matching Commander 14's documented precedence.
pub fn parse_nav_args(
    command: &str,
    args: &[String],
    declarations: &[&str],
    positional_limit: usize,
) -> Result<NavArgs, String> {
    let mut parsed = NavArgs::default();
    let mut args: VecDeque<String> = args.iter().cloned().collect();
    let mut unknown = None;
    let mut help = false;
    let negative_options = declarations
        .iter()
        .flat_map(|d| d.split_whitespace())
        .any(|flag| negative_number(flag.trim_end_matches(',')));
    while let Some(arg) = args.pop_front() {
        if arg == "--" {
            // After an unknown option, Commander also searches tokens beyond `--` for help.
            help |= unknown.is_some() && args.iter().any(|arg| is_help_flag(arg));
            parsed.positionals.extend(args);
            break;
        }
        if !arg.starts_with('-') || arg == "-" || (!negative_options && negative_number(&arg)) {
            parsed.positionals.push(arg);
            continue;
        }
        if let Some(flag) = parse_option(&arg, &mut args, declarations, &mut parsed)? {
            help |= is_help_flag(&flag);
            unknown.get_or_insert(flag);
        }
    }
    // Missing values fail during parsing; implicit help precedes all remaining validation.
    if help {
        parsed
            .options
            .insert("--help".to_string(), "true".to_string());
        return Ok(parsed);
    }
    if let Some(flag) = unknown {
        return Err(format!("error: unknown option '{flag}'"));
    }
    if matches!(command, "callers" | "callees" | "impact") && parsed.positionals.is_empty() {
        return Err("error: missing required argument 'symbol'".to_string());
    }
    if parsed.positionals.len() > positional_limit {
        return Err(format!(
            "error: too many arguments for '{command}'. Expected {positional_limit} {} but got {}.",
            if positional_limit == 1 {
                "argument"
            } else {
                "arguments"
            },
            parsed.positionals.len()
        ));
    }
    Ok(parsed)
}

fn parse_option(
    arg: &str,
    args: &mut VecDeque<String>,
    declarations: &[&str],
    parsed: &mut NavArgs,
) -> Result<Option<String>, String> {
    let long = arg.starts_with("--");
    let (flag, attached) = if long {
        arg.split_once('=')
            .map_or((arg, None), |(flag, value)| (flag, Some(value)))
    } else {
        let end = 1 + arg[1..].chars().next().map_or(0, char::len_utf8);
        (&arg[..end], (!arg[end..].is_empty()).then_some(&arg[end..]))
    };
    let Some(declaration) = declarations.iter().find(|declaration| {
        declaration
            .split_whitespace()
            .any(|word| word.trim_end_matches(',') == flag)
    }) else {
        return Ok(Some(arg.to_string()));
    };
    let value = if declaration.ends_with('>') {
        attached
            .map(String::from)
            .or_else(|| args.pop_front())
            .ok_or_else(|| format!("error: option '{declaration}' argument missing"))?
    } else {
        if let Some(rest) = attached {
            if long {
                return Ok(Some(arg.to_string()));
            }
            args.push_front(format!("-{rest}"));
        }
        "true".to_string()
    };
    let key = declaration
        .split_whitespace()
        .find(|word| word.starts_with("--"))
        .unwrap_or(flag);
    parsed.options.insert(key.to_string(), value);
    Ok(None)
}

/// Commander's negative-number grammar excludes trailing dots, nondecimal forms and non-finite words.
fn negative_number(arg: &str) -> bool {
    let Some(number) = arg.strip_prefix('-') else {
        return false;
    };
    let mantissa = match number.split_once('e') {
        Some((mantissa, exponent)) => {
            if !digits(exponent.strip_prefix(['+', '-']).unwrap_or(exponent)) {
                return false;
            }
            mantissa
        }
        None => number,
    };
    match mantissa.split_once('.') {
        Some((whole, fraction)) => {
            whole.bytes().all(|byte| byte.is_ascii_digit()) && digits(fraction)
        }
        None => digits(mantissa),
    }
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_help_flag(arg: &str) -> bool {
    matches!(arg, "-h" | "--help")
}
