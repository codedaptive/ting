//! The fork's defaultLogger console.warn envelope, including its single context argument's format substitutions,
//! under Ting's own `[Ting]` prefix.

use std::path::Path;

use super::inspect_config_string::inspect_config_context;
use super::quote_json_string::quote_json_string;

/// Render a settings warning with its file and optional error context.
pub fn config_warning(file: &Path, message: &str, error: Option<&str>) -> String {
    let file = file.to_string_lossy();
    let context = inspect_config_context(&file, error);
    let mut out = String::from("[Ting] ");
    let mut chars = message.chars();
    let mut consumed = false;
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let Some(specifier) = chars.next() else {
            out.push('%');
            break;
        };
        if specifier == '%' {
            out.push('%');
            continue;
        }
        if !consumed {
            if let Some(replacement) = substitute_context(specifier, &context, &file, error) {
                out.push_str(&replacement);
                consumed = true;
                continue;
            }
        }
        out.push('%');
        out.push(specifier);
    }
    if !consumed {
        out.push(' ');
        out.push_str(&context);
    }
    out
}

fn substitute_context(specifier: char, context: &str, file: &str, error: Option<&str>) -> Option<String> {
    match specifier {
        's' | 'o' | 'O' => Some(context.into()),
        'd' | 'i' | 'f' => Some("NaN".into()),
        'j' => Some(compact_context(file, error)),
        'c' => Some(String::new()),
        _ => None,
    }
}

fn compact_context(file: &str, error: Option<&str>) -> String {
    let mut out = format!(
        "{{\"file\":{}",
        quote_json_string(&file.encode_utf16().collect::<Vec<_>>())
    );
    if let Some(error) = error {
        out.push_str(&format!(
            ",\"error\":{}",
            quote_json_string(&error.encode_utf16().collect::<Vec<_>>())
        ));
    }
    out.push('}');
    out
}
