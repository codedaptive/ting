// codechi:test zut
use super::read_settled::read_settled;
use crate::StoreError;

#[derive(Debug, PartialEq)]
enum Expect {
    Value(i64),
    Unsettled(usize),
    Failed(String),
}

fn scripted(values: &[Option<i64>], what: &str) -> impl FnMut() -> Result<i64, StoreError> {
    let mut script = values.to_vec().into_iter();
    let what = what.to_string();
    move || match script.next() {
        Some(Some(value)) => Ok(value),
        _ => Err(StoreError::NotInRegistry { what: what.clone() }),
    }
}

fn outcome(result: Result<i64, StoreError>) -> Expect {
    match result {
        Ok(value) => Expect::Value(value),
        Err(StoreError::RegistryUnsettled { tries }) => Expect::Unsettled(tries),
        Err(StoreError::NotInRegistry { what }) => Expect::Failed(what),
        Err(other) => panic!("unexpected error {other:?}"),
    }
}

#[test]
fn read_settled_rows() {
    let rows: [(&str, Vec<Option<i64>>, Vec<Option<i64>>, Expect); 5] = [
        ("settles at once", vec![Some(5), Some(5)], vec![Some(10)], Expect::Value(10)),
        ("settles on the second try", vec![Some(1), Some(2), Some(2), Some(2)],
            vec![Some(10), Some(20)], Expect::Value(20)),
        ("never settles", vec![Some(1), Some(2), Some(3), Some(4), Some(5), Some(6), Some(7), Some(7)],
            vec![Some(10), Some(20), Some(30), Some(40)], Expect::Unsettled(3)),
        ("revision error", vec![None], vec![Some(10)], Expect::Failed("revision".into())),
        ("state error", vec![Some(1), Some(1)], vec![None], Expect::Failed("state".into())),
    ];
    for (name, revisions, states, expected) in rows {
        let result = read_settled(3, scripted(&revisions, "revision"), scripted(&states, "state"));
        assert_eq!(outcome(result), expected, "{name}");
    }
}
