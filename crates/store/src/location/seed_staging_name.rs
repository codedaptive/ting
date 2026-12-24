use super::DATABASE_FILENAME;

pub fn seed_staging_name(pid: u32, tag: &str) -> String {
    format!("{DATABASE_FILENAME}.seed-{pid}-{tag}.tmp")
}
