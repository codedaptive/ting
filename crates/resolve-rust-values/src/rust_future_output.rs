//! `rust_future_output`: awaited futures expose their written Output type.

use resolve_rust_tokens::angle_close;
use resolve_rust_tokens::split_rust_top_level;
use resolve_base_cache::owned_captures;
use resolve_rust_types::rust_path_head;
use resolve_rust_types::RustWrittenType;

pub(crate) fn rust_future_output(written: RustWrittenType) -> Option<RustWrittenType> {
    let mut text = written.text.trim().to_string();
    for wrapper in ["Pin", "Box"] {
        if let Some((_, name, args)) = rust_path_head(&text) {
            if name == wrapper {
                text = args;
            }
        }
    }
    if let Some((_, name, args)) = rust_path_head(&text) {
        if matches!(name.as_str(), "BoxFuture" | "LocalBoxFuture") {
            let args: Vec<_> = split_rust_top_level(&args, b',')
                .into_iter()
                .filter(|a| !a.starts_with('\''))
                .map(String::from)
                .collect();
            return (args.len() == 1).then(|| RustWrittenType {
                text: args[0].clone(),
                ..written
            });
        }
    }
    let m = owned_captures(
        r"^(?:impl|dyn)\s+(?:(?:std|core)\s*::\s*future\s*::\s*)?(?:Future|IntoFuture)\s*<",
        &text,
    )?;
    let end = angle_close(text.as_bytes(), m[0].len() - 1, text.len())?;
    let output = split_rust_top_level(text.get(m[0].len()..end)?, b',')
        .into_iter()
        .find_map(|a| {
            owned_captures(r"^\s*Output\s*=\s*([\s\S]+)$", a).map(|m| m[1].trim().to_string())
        })?;
    Some(RustWrittenType {
        text: output,
        ..written
    })
}
