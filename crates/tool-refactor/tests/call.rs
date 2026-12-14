use index_data::units::{UnitIndex, Units};
use serde_json::json;
use tool_refactor::answer;

#[test]
fn selection_and_errors() {
    let mut facts = Units::default();
    for (a, b) in [("app", "b"), ("b", "c"), ("c", "d"), ("d", "io")] {
        facts.dependencies.entry(a.into()).or_default().insert(b.into());
    }
    for (args, total) in [
        (json!({}), 1),
        (json!({"units":["io"]}), 0),
        (json!({"units":["app"],"all":true}), 1),
    ] {
        let value = answer(
            args.as_object().unwrap(),
            || Ok(facts.clone()),
            |units| {
                Ok(UnitIndex {
                    units,
                    ..Default::default()
                })
            },
        )
        .unwrap();
        assert_eq!(value["total"], total);
    }
    for args in [json!({"units":""}), json!({"units":[" "]}), json!({"all":1})] {
        assert!(answer(args.as_object().unwrap(), || panic!(), |_| panic!()).is_err());
    }
}

#[test]
fn read_errors() {
    let args = Default::default();
    assert_eq!(
        answer(&args, || Err("units".into()), |_| panic!()).unwrap_err(),
        "units"
    );
    assert_eq!(
        answer(&args, || Ok(Units::default()), |_| Err("edges".into())).unwrap_err(),
        "edges"
    );
}
