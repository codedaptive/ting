use crate::done::xiu::review_items;
use crate::done::xiu::{XiuOutcome, XiuOwner};

fn zut_review_items() {
    let got: Vec<_> = review_items().into_iter().map(|verdict| (verdict.id, verdict.spec_line)).collect();
    let want = [
        ("A3-same-parser", ":17"),
        ("A4-watcher", ":18"),
        ("B1-test-name-unverified", ":24-25"),
        ("B2-from-outside", ":29"),
        ("B3-sets", ":31"),
        ("C-python", ":33, :35"),
        ("C3-side-effects", ":39"),
        ("N-no-record", ":44"),
        ("N-names", ":5"),
    ];
    assert_eq!(got, want.map(|(id, line)| (id.to_string(), line)));
    assert!(review_items().iter().all(|verdict| verdict.outcome == XiuOutcome::ByReview && verdict.owner == XiuOwner::Nobody));
}

case_table! {
    zut_review_items,
}
