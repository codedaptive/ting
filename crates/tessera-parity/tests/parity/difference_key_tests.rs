use crate::answer_key::AnswerKey;
use crate::difference::Difference;

fn key_is_the_answer_named_by_every_kind() {
    let k = AnswerKey::new("status", "text");
    let kinds = [
        Difference::Differs {
            key: k.clone(),
            line: 1,
            left: String::new(),
            right: "x".into(),
        },
        Difference::MissingLeft { key: k.clone() },
        Difference::MissingRight { key: k.clone() },
    ];
    for d in &kinds {
        assert_eq!(d.key(), &k);
    }
}

case_table! {
    key_is_the_answer_named_by_every_kind,
}
