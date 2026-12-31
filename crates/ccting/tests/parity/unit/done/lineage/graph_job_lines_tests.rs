// codechi:test zut
use crate::done::lineage::graph_job_lines;

const PARENT: &str = "/var/run/levels/2-sub-zone";

#[test]
fn graph_job_lines_sorts_job_lines() {
    let prepare = "2026-12-24T03:00:01.000Z job start prepare-graph /var/run/state/graphs/abc";
    let prepare_end = "2026-12-24T03:00:02.000Z job end prepare-graph /var/run/state/graphs/abc ok";
    let own = "2026-12-24T03:00:03.000Z job start sync /private/var/run/levels/2-sub-zone";
    let child = "2026-12-24T03:00:04.000Z job start watch-sync /var/run/levels/3-request";
    let cold = "2026-12-24T03:00:05.000Z job start cold-build /var/run/levels/2-sub-zone";
    let root_graph = "2026-12-24T03:00:06.000Z job start build-root-graph /var/run/levels/2-sub-zone";
    let clean = "2026-12-24T03:00:07.000Z job start maintain-clean-up /var/run/levels/2-sub-zone";
    let catch_up = "2026-12-24T03:00:08.000Z job start catch-up /var/run/levels/2-sub-zone";
    let rows: [(&str, String, &str, (Vec<&str>, Vec<&str>, Vec<&str>)); 7] = [
        (
            "a prepare-graph start and its end",
            format!("{prepare}\n{prepare_end}\n"),
            PARENT,
            (vec![prepare], vec![], vec![]),
        ),
        (
            "a sync of the parent under /private, the parent with a trailing slash",
            format!("{own}\n"),
            "/var/run/levels/2-sub-zone/",
            (vec![], vec![own], vec![]),
        ),
        ("a watch-sync of the child", format!("{child}\n"), PARENT, (vec![], vec![], vec![child])),
        ("a cold-build of the parent", format!("{cold}\n"), PARENT, (vec![], vec![], vec![cold])),
        (
            "a catch-up of the parent",
            format!("{catch_up}\n"),
            PARENT,
            (vec![], vec![], vec![catch_up]),
        ),
        (
            "build-root-graph and maintain-clean-up",
            format!("{root_graph}\n{clean}\n"),
            PARENT,
            (vec![], vec![], vec![]),
        ),
        ("an empty log", String::new(), PARENT, (vec![], vec![], vec![])),
    ];
    let mut failed = Vec::new();
    for (name, log, parent, (prepare_want, own_want, fault_want)) in rows {
        let (prepare_got, own_got, fault_got) = graph_job_lines(&log, parent);
        if prepare_got != prepare_want || own_got != own_want || fault_got != fault_want {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failing rows: {failed:?}");
}
