use super::declared_python_receivers;
use ::resolve_base::context::MemoryContext;

#[test]
fn zut_declared_python_receivers() {
    let config = r#"{"resolve":[
        {"language":"python","call":"host.<name>","to":["bin/land_v55/**/<name>.py","share/<name>.py"]},
        {"language":"other","call":"other.<name>","to":["<name>.py"]},
        {"language":"python","call":"host.sub.<name>","to":["<name>.py"]},
        {"language":"python","call":"bad.<name>","to":["<name>.py","missing.py"]},
        {"language":"python","call":"api_2.<name>","to":["lib/<name>.py"]}
    ]}"#;
    for (input, expected) in [
        (None, vec![]),
        (Some("{"), vec![]),
        (Some(config), vec![
            ("host", vec!["bin/land_v55/**/<name>.py", "share/<name>.py"]),
            ("api_2", vec!["lib/<name>.py"]),
        ]),
    ] {
        let mut ctx = MemoryContext::default();
        if let Some(text) = input {
            ctx.add_disk_file("ccting.json", text);
        }
        let entries = declared_python_receivers(&ctx);
        let actual: Vec<_> = entries.iter().map(|entry| {
            (entry.receiver.as_str(), entry.files.iter().map(String::as_str).collect::<Vec<_>>())
        }).collect();
        assert_eq!(actual, expected, "{input:?}");
    }
}
