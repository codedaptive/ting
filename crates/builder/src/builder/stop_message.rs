use super::job_deadline_limit::JobDeadline;
use super::kind_name::kind_name;
use crate::JobKind;

pub(super) fn stop_message(kind: JobKind, deadline: &JobDeadline) -> String {
    let ms = deadline.limit.as_millis();
    let limit = if ms % 60_000 == 0 {
        format!("{} minutes", ms / 60_000)
    } else {
        format!("{ms} ms")
    };
    let next = match kind {
        JobKind::Open => "the next open continues the layer from its kept work",
        _ => "the next sync finishes its work",
    };
    format!(
        "{} job stopped at its deadline of {limit} ({}); {next}",
        kind_name(kind), deadline.setting
    )
}
