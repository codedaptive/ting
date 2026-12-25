// codechi:test zit
#![cfg(target_os = "macos")]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::cleanup::{base_env, build_sandbox, run_sh_in, set_var, ShRun};
use crate::done::lineage::{judge_parent_moves, read_lineage_run};
use crate::done::RuleOutcome;
use crate::test_dir::TestDir;

struct ShapeRun {
    _root: TestDir,
    out: ShRun,
    answer: PathBuf,
    work: PathBuf,
}

fn run_shape(shape: &str, extra: &[(&str, &str)], fresh_cache: bool) -> ShapeRun {
    run_corpus_shape("moot", shape, extra, fresh_cache, false)
}

fn run_corpus_shape(corpus: &str, shape: &str, extra: &[(&str, &str)], fresh_cache: bool, sampled: bool) -> ShapeRun {
    let root = TestDir::new("16");
    let commit = build_sandbox(&root.path, &[]);
    let work = root.path.join("work");
    if fresh_cache {
        fs::remove_dir_all(work.join("corpus")).unwrap();
    }
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity");
    let sandbox = root.path.join("crates/tessera/tests/parity");
    fs::create_dir_all(sandbox.join("scenarios/lineage")).unwrap();
    for file in ["run-shape.sh", "cases.sh", "rss.sh", "shapes.tsv"].map(|name| Path::new("scenarios/lineage").join(name)) {
        fs::copy(source.join(&file), sandbox.join(&file)).unwrap();
    }
    for entry in fs::read_dir(source.join("tool")).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), sandbox.join("tool").join(entry.file_name())).unwrap();
    }
    let bin = root.path.join("fake-tessera");
    fs::write(&bin, r##"#!/bin/sh
branch=$(git symbolic-ref --quiet --short HEAD 2>/dev/null || :)
own_branch=$branch
count=1
state_json="{\"initialized\":true,\"projectPath\":\"$PWD\",\"indexState\":[{\"folder\":\"$PWD\",\"generation\":1}"
while [ -n "$branch" ]; do
  branch=$(git config --get "branch.$branch.ccvcslibParent" || :)
  [ -n "$branch" ] || break
  count=$((count + 1))
  state_json="$state_json,{\"folder\":\"$branch\",\"graph\":\"g-$branch\"}"
  mkdir -p "$CCTING_STATE_DIR/tips"
  tip=$(git rev-parse "$branch")
  tip_file="$CCTING_STATE_DIR/tips/$branch"
  previous_tip=
  [ ! -s "$tip_file" ] || previous_tip=$(cat "$tip_file")
  printf '%s\n' "$tip" >"$tip_file"
  if [ -n "$previous_tip" ] && [ "$previous_tip" != "$tip" ]; then
    parent_path=$(git worktree list --porcelain | awk -v ref="refs/heads/$branch" '
      /^worktree / { path=substr($0, 10) }
      $0 == "branch " ref { print path; exit }')
    printf '2026-01-01T00:00:00Z job start prepare-graph %s/graphs/%s\n' "$CCTING_STATE_DIR" "$branch" >>"$CCTING_STATE_DIR/builder.log"
    printf '2026-01-01T00:00:00Z job end prepare-graph %s/graphs/%s ok\n' "$CCTING_STATE_DIR" "$branch" >>"$CCTING_STATE_DIR/builder.log"
    printf '2026-01-01T00:00:00Z job start sync %s\n' "$parent_path" >>"$CCTING_STATE_DIR/builder.log"
  fi
done
if [ -n "$own_branch" ] && [ "$count" -le 8 ]; then
  mkdir -p "$CCTING_STATE_DIR/tips"
  [ -e "$CCTING_STATE_DIR/tips/$own_branch" ] || : >"$CCTING_STATE_DIR/tips/$own_branch"
fi
state_json="$state_json]}"
if [ "$1" = query ] && [ -n "${FAKE_NOT_READY:-}" ]; then
  case "$PWD" in *"/$FAKE_NOT_READY") exit 75 ;; esac
fi
if [ "$1" = status ] && [ -n "${FAKE_UNINITIALIZED:-}" ]; then
  case "$PWD" in *"/$FAKE_UNINITIALIZED") echo "{\"initialized\":false,\"projectPath\":\"$PWD\"}"; exit 0 ;; esac
fi
building="{\"indexBuild\":\"building\",\"root\":\"$PWD\",\"message\":\"building\"}"
if [ "$1" = status ] && [ -f .ccting/building ]; then
  echo "$building"
  exit 75
fi
prebuilt=
[ -z "${FAKE_PREBUILT:-}" ] || case "$PWD" in *"/$FAKE_PREBUILT") prebuilt=yes ;; esac
case "$1" in
  init|query)
    if [ "$count" -le 8 ] && { [ "$1" = init ] || [ ! -f .ccting/ccting.db ]; }; then
      mkdir -p .ccting
      : > .ccting/ccting.db
      printf '2026-01-01T00:00:00Z job start cold-build %s\n' "$PWD" >>"$CCTING_STATE_DIR/builder.log"
      if [ "$1" = query ] && [ -z "$prebuilt" ]; then
        : > .ccting/building
        echo "$building"
        exit 75
      fi
    fi
    rm -f .ccting/building ;;
esac
case "$1" in
  project) echo 'chain comes from version control' ;;
  prompt-hook) : ;;
  botlink)
    if [ "$count" -gt 8 ] && [ "$3" = search ]; then
      echo '{"isError":true,"content":[{"text":"ceiling 8"}]}'
    else
      echo '{"content":[{"text":"ceiling 8"}]}'
    fi ;;
  status)
    if [ "$count" -gt 8 ]; then
      echo '{"message":"ceiling 8"}'
    else
      echo "$state_json"
    fi ;;
  query)
    if [ "$count" -gt 8 ]; then
      echo '{"message":"ceiling 8"}'
      exit 1
    fi
    if [ -n "${FAKE_QUERY_FAIL:-}" ]; then
      case "$PWD" in *"/$FAKE_QUERY_FAIL") echo 'query failed' >&2; exit 1 ;; esac
    fi
    if [ -n "${FAKE_FUZZY_FIRST:-}" ] && [ ! -f .fuzzy-answered ]; then
      case "$PWD" in
        *"/$FAKE_FUZZY_FIRST")
          : > .fuzzy-answered
          echo '{"results":[{"node":{"name":"parityLineage0"}}]}'
          exit 0 ;;
      esac
    fi
    if [ "$2" = parityLineageParentMoved ] && ! git grep -q "$2" HEAD; then
      echo '{"results":[]}'
    else
      echo "{\"results\":[{\"node\":{\"name\":\"$2\"}}]}"
    fi ;;
  callers|explore)
    if [ "$count" -gt 8 ]; then
      echo '{"message":"ceiling 8"}'
      exit 1
    fi
    echo "$state_json" ;;
  *) echo '{}' ;;
esac
"##).unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    let mut env = base_env(&root.path, &commit);
    set_var(&mut env, "TMPDIR", root.path.to_str().unwrap());
    set_var(&mut env, "TESSERA_BIN", bin.to_str().unwrap());
    for (key, value) in extra {
        set_var(&mut env, key, value);
    }
    if sampled {
        let ps = root.path.join("fake-ps");
        fs::write(&ps, r#"#!/bin/sh
/bin/ps "$@" | grep -v fake-tessera
echo "999999 1 999999 2048 00:01 $TESSERA_BIN serve"
"#).unwrap();
        fs::set_permissions(&ps, fs::Permissions::from_mode(0o755)).unwrap();
        set_var(&mut env, "PARITY_RSS", "1");
        set_var(&mut env, "PARITY_PS", ps.to_str().unwrap());
    }
    let run = root.path.join("run16");
    let answers = root.path.join("answers16");
    let out = run_sh_in(
        &sandbox.join("scenarios/lineage/run-shape.sh"),
        &[corpus, shape, run.to_str().unwrap(), answers.to_str().unwrap()],
        &env,
        &root.path,
    );
    ShapeRun { _root: root, out, answer: answers.join(format!("{corpus}-{shape}")), work }
}

#[test]
fn done_16_sh_run_shape_writes_depth_and_ninth_evidence() {
    let shape = run_shape("plain-9", &[], true);
    let (out, answer) = (&shape.out, &shape.answer);
    let diag = format!("stdout: {}\nstderr: {}", out.stdout, out.stderr);
    assert_eq!(out.code, 0, "{diag}");
    let read = |name: &str| fs::read_to_string(answer.join(name))
        .unwrap_or_else(|error| panic!("{name}: {error}; {diag}"));
    let text = read("facts.tsv");
    let facts: BTreeMap<_, _> = text.lines().map(|line| line.split_once('\t').unwrap()).collect();
    assert!(facts.get("seconds_prepare_cache").is_some_and(|s| s.parse::<u64>().is_ok()), "{text}");
    assert!(shape.work.join("corpus/.git").is_dir(), "moot cache not prepared: {diag}");
    let run_id = facts.get("run_id").copied().unwrap_or("");
    assert_eq!(run_id.len(), "20260101T000000Z-moot-plain-9".len(), "{run_id}");
    assert!(run_id.ends_with("-moot-plain-9"), "{run_id}");
    for (i, byte) in run_id.bytes().take(16).enumerate() {
        assert!(match i { 8 => byte == b'T', 15 => byte == b'Z', _ => byte.is_ascii_digit() }, "{run_id}");
    }
    for (level, parent) in ["develop", "l1", "l2", "l3", "l4", "l5", "l6", "l7"].iter().enumerate() {
        let key = format!("parent_level_{}", level + 2);
        assert_eq!(facts.get(key.as_str()).copied(), Some(format!("lineage-{parent}").as_str()), "{key}");
    }
    for level in 1..=8 {
        let key = format!("depth_level_{level}");
        assert_eq!(facts.get(key.as_str()).copied(), Some(level.to_string().as_str()), "{key}");
        let json: serde_json::Value = serde_json::from_str(&read(&format!("depth/level-{level}.json"))).unwrap();
        assert_eq!(json["indexState"].as_array().map(Vec::len), Some(level), "level {level}");
    }
    for key in ["depth_level_9", "levels", "broke", "rss_peak_kb_level_1"] {
        assert!(!facts.contains_key(key), "unexpected {key}: {text}");
    }
    assert_eq!(facts.get("depth_read").copied(), Some("refused"));
    assert!(!answer.join("depth/level-9.json").exists());
    for (key, suffix) in [("parent_moves_child", "levels/7-l7"), ("parent_moves_parent", "levels/6-l6")] {
        assert!(facts.get(key).is_some_and(|value| value.ends_with(suffix)), "{key}: {text}");
    }
    assert_eq!(facts.get("parent_moves_branch").copied(), Some("lineage-l6"), "{text}");
    assert_eq!(facts.get("parent_moves_symbol").copied(), Some("parityLineageParentMoved"), "{text}");
    assert!(facts.get("parent_moves_commit").is_some_and(|value| {
        value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
    }), "{text}");
    assert!(!facts.contains_key("parent_moves_wait"), "{text}");
    for file in ["pins-before.txt", "pins-after.txt", "answer-first.txt", "answer.txt", "builder.log"] {
        assert!(answer.join("parent-moves").join(file).is_file(), "missing parent-moves/{file}: {diag}");
    }
    for file in ["answer-first.txt", "answer.txt"] {
        assert_eq!(read(&format!("parent-moves/{file}")), "{\"results\":[]}\n--- exit 0 ---\n", "{file}");
    }
    let run = read_lineage_run(answer).unwrap();
    let rows = judge_parent_moves(&run);
    for suffix in ["pins", "not-seen", "builder-log", "parent-sync"] {
        let id = format!("moot-plain-9/parent-moves/{suffix}");
        assert!(rows.iter().any(|row| row.answer == id && matches!(&row.outcome, RuleOutcome::Pass)), "{id}: {rows:?}");
    }
    assert!(rows.iter().any(|row| {
        row.answer == "moot-plain-9/parent-moves/parent-sync"
            && matches!(&row.outcome, RuleOutcome::Pass)
            && row.owner.starts_with("recorded:")
    }), "{rows:?}");
    let mut paths = Vec::new();
    for file in ["ninth/before.tsv", "ninth/after.tsv"] {
        let listing = read(file);
        assert!(!listing.is_empty(), "{file} is empty");
        let mut names = BTreeSet::new();
        for line in listing.lines() {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 3, "{file}: {line}");
            assert!(fields[0].starts_with("state/") || fields[0].starts_with("clone/.ccting/") || fields[0].starts_with("levels/"), "{file}: {line}");
            assert!(!fields[1].is_empty() && fields[1].bytes().all(|b| b.is_ascii_digit()), "{file}: {line}");
            assert!(fields[2].len() == 64 && fields[2].bytes().all(|b| b.is_ascii_hexdigit()), "{file}: {line}");
            names.insert(fields[0].to_owned());
        }
        paths.push(names);
    }
    assert_eq!(paths[0], paths[1], "ninth-level path listing changed");
    let log = read("ninth/builder.log");
    let job_for = |folder: &str| log.lines().any(|line| {
        let fields: Vec<_> = line.split_whitespace().collect();
        fields.len() >= 5 && fields[1] == "job" && ["start", "end"].contains(&fields[2]) && fields[4].trim_end_matches('/').ends_with(folder)
    });
    assert!(job_for("levels/7-l7"), "{log}");
    assert!(!job_for("levels/8-request"), "{log}");
    for (k, name) in (1..).zip(["l1", "l2", "l3", "l4", "l5", "l6", "l7"]) {
        let fact = |key: &str| facts.get(format!("{key}_{k}").as_str()).copied().unwrap_or("");
        let ends = |file: &str, last: &str| read(&format!("first-call/level-{k}{file}")).trim_end().ends_with(last);
        assert_eq!(fact("first_call_exit"), "75", "level {k}: {text}");
        assert!(ends(".txt", "--- exit 75 ---"), "level {k}: first-call/level-{k}.txt");
        assert!(fact("status_building").starts_with("taken exit 75"), "level {k}: {text}");
        assert!(read(&format!("first-call/level-{k}-status-building.json")).contains("\"indexBuild\""), "level {k}");
        assert_eq!(fact("ready_exit"), "0", "level {k}: {text}");
        assert!(ends("-ready.txt", "--- exit 0 ---"), "level {k}: first-call/level-{k}-ready.txt");
        assert!(fact("builder_line").ends_with(&format!("levels/{k}-{name}")), "level {k}: {text}");
        assert!(read(&format!("first-call/level-{k}-builder.txt")).contains(" job start "), "level {k}");
    }
    for file in ["level-8.txt", "level-8-status-building.json", "level-8-ready.txt", "level-8-builder.txt"] {
        assert!(!answer.join("first-call").join(file).exists(), "unexpected first-call/{file}");
    }
    for key in ["first_call_exit_8", "status_building_8", "ready_exit_8", "builder_line_8"] {
        assert!(!facts.contains_key(key), "unexpected {key}: {text}");
    }
}

#[test]
fn done_16_sh_run_shape_records_a_level_not_ready() {
    let shape = run_shape(
        "plain-4",
        &[("PARITY_LINEAGE_READY_S", "8"), ("FAKE_NOT_READY", "levels/2-sub-zone"), ("FAKE_PREBUILT", "levels/1-zone"), ("FAKE_FUZZY_FIRST", "levels/1-zone")],
        false,
    );
    let diag = format!("stdout: {}\nstderr: {}", shape.out.stdout, shape.out.stderr);
    assert_eq!(shape.out.code, 1, "{diag}");
    let text = fs::read_to_string(shape.answer.join("facts.tsv")).unwrap_or_else(|error| panic!("facts.tsv: {error}; {diag}"));
    let facts: BTreeMap<_, _> = text.lines().map(|line| line.split_once('\t').unwrap()).collect();
    let seconds = facts.get("not_ready").and_then(|value| value.strip_prefix("level_2 ")).unwrap_or("");
    assert!(seconds.parse::<u64>().is_ok_and(|waited| waited >= 8), "not_ready: {text}");
    let broke = facts.get("broke").copied().unwrap_or("");
    assert!(broke.starts_with("level_2: not ready after 8 seconds"), "broke: {text}");
    let probe = fs::read_to_string(shape.answer.join("depth/ready-level-2.txt"))
        .unwrap_or_else(|error| panic!("depth/ready-level-2.txt: {error}; {diag}"));
    assert!(probe.trim_end().ends_with("--- exit 75 ---"), "depth/ready-level-2.txt: {probe}");
    for (key, value) in [
        ("depth_level_1", "1"),
        ("depth_level_2", "2"),
        ("parent_level_2", "lineage-develop"),
        ("parent_level_3", "lineage-zone"),
        ("first_call_exit_1", "0 without parityLineage1"),
        ("status_building_1", "not taken: no building answer before ready"),
        ("ready_exit_1", "0"),
    ] {
        assert_eq!(facts.get(key).copied(), Some(value), "{key}: {text}");
    }
    assert!(!facts.contains_key("depth_level_3"), "unexpected depth_level_3: {text}");
    let first = fs::read_to_string(shape.answer.join("first-call/level-1.txt"))
        .unwrap_or_else(|error| panic!("first-call/level-1.txt: {error}; {diag}"));
    assert!(first.trim_end().ends_with("--- exit 0 ---"), "first-call/level-1.txt: {first}");
    assert!(!first.contains("\"parityLineage1\""), "first-call/level-1.txt: {first}");
    let ready = fs::read_to_string(shape.answer.join("first-call/level-1-ready.txt"))
        .unwrap_or_else(|error| panic!("first-call/level-1-ready.txt: {error}; {diag}"));
    assert!(ready.contains("\"name\":\"parityLineage1\""), "first-call/level-1-ready.txt: {ready}");
    assert!(!shape.answer.join("first-call/level-1-status-building.json").exists(), "{diag}");
}

#[test]
fn done_16_sh_run_shape_breaks_on_a_broken_level() {
    let mut failed = Vec::new();
    for (name, switch, folder, broke, absent, (probe, last)) in [
        ("query exit 1", "FAKE_QUERY_FAIL", "levels/2-sub-zone", "level_2: query exit 1", "not_ready", ("depth/ready-level-2.txt", "--- exit 1 ---")),
        ("uninitialized level", "FAKE_UNINITIALIZED", "levels/1-zone", "depth_level_2: initialized false", "depth_level_2", ("depth/ready-level-1.txt", "--- exit 0 ---")),
    ] {
        if std::panic::catch_unwind(|| {
            let shape = run_shape("plain-4", &[(switch, folder)], false);
            let diag = format!("{name}: stdout: {}\nstderr: {}", shape.out.stdout, shape.out.stderr);
            assert_eq!(shape.out.code, 1, "{diag}");
            let text = fs::read_to_string(shape.answer.join("facts.tsv")).unwrap_or_else(|error| panic!("facts.tsv: {error}; {diag}"));
            let facts: BTreeMap<_, _> = text.lines().map(|line| line.split_once('\t').unwrap()).collect();
            assert_eq!(facts.get("broke").and_then(|value| value.split(',').next()), Some(broke), "{name}: {text}");
            assert!(!facts.contains_key(absent), "{name}: unexpected {absent}: {text}");
            let answer = fs::read_to_string(shape.answer.join(probe)).unwrap_or_else(|error| panic!("{name}: {probe}: {error}"));
            assert!(answer.trim_end().ends_with(last), "{name}: {probe}: {answer}");
        }).is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn done_16_sh_run_shape_runs_large_isolated_and_sampled() {
    let shape = run_corpus_shape("large", "sparse-4", &[], false, true);
    let diag = format!("stdout: {}\nstderr: {}", shape.out.stdout, shape.out.stderr);
    assert_eq!(shape.out.code, 0, "{diag}");
    let read = |name: &str| fs::read_to_string(shape.answer.join(name))
        .unwrap_or_else(|error| panic!("{name}: {error}; {diag}"));
    let text = read("facts.tsv");
    let facts: BTreeMap<_, _> = text.lines().map(|line| line.split_once('\t').unwrap()).collect();
    assert_eq!(facts.get("corpus").copied(), Some("large"), "{text}");
    assert_eq!(facts.get("edited sparse-set/widened").copied(), Some("packages/kits/WorkPacketKit/WorkPacket.swift"), "{text}");
    for level in 1..=4 {
        let key = format!("rss_peak_kb_level_{level}");
        assert_eq!(facts.get(key.as_str()).copied(), Some("2048"), "{key}: {text}");
    }
    let json: serde_json::Value = serde_json::from_str(&read("rss/level-1.json")).unwrap();
    assert_eq!(json["summary"]["peak"]["totalRssKb"].as_u64(), Some(2048), "{json}");
    assert!(json["samples"].as_array().is_some_and(|samples| samples.len() >= 2), "{json}");
    let git = shape.work.join("corpus-large/.git");
    assert!(git.is_dir(), "large cache not prepared: {diag}");
    assert!(!git.join("objects/info/alternates").exists(), "large cache borrows objects through alternates");
    let (mut files, mut linked, mut folders) = (0, Vec::new(), vec![git.join("objects")]);
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).unwrap() {
            let entry = entry.unwrap();
            let kind = entry.file_type().unwrap();
            if kind.is_dir() {
                folders.push(entry.path());
            } else if kind.is_file() {
                files += 1;
                if entry.metadata().unwrap().nlink() != 1 {
                    linked.push(entry.path());
                }
            }
        }
    }
    assert!(files > 0, "large cache holds no object files");
    assert!(linked.is_empty(), "large cache objects hardlinked: {linked:?}");
}
