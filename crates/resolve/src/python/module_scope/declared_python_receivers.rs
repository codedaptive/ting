use ::resolve_base::context::ResolutionContext;
use ::serde_json::Value;

pub(super) struct DeclaredCall {
    pub(super) receiver: String,
    pub(super) files: Vec<String>,
}

pub(super) fn declared_python_receivers(ctx: &dyn ResolutionContext) -> Vec<DeclaredCall> {
    let Some(config) = ctx
        .read_file("ccting.json")
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
    else {
        return Vec::new();
    };
    let Some(entries) = config.get("resolve").and_then(Value::as_array) else {
        return Vec::new();
    };
    entries.iter().filter_map(parse_entry).collect()
}

fn parse_entry(entry: &Value) -> Option<DeclaredCall> {
    if entry.get("language")? != "python" {
        return None;
    }
    let receiver = entry.get("call")?.as_str()?.strip_suffix(".<name>")?;
    if receiver.is_empty() || !receiver.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
        return None;
    }
    let files = entry.get("to")?.as_array()?;
    if files.is_empty() {
        return None;
    }
    Some(DeclaredCall {
        receiver: receiver.to_owned(),
        files: files
            .iter()
            .map(|file| file.as_str().filter(|s| s.contains("<name>")).map(str::to_owned))
            .collect::<Option<_>>()?,
    })
}
