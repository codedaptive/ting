use crate::database::search::counter_clock::counter_clock;

pub(super) fn bump_counters_sql(keys: &[&str], when: &str) -> String {
    let (start, updated_at) = counter_clock();
    let quoted: Vec<String> = keys
        .iter()
        .map(|key| format!("'{}'", key.replace('\'', "''")))
        .collect();
    format!(
        "DROP TABLE IF EXISTS temp.cold_counter_check; \
         CREATE TEMP TABLE cold_counter_check (value TEXT, CONSTRAINT decimal_counter CHECK (\
             value IS NOT NULL AND CAST(value AS INTEGER) >= 0 \
             AND CAST(CAST(value AS INTEGER) AS TEXT) = value)); \
         INSERT INTO temp.cold_counter_check \
         SELECT value FROM main.project_metadata WHERE key IN ({}); \
         DROP TABLE temp.cold_counter_check; \
         INSERT INTO main.project_metadata (key, value, updated_at) \
         SELECT column1, '{start}', {updated_at} FROM (VALUES ({})) WHERE {when} \
         ON CONFLICT(key) DO UPDATE SET value = CAST(CAST(value AS INTEGER) + 1 AS TEXT), \
         updated_at = excluded.updated_at",
        quoted.join(", "),
        quoted.join("), (")
    )
}
