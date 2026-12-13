use ::store_schema::{store_schema, STORE_SCHEMA_VERSION};

#[test]
fn zut_migrations_form_a_contiguous_ladder_to_the_current_version() {
    let schema = store_schema();
    assert_eq!(schema.version, STORE_SCHEMA_VERSION);
    let mut steps: Vec<_> = schema.migrations.iter().map(|step| (step.from_version, step.to_version)).collect();
    steps.sort_unstable();
    let expected: Vec<_> = (1..STORE_SCHEMA_VERSION).map(|version| (version, version + 1)).collect();
    assert_eq!(steps, expected);
}
