#[test]
fn structural_facts_version() {
    use shared_model::facts::{FunctionFacts, FUNCTION_FACTS_VERSION};
    let facts = FunctionFacts {
        version: FUNCTION_FACTS_VERSION,
        body: Some(("hash".into(),25)),
        forwarded: Some(4),
        ..Default::default()
    };
    let mut value = serde_json::to_value(facts).unwrap();
    let stored: FunctionFacts = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(stored.version, FUNCTION_FACTS_VERSION);
    assert_eq!(stored.body, Some(("hash".into(),25)));
    assert_eq!(stored.forwarded, Some(4));
    value.as_object_mut().unwrap().remove("version");
    assert!(serde_json::from_value::<FunctionFacts>(value).is_err());
}

#[test]
fn optional_public_types() {
    use shared_model::facts::FileFacts;
    let mut facts = FileFacts::default();
    let old = serde_json::to_value(&facts).unwrap();
    assert!(old.get("public_types").is_none());
    assert!(serde_json::from_value::<FileFacts>(old).unwrap().public_types.is_empty());
    facts.public_types.insert("Item".into());
    let value = serde_json::to_value(&facts).unwrap();
    assert_eq!(serde_json::from_value::<FileFacts>(value).unwrap().public_types, facts.public_types);
}
