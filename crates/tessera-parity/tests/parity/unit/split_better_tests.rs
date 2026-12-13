use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::correct_answer::CorrectAnswer;
use crate::difference::Difference;
use crate::split_better::split_better;

fn fact(id: &str, query: &str, line: &str) -> CorrectAnswer {
    CorrectAnswer {
        id: id.into(), answer: AnswerKey::new("callers", query), under: "mcp-text".into(),
        fields: vec![("name".into(), "main".into()), ("line".into(), line.into())],
    }
}

fn zut_split_better() {
    let key = AnswerKey::new("callers", "x");
    let left: AnswerSet = [(key.clone(), "- main (function) - m.rs:44\n".to_string())].into_iter().collect();
    let right: AnswerSet = [(key.clone(), "- main (function) - m.rs:45\n".to_string())].into_iter().collect();
    let diff = (Difference::MissingRight { key }, Some("unresolved (unresolved references)"));
    for (case, facts, better) in [
        ("shown only right", vec![fact("c1", "x", "45")], Some("better: correct c1")),
        ("second fact shown only right", vec![fact("c1", "x", "44"), fact("c2", "x", "45")], Some("better: correct c2")),
        ("no fact", vec![], None),
        ("fact for another answer", vec![fact("c1", "y", "45")], None),
        ("shown only left", vec![fact("c1", "x", "44")], None),
        ("shown by neither", vec![fact("c1", "x", "46")], None),
        ("shown by both", vec![CorrectAnswer { fields: vec![("name".into(), "main".into())], ..fact("c1", "x", "") }], None),
    ] {
        let (judged, got) = split_better(vec![diff.clone()], &facts, &left, &right);
        match better {
            Some(reason) => {
                assert!(judged.is_empty(), "{case}");
                assert_eq!(got, vec![(diff.0.clone(), reason.to_string())], "{case}");
            }
            None => {
                assert_eq!(judged, vec![diff.clone()], "{case}");
                assert!(got.is_empty(), "{case}");
            }
        }
    }
}

case_table! {
    zut_split_better,
}
