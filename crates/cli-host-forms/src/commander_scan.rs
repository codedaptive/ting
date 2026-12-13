//! `commander_scan`: Commander 14's token scan over one command's option declarations, returning the options
//! and the positional tokens it read, and whether a declared help option was read.

use super::commander_scan_type::CommanderScan;

/// Reads `args` against `declarations` (commander's `-s, --long <value>` form; one ending in `>` takes a value).
/// A long option takes `--flag=value` or the next token; a short one an attached value (`-l5`) or the next token,
/// whatever it starts with. `--` makes every later token positional, as is a token not starting with `-`, a lone
/// `-` and a negative number. A missing value fails at once; then a declared `--help` read as a switch sets `help`
/// and wins over an unknown option; otherwise the first unknown option is the error, each worded as Commander words
/// it. A switch given a value (`--json=x`) is an unknown option.
pub fn commander_scan<'d>(declarations: &[&'d str], args: &[String]) -> Result<CommanderScan<'d>, String> {
    let mut options = Vec::new();
    let mut positionals = Vec::new();
    let mut unknown: Option<&str> = None;
    let mut help = false;
    let mut tokens = args.iter();
    while let Some(arg) = tokens.next() {
        if arg == "--" {
            positionals.extend(tokens.cloned());
            break;
        }
        if !arg.starts_with('-') || arg == "-" || negative_number(arg) {
            positionals.push(arg.clone());
            continue;
        }
        let (flag, attached) = split_option(arg);
        let declared = declarations
            .iter()
            .find(|declaration| declaration.split_whitespace().any(|word| word.trim_end_matches(',') == flag));
        match declared {
            Some(declaration) if declaration.ends_with('>') => {
                let value = attached
                    .map(str::to_string)
                    .or_else(|| tokens.next().cloned())
                    .ok_or_else(|| format!("error: option '{declaration}' argument missing"))?;
                options.push((*declaration, Some(value)));
            }
            Some(declaration) if attached.is_none() => {
                help |= declaration.split_whitespace().any(|word| word.trim_end_matches(',') == "--help");
                options.push((*declaration, None));
            }
            _ => {
                unknown.get_or_insert(arg);
            }
        }
    }
    match unknown {
        Some(option) if !help => Err(format!("error: unknown option '{option}'")),
        _ => Ok(CommanderScan { options, positionals, help }),
    }
}

/// A long option split at its first `=`; a short one after its first character, the rest its attached value.
fn split_option(arg: &str) -> (&str, Option<&str>) {
    if arg.starts_with("--") {
        return arg.split_once('=').map_or((arg, None), |(flag, value)| (flag, Some(value)));
    }
    let end = 1 + arg[1..].chars().next().map_or(0, char::len_utf8);
    (&arg[..end], Some(&arg[end..]).filter(|rest| !rest.is_empty()))
}

/// Commander's negative-number operand, `-\d*\.?\d+(e[+-]?\d+)?`: no declaration here looks like one, so such a
/// token is a positional.
fn negative_number(arg: &str) -> bool {
    let Some(number) = arg.strip_prefix('-') else {
        return false;
    };
    let (mantissa, exponent) = number.split_once('e').map_or((number, None), |(m, e)| (m, Some(e)));
    let (whole, fraction) = mantissa.split_once('.').unwrap_or(("", mantissa));
    let exponent_ok = exponent.is_none_or(|e| digits(e.strip_prefix(['+', '-']).unwrap_or(e)));
    whole.bytes().all(|byte| byte.is_ascii_digit()) && digits(fraction) && exponent_ok
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}
