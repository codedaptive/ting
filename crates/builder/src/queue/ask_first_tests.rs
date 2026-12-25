// codechi:test zut
use std::collections::{HashMap, HashSet};

use super::ask_first::ask_first;
use super::jobs_ahead::jobs_ahead;
use super::pick_next::pick_next;
use super::queue_test_support::job;
use super::{JobKind::*, Lane, QueuedJob, Runner};

fn stamps(waiting: &[QueuedJob]) -> HashMap<String, (i64, i32)> {
    waiting.iter().zip(1..).map(|(job, n)| (job.id.clone(), (n, 0))).collect()
}

fn ids(waiting: &[QueuedJob]) -> Vec<&str> {
    waiting.iter().map(|job| job.id.as_str()).collect()
}

fn ask(waiting: &mut [QueuedJob], asked: &mut HashSet<String>, at: &HashMap<String, (i64, i32)>, root: &str) {
    ask_first(waiting, asked, at, &HashMap::new(), &HashMap::new(), |job| job.root == root);
}

fn overlay(root: &str) -> Runner {
    Runner { repo: "/repo".into(), lane: Lane::Overlay, root: root.into(), folder: None }
}

fn layers(count: usize) -> Vec<QueuedJob> {
    (0..count).map(|n| job(&format!("layer-{n}"), Open, &format!("/layer-{n}"))).collect()
}

#[test]
fn an_asked_join_runs_next_on_its_own_layer_beside_137_other_layers() {
    let mut waiting = layers(137);
    waiting.push(job("join", Open, "/join"));
    let at = stamps(&waiting);
    let runners: HashMap<_, _> = waiting.iter().map(|job| (job.id.clone(), overlay(&job.root))).collect();
    assert_eq!(jobs_ahead(&waiting, &[], &runners, waiting.len(), "join"), Some(0));
    ask(&mut waiting, &mut HashSet::new(), &at, "/join");
    assert_eq!(waiting[0].id, "join");
    assert_eq!(pick_next(&waiting, &[], &runners, &overlay("/join"), 0, 2, |_| false), Some(0));
    for (id, ahead) in [("join", 0), ("layer-0", 0), ("layer-136", 0)] {
        assert_eq!(jobs_ahead(&waiting, &[], &runners, waiting.len(), id), Some(ahead), "{id}");
    }
}

#[test]
fn each_group_keeps_queue_order() {
    for (asks, expected) in [
        (vec!["/d"], vec!["d", "a", "b", "c", "e"]),
        (vec!["/d", "/b"], vec!["b", "d", "a", "c", "e"]),
        (vec!["/e", "/a"], vec!["a", "e", "b", "c", "d"]),
        (vec![], vec!["a", "b", "c", "d", "e"]),
    ] {
        let mut waiting: Vec<_> = ["a", "b", "c", "d", "e"].iter().map(|id| job(id, Open, &format!("/{id}"))).collect();
        let at = stamps(&waiting);
        let mut asked = HashSet::new();
        for root in &asks {
            ask(&mut waiting, &mut asked, &at, root);
        }
        assert_eq!(ids(&waiting), expected, "{asks:?}");
    }
}

#[test]
fn asking_twice_keeps_the_first_place() {
    let mut waiting: Vec<_> = ["a", "b", "c", "d"].iter().map(|id| job(id, Open, &format!("/{id}"))).collect();
    let at = stamps(&waiting);
    let mut asked = HashSet::new();
    for (root, expected) in [
        ("/c", ["c", "a", "b", "d"]),
        ("/d", ["c", "d", "a", "b"]),
        ("/d", ["c", "d", "a", "b"]),
        ("/c", ["c", "d", "a", "b"]),
    ] {
        ask(&mut waiting, &mut asked, &at, root);
        assert_eq!(ids(&waiting), expected, "{root}");
    }
}

#[test]
fn a_running_job_is_not_preempted() {
    let running = vec![job("join-open", Open, "/join")];
    let mut waiting = layers(3);
    waiting.push(job("join-catch-up", CatchUp, "/join"));
    let at = stamps(&waiting);
    let runners: HashMap<_, _> = waiting.iter().chain(&running).map(|job| (job.id.clone(), overlay(&job.root))).collect();
    ask(&mut waiting, &mut HashSet::new(), &at, "/join");
    assert_eq!(ids(&waiting), ["join-catch-up", "layer-0", "layer-1", "layer-2"]);
    assert_eq!(pick_next(&waiting, &running, &runners, &overlay("/join"), 0, 2, |_| false), None);
    assert_eq!(pick_next(&waiting, &running, &runners, &overlay("/layer-0"), 0, 2, |_| false), Some(1));
}

#[test]
fn what_an_asked_layer_waits_for_is_asked_too() {
    let base = Runner { repo: "/repo".into(), lane: Lane::Base, root: "/base".into(), folder: None };
    let mut waiting = vec![
        job("sibling", Sync, "/sibling"),
        QueuedJob { folder: Some("alt".into()), ..job("base-alt", ColdBuild, "/base") },
        job("base", ColdBuild, "/base"),
        job("layer", Open, "/layer"),
    ];
    let at = stamps(&waiting);
    let runners: HashMap<_, _> = waiting
        .iter()
        .map(|job| (job.id.clone(), if job.id == "layer" {
            overlay(&job.root)
        } else {
            Runner { root: job.root.clone(), folder: job.folder.clone(), ..base.clone() }
        }))
        .collect();
    let bases = HashMap::from([("layer".to_string(), "/base".to_string())]);
    ask_first(&mut waiting, &mut HashSet::new(), &at, &bases, &HashMap::new(), |job| job.root == "/layer");
    assert_eq!(ids(&waiting), ["base", "layer", "sibling", "base-alt"]);
    assert_eq!(pick_next(&waiting, &[], &runners, &base, 0, 2, |_| false).map(|i| waiting[i].id.as_str()), Some("base"));
}

#[test]
fn cold_build_slots_go_to_asked_builds_first() {
    let runner = |root: &str| Runner { repo: root.into(), lane: Lane::Base, root: root.into(), folder: None };
    let running = vec![job("x", ColdBuild, "/x"), job("y", ColdBuild, "/y")];
    let mut waiting = vec![job("c", ColdBuild, "/c"), job("a", ColdBuild, "/a")];
    let at = stamps(&waiting);
    let runners: HashMap<_, _> = waiting.iter().chain(&running).map(|job| (job.id.clone(), runner(&job.root))).collect();
    let pick = |waiting: &[QueuedJob], root: &str| pick_next(waiting, &running, &runners, &runner(root), 0, 2, |_| false);
    assert_eq!((pick(&waiting, "/a"), pick(&waiting, "/c")), (None, Some(0)));
    ask(&mut waiting, &mut HashSet::new(), &at, "/a");
    assert_eq!((pick(&waiting, "/a"), pick(&waiting, "/c")), (Some(0), None));
}

#[test]
fn an_answered_ask_outlasts_its_caller_until_the_job_starts_or_is_cancelled() {
    let mut waiting = layers(3);
    waiting.push(job("asked", Open, "/asked"));
    let mut at = stamps(&waiting);
    let mut runners: HashMap<_, _> = waiting.iter().map(|job| (job.id.clone(), overlay(&job.root))).collect();
    let mut asked = HashSet::new();
    ask(&mut waiting, &mut asked, &at, "/asked");
    waiting.push(job("late", Open, "/late"));
    at.insert("late".into(), (99, 0));
    runners.insert("late".into(), overlay("/late"));
    ask_first(&mut waiting, &mut asked, &at, &HashMap::new(), &HashMap::new(), |_| false);
    assert_eq!(ids(&waiting), ["asked", "layer-0", "layer-1", "layer-2", "late"]);
    assert_eq!(pick_next(&waiting, &[], &runners, &overlay("/asked"), 0, 2, |_| false).map(|i| waiting[i].id.as_str()), Some("asked"));
    let started = waiting.remove(0);
    ask_first(&mut waiting, &mut asked, &at, &HashMap::new(), &HashMap::new(), |_| false);
    assert!(asked.is_empty(), "the mark ends when the job starts");
    waiting.push(started);
    ask_first(&mut waiting, &mut asked, &at, &HashMap::new(), &HashMap::new(), |_| false);
    assert_eq!(ids(&waiting), ["layer-0", "layer-1", "layer-2", "late", "asked"]);
    ask(&mut waiting, &mut asked, &at, "/late");
    waiting.retain(|job| job.id != "late");
    ask_first(&mut waiting, &mut asked, &at, &HashMap::new(), &HashMap::new(), |_| false);
    assert!(asked.is_empty(), "the mark ends when the job is cancelled");
}

#[test]
fn the_graph_an_asked_layer_needs_is_asked_too() {
    use super::queue_test_support::{graph_job, graph_target};
    let needed = graph_target("/w", "main", "c1", None);
    let other = graph_target("/w", "main", "c2", None);
    for (label, needs, expected) in [
        ("needed", HashMap::from([("layer".to_string(), needed.key())]), vec!["layer", "graph", "sibling", "other-graph"]),
        ("no need", HashMap::new(), vec!["layer", "sibling", "graph", "other-graph"]),
        ("another layer's need", HashMap::from([("sibling".to_string(), needed.key())]), vec!["layer", "sibling", "graph", "other-graph"]),
    ] {
        let mut waiting = vec![
            job("sibling", Sync, "/sibling"),
            job("layer", Open, "/layer"),
            graph_job("graph", PrepareGraph, needed.clone()),
            graph_job("other-graph", PrepareGraph, other.clone()),
        ];
        let at = stamps(&waiting);
        ask_first(&mut waiting, &mut HashSet::new(), &at, &HashMap::new(), &needs, |job| job.root == "/layer");
        assert_eq!(ids(&waiting), expected, "{label}");
    }
}
