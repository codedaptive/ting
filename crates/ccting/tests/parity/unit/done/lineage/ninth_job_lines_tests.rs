// codechi:test zut
use crate::done::lineage::ninth_job_lines;

const ROOT: &str = "/w/run/levels/8-request";

#[test]
fn zut_ninth_job_lines() {
    let start = "2026-12-24T03:00:01.000Z job start index /w/run/levels/8-request";
    let end = "2026-12-24T03:00:02.000Z job end index /private/w/run/levels/8-request ok";
    let other = "2026-12-24T03:00:00.000Z job end index /w/run/levels/7-l7 ok";
    let fault = "2026-12-24T03:00:03.000Z tool fault index /w/run/levels/8-request: boom";
    for (case, log, root, want) in [
        ("a start line on the root among another level's", format!("{other}\n{start}\n"), ROOT, vec![start]),
        ("an end line under /private, the root with a trailing slash", format!("{end}\n"), "/w/run/levels/8-request/", vec![end]),
        ("a job line for another level only", format!("{other}\n"), ROOT, vec![]),
        ("a fault line on the root", format!("{fault}\n"), ROOT, vec![]),
    ] {
        assert_eq!(ninth_job_lines(&log, root), want, "{case}");
    }
}
