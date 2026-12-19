use serde_json::Value;

pub(super) fn stale_guidance(text: &str) -> bool {
    const START: &str = "The index layer for ";
    const END: &str = ", so it has no answer yet: call again shortly.";
    if !text.contains(END) {
        return false;
    }
    let message = |line: &str| {
        line.starts_with(START)
            && line.contains(" is being brought up to date over its base's new revision")
            && line.ends_with(END)
    };
    if text.trim_start().starts_with('{') {
        return serde_json::from_str::<Value>(text)
            .is_ok_and(|value| value["message"].as_str().is_some_and(message));
    }
    text.lines().any(message)
}
