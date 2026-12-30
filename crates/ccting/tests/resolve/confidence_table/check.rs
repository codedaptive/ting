//! `check`: runs every row of a table and reports the misses together.

use super::row::Row;

/// Runs every row through `found` and fails once, listing each row whose edges of its strategy are not exactly one
/// edge's worth of its value. An edge of another strategy to the same target (a handler named as a function value
/// beside its framework edge) is another row's case and is not counted here.
pub fn check(rows: &[Row], found: impl Fn(&Row) -> Vec<(f64, String)>) {
    let misses: Vec<String> = rows
        .iter()
        .filter_map(|row| {
            let seen = found(row);
            let values: Vec<f64> = seen.iter().filter(|(_, by)| by == row.by).map(|(v, _)| *v).collect();
            (values != [row.value]).then(|| {
                format!(
                    "{} / {}: want {} {} (fork {}, rust {}), saw {seen:?}",
                    row.method, row.case, row.value, row.by, row.fork, row.rust
                )
            })
        })
        .collect();
    assert!(misses.is_empty(), "{} of {} rows missed:\n{}", misses.len(), rows.len(), misses.join("\n"));
}
