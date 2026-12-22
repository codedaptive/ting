use crate::database::search::counter_clock::counter_clock;

pub(super) fn bump_counters_sql(keys: &[&str]) -> String {
    let (start, updated_at) = counter_clock();
    let rows: Vec<String> = keys
        .iter()
        .map(|key| format!("('{}', '{start}', {updated_at})", key.replace('\'', "''")))
        .collect();
    format!(
        "INSERT INTO project_metadata (key, value, updated_at) VALUES {} \
         ON CONFLICT(key) DO UPDATE SET value = CAST(CAST(value AS INTEGER) + 1 AS TEXT), \
         updated_at = excluded.updated_at \
         WHERE CAST(CAST(value AS INTEGER) AS TEXT) = value",
        rows.join(", ")
    )
}
