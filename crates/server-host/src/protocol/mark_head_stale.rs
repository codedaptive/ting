use ::tool_support::completeness::{
    completeness_json, index_block_start, Completeness, CompletenessReason, ReasonKind,
};
use serde_json::{json, Deserializer, Map, Value};

const MISSING: &str = "May be missing edges: ";

pub(super) fn mark_head_stale(text: &mut String, detail: &str) {
    if text.trim_start().starts_with('{') && mark_json(text, detail).is_some() {
        return;
    }
    let start = index_block_start(text);
    let body = match start {
        Some(index) => text[..index].strip_suffix('\n').unwrap_or(&text[..index]),
        None => text.trim_end_matches('\n'),
    };
    let end = body.len();
    let last = body.rsplit('\n').next().unwrap_or_default();
    if last == "Complete." {
        text.replace_range(end - last.len()..end, &format!("{MISSING}{detail}"));
    } else if last.starts_with(MISSING) {
        text.insert_str(end, &format!("; {detail}"));
    } else if let Some(index) = start {
        text.insert_str(index, &format!("{MISSING}{detail}\n"));
    } else {
        text.push_str(&format!("\n{MISSING}{detail}"));
    }
}

fn mark_json(text: &mut String, detail: &str) -> Option<()> {
    let start = text.len() - text.trim_start().len();
    let mut values = Deserializer::from_str(&text[start..]).into_iter::<Value>();
    let Value::Object(mut object) = values.next()?.ok()? else {
        return None;
    };
    let end = start + values.byte_offset();
    if let Some(completeness) = object.get_mut("completeness").filter(|value| value.is_object()) {
        add_stale_reason(completeness, detail);
    } else {
        insert_completeness(&mut object, detail);
    }
    let marked = if text[start..end].contains('\n') {
        serde_json::to_string_pretty(&object)
    } else {
        serde_json::to_string(&object)
    };
    text.replace_range(start..end, &marked.ok()?);
    Some(())
}

fn add_stale_reason(completeness: &mut Value, detail: &str) {
    let stale = json!({"kind": ReasonKind::Stale.as_str(), "detail": detail});
    completeness["complete"] = Value::Bool(false);
    let Some(reasons) = completeness["reasons"].as_array_mut() else {
        completeness["reasons"] = Value::Array(vec![stale]);
        return;
    };
    let later = [ReasonKind::CutShort, ReasonKind::IncompleteIndex, ReasonKind::NotRun];
    let position = reasons
        .iter()
        .position(|reason| later.iter().any(|kind| reason["kind"] == kind.as_str()))
        .unwrap_or(reasons.len());
    reasons.insert(position, stale);
}

fn insert_completeness(object: &mut Map<String, Value>, detail: &str) {
    let completeness = completeness_json(&Completeness {
        reasons: vec![CompletenessReason {
            kind: ReasonKind::Stale,
            detail: detail.to_string(),
        }],
        ..Default::default()
    });
    let position = object.keys().position(|key| key == "indexState").unwrap_or(object.len());
    let mut fields = std::mem::take(object).into_iter();
    object.extend(fields.by_ref().take(position));
    object.insert("completeness".into(), completeness);
    object.extend(fields);
}
