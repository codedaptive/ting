// codechi:test zit
#![cfg(target_os = "macos")]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::cleanup::{base_env, build_sandbox, copy_dir, copy_lineage, run_sh_in, set_var, ShRun};
use super::done::lineage::{
    judge_lineage_run, judge_parent_moves, level_tool_table, read_lineage_run,
    render_lineage_report,
};
use super::done::RuleOutcome;
use super::test_dir::TestDir;

struct ShapeRun {
    _root: TestDir,
    out: ShRun,
    answer: PathBuf,
    work: PathBuf,
    given: Option<Given>,
    script: PathBuf,
    args: Vec<String>,
    env: Vec<(String, String)>,
}

struct Given {
    clone: PathBuf,
    levels: Vec<PathBuf>,
    heads: Vec<String>,
    clone_head: String,
    clone_branch: String,
}

fn git_output(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "maintenance.auto=false", "-c", "gc.auto=0"])
        .args(args)
        .output()
        .map_err(|error| error.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "git {args:?} in {}: {}",
            dir.display(),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn given_fixture(root: &Path, cache: &Path, commit: &str, full_trunk: bool) -> Given {
    let dir = root.join("given");
    fs::create_dir_all(&dir).unwrap();
    let clone = dir.join("clone");
    git_output(
        cache,
        &[
            "clone",
            "-q",
            cache.to_str().unwrap(),
            clone.to_str().unwrap(),
        ],
    )
    .unwrap();
    git_output(&clone, &["checkout", "-q", "-b", "given-clone", commit]).unwrap();
    git_output(&clone, &["branch", "zone/z", commit]).unwrap();
    for (key, value) in [
        ("ccvcslib.trunk", "zone/z"),
        ("branch.req/z/r2.ccvcslibParent", "zone/z"),
        ("branch.req/z/r3.ccvcslibParent", "req/z/r2"),
        ("branch.req/z/r4.ccvcslibParent", "req/z/r3"),
    ] {
        git_output(&clone, &["config", key, value]).unwrap();
    }
    let mut levels = Vec::new();
    let mut heads = Vec::new();
    for level in 1..=4 {
        let folder = dir.join(format!("L{level}"));
        let path = folder.to_str().unwrap();
        if level == 1 {
            git_output(&clone, &["worktree", "add", "-q", path, "zone/z"]).unwrap();
        } else {
            git_output(
                &clone,
                &[
                    "worktree",
                    "add",
                    "-q",
                    "-b",
                    &format!("req/z/r{level}"),
                    path,
                    "zone/z",
                ],
            )
            .unwrap();
        }
        git_output(
            &folder,
            &[
                "sparse-checkout",
                "set",
                "--cone",
                "apps/mootx01/Sources/MootInstallerCore",
                "parity-lineage",
            ],
        )
        .unwrap();
        fs::create_dir_all(folder.join("parity-lineage")).unwrap();
        let first = if level == 1 { 0 } else { 1 };
        for n in first..level {
            let body = if n == 0 {
                "0".to_owned()
            } else {
                format!("parityLineage{}() + 1", n - 1)
            };
            fs::write(
                folder.join(format!("parity-lineage/Level{n}.swift")),
                format!("func parityLineage{n}() -> Int {{ {body} }}\n"),
            )
            .unwrap();
        }
        git_output(&folder, &["add", "parity-lineage"]).unwrap();
        git_output(
            &folder,
            &[
                "-c",
                "user.name=parity",
                "-c",
                "user.email=parity@localhost",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-q",
                "-m",
                "given level",
            ],
        )
        .unwrap();
        heads.push(git_output(&folder, &["rev-parse", "HEAD"]).unwrap());
        git_output(
            &clone,
            &["worktree", "lock", "--reason", "ccwuji folder", path],
        )
        .unwrap();
        levels.push(folder);
    }
    if full_trunk {
        git_output(&levels[0], &["sparse-checkout", "disable"]).unwrap();
    }
    let clone_head = git_output(&clone, &["rev-parse", "HEAD"]).unwrap();
    let clone_branch = git_output(&clone, &["symbolic-ref", "--short", "HEAD"]).unwrap();
    Given {
        clone,
        levels,
        heads,
        clone_head,
        clone_branch,
    }
}

fn run_shape(
    shape: &str,
    extra: &[(&str, &str)],
    fresh_cache: bool,
    wide_fixture: bool,
) -> ShapeRun {
    run_corpus_shape("moot", shape, extra, fresh_cache, wide_fixture, false)
}

fn run_corpus_shape(
    corpus: &str,
    shape: &str,
    extra: &[(&str, &str)],
    fresh_cache: bool,
    wide_fixture: bool,
    sampled: bool,
) -> ShapeRun {
    let root = TestDir::new("16");
    let mut commit = build_sandbox(&root.path, &[]);
    let work = root.path.join("work");
    let cache = work.join("corpus");
    if fresh_cache {
        fs::remove_dir_all(&cache).unwrap();
    }
    if wide_fixture {
        git_output(&cache, &["checkout", "--quiet", &commit]).unwrap();
        let file = "apps/mootx01/Sources/mootx01/Main.swift";
        fs::create_dir_all(cache.join(file).parent().unwrap()).unwrap();
        fs::write(cache.join(file), "func mootMain() -> Int { 0 }\n").unwrap();
        git_output(&cache, &["add", file]).unwrap();
        git_output(
            &cache,
            &[
                "-c",
                "user.name=parity",
                "-c",
                "user.email=parity@localhost",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-q",
                "-m",
                "wide fixture",
            ],
        )
        .unwrap();
        commit = git_output(&cache, &["rev-parse", "HEAD"]).unwrap();
    }
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity");
    let sandbox = root.path.join("crates/tessera/tests/parity");
    copy_lineage(&root.path);
    copy_dir(&source.join("tool"), &sandbox.join("tool"));
    let bin = root.path.join("fake-tessera");
    fs::write(&bin, r##"#!/bin/sh
branch=$(git symbolic-ref --quiet --short HEAD 2>/dev/null || :)
own_branch=$branch
count=1
index_state="[{\"folder\":\"$PWD\",\"generation\":1}"
if [ "$own_branch" = lineage-fresh ]; then
  index_state="[{\"folder\":\"$PWD\",\"revision\":\"$(git rev-parse HEAD)\",\"generation\":1}"
fi
lineage=
while [ -n "$branch" ]; do
  branch=$(git config --get "branch.$branch.ccvcslibParent" || :)
  [ -n "$branch" ] || break
  count=$((count + 1))
  identity=$(printf %s "$branch" | shasum -a 256 | cut -c1-64)
  index_state="$index_state,{\"folder\":\"$branch\",\"graph\":\"$identity\"}"
  above=$(git config --get "branch.$branch.ccvcslibParent" || :)
  if [ -n "$above" ]; then above="\"$(printf %s "$above" | shasum -a 256 | cut -c1-64)\""; else above=null; fi
  graph="{\"id\":\"$identity\",\"commit\":\"$(git rev-parse "$branch")\",\"state\":\"published\"}"
  entry="{\"branch\":\"$branch\",\"parent\":$above,\"scopeDigest\":\"s\",\"newest\":$graph,\"inProgress\":null,\"pinned\":$graph}"
  lineage="$entry${lineage:+,$lineage}"
  tip_file="$CCTING_STATE_DIR/tips/$branch"
  [ ! -s "$tip_file" ] || continue
  mkdir -p "$(dirname "$tip_file")"
  git rev-parse "$branch" >"$tip_file"
  hooks="$CCTING_STATE_DIR/hooks"
  if [ ! -x "$hooks/post-commit" ]; then
    mkdir -p "$hooks"
    {
      printf '#!/bin/sh\nset -- %s\n' "$(git rev-parse --sq-quote "$CCTING_STATE_DIR")"
      cat <<'HOOK'
state=$1
branch=$(git symbolic-ref --quiet --short HEAD) || exit 0
tip_file="$state/tips/$branch"
[ -s "$tip_file" ] || exit 0
tip=$(git rev-parse HEAD)
[ "$(cat "$tip_file")" != "$tip" ] || exit 0
printf '%s\n' "$tip" >"$tip_file"
parent_path=$(git worktree list --porcelain | awk -v ref="refs/heads/$branch" '
  /^worktree / { path=substr($0, 10) }
  $0 == "branch " ref { print path; exit }')
common_dir=$(cd "$(git rev-parse --git-common-dir)" && pwd -P)
{
  printf '2026-01-01T00:00:00Z job start prepare-graph %s\n' "$common_dir"
  printf '2026-01-01T00:00:00Z job end prepare-graph %s ok\n' "$common_dir"
  printf '2026-01-01T00:00:00Z job start sync %s\n' "$parent_path"
} >>"$state/builder.log"
HOOK
    } >"$hooks/post-commit"
    chmod +x "$hooks/post-commit"
    git config --local core.hooksPath "$hooks"
  fi
done
[ "$count" -gt 1 ] || index_state="[{\"folder\":\"$PWD\",\"revision\":$(git log -1 --format="\"%H\"" 2>/dev/null || echo null),\"writes\":1}"
if [ -n "$own_branch" ] && [ "$count" -le 8 ]; then
  mkdir -p "$(dirname "$CCTING_STATE_DIR/tips/$own_branch")"
  [ -e "$CCTING_STATE_DIR/tips/$own_branch" ] || : >"$CCTING_STATE_DIR/tips/$own_branch"
fi
index_state="$index_state]"
[ -z "$lineage" ] || lineage=",\"lineage\":[$lineage]"
state_json="{\"initialized\":true,\"projectPath\":\"$PWD\",\"indexState\":$index_state}"
building="{\"indexBuild\":\"building\",\"root\":\"$PWD\",\"message\":\"building\"}"
if [ -n "${FAKE_NOT_READY:-}" ]; then
  case "$1:$PWD" in query:*"/$FAKE_NOT_READY"|status:*"/$FAKE_NOT_READY") echo "$building"; exit 75 ;; esac
fi
if [ "$1" = status ] && [ -n "${FAKE_UNINITIALIZED:-}" ]; then
  case "$PWD" in *"/$FAKE_UNINITIALIZED") echo "{\"initialized\":false,\"projectPath\":\"$PWD\"}"; exit 0 ;; esac
fi
if [ "$own_branch" = lineage-fresh ]; then
  queued="{\"indexBuild\":\"queued\",\"root\":\"$PWD\",\"queuePlace\":1,\"message\":\"queued\"}"
  if [ "$1" = query ] && [ ! -f .ccting/ccting.db ]; then
    mkdir -p .ccting
    : > .ccting/ccting.db
    printf x > .ccting/ccting-own-1.db
    printf '2026-01-01T00:00:00Z job start open %s\n' "$PWD" >>"$CCTING_STATE_DIR/builder.log"
    : > .ccting/queued
    echo "$queued"
    exit 75
  fi
  if [ "$1" = status ] && [ -f .ccting/queued ]; then
    rm -f .ccting/queued
    echo "$queued"
    exit 75
  fi
fi
if [ "$1" = status ] && [ -f .ccting/building ]; then
  echo "$building"
  exit 75
fi
if [ "$1" = status ] && [ -n "${FAKE_STATUS_LATE:-}" ] && [ ! -f "$CCTING_STATE_DIR/status-late" ]; then
  case "$PWD" in *"/$FAKE_STATUS_LATE") : > "$CCTING_STATE_DIR/status-late"; echo "{\"notReadInTime\":[\"fileCount\",\"indexState\"],\"initialized\":true,\"projectPath\":\"$PWD\"}"; exit 0 ;; esac
fi
prebuilt=
[ -z "${FAKE_PREBUILT:-}" ] || case "$PWD" in *"/$FAKE_PREBUILT") prebuilt=yes ;; esac
case "$1" in
  init|query)
    if [ "$count" -le 8 ] && { [ "$1" = init ] || [ ! -f .ccting/ccting.db ]; }; then
      mkdir -p .ccting
      : > .ccting/ccting.db
      printf x > .ccting/ccting-own-1.db
      printf '2026-01-01T00:00:00Z job start cold-build %s\n' "$PWD" >>"$CCTING_STATE_DIR/builder.log"
      if [ "$1" = init ]; then
        mkdir -p "$CCTING_STATE_DIR/graphs"
        printf graph >"$CCTING_STATE_DIR/graphs/g-${PWD##*/}.db"
        case "$PWD" in */run16/clone) find .git/objects -type f -exec stat -f '%l %N' {} + >"$FAKE_DIR/clone-objects.txt" ;; esac
      fi
      if [ "$1" = query ] && [ -z "$prebuilt" ]; then
        : > .ccting/building
        echo "$building"
        exit 75
      fi
    fi
    rm -f .ccting/building ;;
esac
mismatch=
case "$PWD" in */views/*|*/expected) ;; *) [ "${FAKE_MISMATCH:-}" != "$1" ] || mismatch=',"different":true' ;; esac
if [ "$count" -gt 8 ]; then
  case "$1" in query|callers|explore) echo '{"message":"ceiling 8"}'; exit 1 ;; esac
fi
case "$1" in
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
      echo "{\"initialized\":true,\"projectPath\":\"$PWD\",\"indexState\":$index_state,\"indexPath\":\"$PWD/.ccting\",\"lastIndexed\":\"$PWD\",\"dbSizeBytes\":${#PWD},\"walSizeBytes\":${#PWD}$lineage$mismatch}"
    fi ;;
  query)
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
      echo "{\"results\":[{\"node\":{\"name\":\"$2\"}}],\"indexState\":$index_state$mismatch}"
    fi ;;
  callers|explore)
    if [ -n "$mismatch" ]; then echo "${state_json%\}}$mismatch}"; else echo "$state_json"; fi ;;
  node)
    printf 'node %s\n' "$2"
    i=1; while [ "$i" -le "$count" ]; do
      if [ "$own_branch" = lineage-fresh ] && [ "$i" = 1 ]; then
        printf 'Index: %s write 1\n' "$(git rev-parse HEAD)"
      else
        printf 'Index: g%s write 1\n' "$i"
      fi
      i=$((i + 1))
    done
    [ -z "$mismatch" ] || echo different ;;
  callees) echo "{\"callees\":[{\"name\":\"$2\"}],\"indexState\":$index_state$mismatch}" ;;
  impact) echo "{\"impact\":{\"name\":\"$2\"},\"indexState\":$index_state$mismatch}" ;;
  files) echo "{\"files\":[\"parity-lineage\"],\"indexState\":$index_state$mismatch}" ;;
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
    let given = (shape == "given-4").then(|| {
        given_fixture(
            &root.path,
            &cache,
            &commit,
            extra.contains(&("FAKE_FULL_TRUNK", "1")),
        )
    });
    if let Some(given) = &given {
        set_var(
            &mut env,
            "PARITY_GIVEN_CLONE",
            given.clone.to_str().unwrap(),
        );
        let levels = given
            .levels
            .iter()
            .map(|path| path.to_str().unwrap())
            .collect::<Vec<_>>()
            .join(" ");
        set_var(&mut env, "PARITY_GIVEN_LEVELS", &levels);
    }
    if sampled {
        let ps = root.path.join("fake-ps");
        fs::write(
            &ps,
            r#"#!/bin/sh
seen="${0%/*}/ps-samplers"
grep -qx "$PPID" "$seen" 2>/dev/null || echo "$PPID" >>"$seen"
nth=$(grep -nx "$PPID" "$seen" | cut -d : -f 1)
own=
foreign=
for arg do
  case "$arg" in
    -*E*) own=" CCTING_STATE_DIR=$PARITY_STATE"; foreign="$own-other" ;;
  esac
done
/bin/ps -axww -o pid=,ppid=,pgid=,rss=,etime=,command= | grep -v fake-tessera
echo "999999 1 999999 $((nth * 1024)) 00:01 $TESSERA_BIN serve$own"
echo "999998 1 999998 900000 00:01 $TESSERA_BIN serve$foreign"
"#,
        )
        .unwrap();
        fs::set_permissions(&ps, fs::Permissions::from_mode(0o755)).unwrap();
        set_var(&mut env, "PARITY_RSS", "1");
        set_var(&mut env, "PARITY_PS", ps.to_str().unwrap());
    }
    let run = root.path.join("run16");
    let answers = root.path.join("answers16");
    let script = sandbox.join("scenarios/lineage/run-shape.sh");
    let args = vec![
        corpus.to_owned(),
        shape.to_owned(),
        run.display().to_string(),
        answers.display().to_string(),
    ];
    let out = run_sh_in(
        &script,
        &args.iter().map(String::as_str).collect::<Vec<_>>(),
        &env,
        &root.path,
    );
    ShapeRun {
        _root: root,
        out,
        answer: answers.join(format!("{corpus}-{shape}")),
        work,
        given,
        script,
        args,
        env,
    }
}

type Facts = BTreeMap<String, String>;

fn read_evidence(path: &Path, failures: &mut Vec<String>) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| {
        failures.push(format!("{}: {error}", path.display()));
        String::new()
    })
}

fn check_facts(shape: &ShapeRun, failures: &mut Vec<String>) -> Facts {
    if shape.out.code != 0 {
        failures.push(format!("exit: expected 0, got {}", shape.out.code));
    }
    let text = read_evidence(&shape.answer.join("facts.tsv"), failures);
    let facts: Facts = text
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect();
    for (key, value) in [
        ("trunk", "lineage-develop"),
        ("parent_level_2", "lineage-develop"),
        ("parent_level_3", "lineage-zone"),
    ] {
        if facts.get(key).map(String::as_str) != Some(value) {
            failures.push(format!("{key}: expected {value}, got {:?}", facts.get(key)));
        }
    }
    if facts.contains_key("attach") {
        failures.push(format!("unexpected attach: {:?}", facts.get("attach")));
    }
    let mut numbers = vec!["seconds_total".to_owned()];
    for (level, suffix) in [(1, "clone"), (2, "levels/1-zone")] {
        for (key, suffix) in [
            (format!("ting_root_level_{level}"), suffix.to_owned()),
            (
                format!("expected_root_level_{level}"),
                format!("views/level-{level}"),
            ),
        ] {
            if !facts
                .get(&key)
                .is_some_and(|value| Path::new(value).ends_with(&suffix))
            {
                failures.push(format!(
                    "{key}: expected suffix {suffix}, got {:?}",
                    facts.get(&key)
                ));
            }
        }
        numbers.push(format!("seconds_expected_index_level_{level}"));
        numbers.push(format!("kb_view_level_{level}"));
    }
    for key in numbers {
        if !facts
            .get(&key)
            .is_some_and(|value| value.parse::<u64>().is_ok())
        {
            failures.push(format!("{key}: expected u64, got {:?}", facts.get(&key)));
        }
    }
    facts
}

fn check_head_and_scope(facts: &Facts, failures: &mut Vec<String>) {
    for (level, scope) in [
        (1, "full"),
        (2, "apps/mootx01/Sources/MootInstallerCore parity-lineage"),
    ] {
        let (head_key, commit_key) = (
            format!("head_level_{level}"),
            format!("commit_level_{level}"),
        );
        let head = facts.get(&head_key);
        if head.is_none_or(|head| head.len() != 40) || head != facts.get(&commit_key) {
            failures.push(format!(
                "{head_key}: expected {commit_key} {:?}, got {head:?}",
                facts.get(&commit_key)
            ));
        }
        let scope_key = format!("scope_level_{level}");
        if facts.get(&scope_key).map(String::as_str) != Some(scope) {
            failures.push(format!(
                "{scope_key}: expected {scope:?}, got {:?}",
                facts.get(&scope_key)
            ));
        }
    }
}

fn check_level_evidence(shape: &ShapeRun, failures: &mut Vec<String>) {
    let run_dir = shape._root.path.join("run16");
    for level in 1..=2 {
        for query in [
            "query",
            "callers-root",
            "callers-callee",
            "explore",
            "node",
            "callees",
            "impact",
            "files",
            "status",
        ] {
            for side in ["ting", "expected"] {
                let file = format!("level-{level}/head-fresh/{query}.{side}.txt");
                if !shape.answer.join(&file).is_file() {
                    failures.push(format!("missing {file}"));
                }
            }
        }
        let view = run_dir.join(format!("views/level-{level}"));
        if view.exists() {
            failures.push(format!("view not removed: {}", view.display()));
        }
    }
}

fn has_storage_row(text: &str, area: &str, name: &str, expected: u64) -> bool {
    text.lines().any(|line| {
        let fields: Vec<_> = line.split('\t').collect();
        fields.len() == 3
            && fields[0] == area
            && fields[1] == name
            && fields[2].parse::<u64>() == Ok(expected)
    })
}

fn check_storage(shape: &ShapeRun, failures: &mut Vec<String>) {
    let storage = shape.answer.join("storage");
    let steps: Vec<_> = match fs::read_dir(&storage) {
        Ok(entries) => entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .collect(),
        Err(error) => {
            failures.push(format!("{}: {error}", storage.display()));
            Vec::new()
        }
    };
    for step in steps.iter().filter(|step| step.is_dir()) {
        let files = read_evidence(&step.join("files.tsv"), failures);
        let peak = read_evidence(&step.join("peak.txt"), failures);
        let total = files.lines().try_fold(0u64, |total, line| {
            total.checked_add(line.split('\t').nth(2)?.parse::<u64>().ok()?)
        });
        match (peak.trim().parse::<u64>(), total) {
            (Ok(peak), Some(total)) if peak >= total => {}
            _ => failures.push(format!(
                "{}: expected u64 at least files.tsv total {total:?}, got {:?}",
                step.join("peak.txt").display(),
                peak.trim()
            )),
        }
    }
    for label in [
        "first-checkout",
        "checkout-2",
        "checkout-3",
        "compare-level-1",
        "compare-level-2",
        "expected-view",
        "edit",
        "pre-removed",
        "removed",
    ] {
        let matching: Vec<_> = steps
            .iter()
            .filter(|path| {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                name.strip_suffix(&format!("-{label}"))
                    .is_some_and(|prefix| {
                        prefix.len() == 2 && prefix.bytes().all(|byte| byte.is_ascii_digit())
                    })
                    && path.is_dir()
            })
            .collect();
        if matching.len() != 1 {
            failures.push(format!(
                "storage/{label}: expected one step, got {}",
                matching.len()
            ));
        }
        for step in matching {
            let files = read_evidence(&step.join("files.tsv"), failures);
            let folders = read_evidence(&step.join("folders.tsv"), failures);
            if label == "first-checkout" {
                if !step.join("status/1.json").is_file() {
                    failures.push(format!("missing {}", step.join("status/1.json").display()));
                }
                if !has_storage_row(&files, "clone/.ccting", "ccting.db", 0) {
                    failures.push(format!(
                        "{}: missing clone database row",
                        step.join("files.tsv").display()
                    ));
                }
            }
            if label == "checkout-2"
                && !has_storage_row(&files, "levels/1-zone/.ccting", "ccting-own-1.db", 1)
            {
                failures.push(format!(
                    "{}: missing generation row",
                    step.join("files.tsv").display()
                ));
            }
            let expected_graph = has_storage_row(&files, "state", "graphs/g-expected.db", 5);
            if label == "expected-view" && !expected_graph {
                failures.push(format!(
                    "{}: missing the deepest view's graph: {files}",
                    step.join("files.tsv").display()
                ));
            }
            if label == "compare-level-2" && expected_graph {
                failures.push(format!(
                    "{}: the deepest view was indexed early: {files}",
                    step.join("files.tsv").display()
                ));
            }
            let mut areas = BTreeSet::new();
            for line in folders.lines() {
                match line.split_once('\t') {
                    Some((level, area))
                        if !level.is_empty() && !area.is_empty() && !area.contains('\t') =>
                    {
                        areas.insert(area);
                    }
                    _ => failures.push(format!(
                        "{}: invalid row {line:?}",
                        step.join("folders.tsv").display()
                    )),
                }
            }
            if label == "checkout-3"
                && (folders.lines().count() != 3
                    || areas != BTreeSet::from(["clone", "levels/1-zone", "levels/2-request"]))
            {
                failures.push(format!(
                    "{}: unexpected rows: {folders}",
                    step.join("folders.tsv").display()
                ));
            }
            if label == "removed" && areas.contains("levels/2-request") {
                failures.push(format!(
                    "{}: request still listed: {folders}",
                    step.join("folders.tsv").display()
                ));
            }
        }
    }
    if shape._root.path.join("run16/levels/2-request").exists() {
        failures.push("levels/2-request not removed".to_owned());
    }
}

fn no_search(_: &Path) -> Result<Vec<PathBuf>, String> {
    Ok(vec![])
}

fn check_storage_read(shape: &ShapeRun, failures: &mut Vec<String>) {
    use super::done::lineage::storage::{read_storage, StorageKind};

    match read_storage(&shape.answer.join("storage"), no_search) {
        Ok(steps) => {
            let step = steps.iter().find(|step| step.step.ends_with("-checkout-2"));
            if !step.is_some_and(|step| {
                step.files.iter().any(|file| {
                    file.area == "levels/1-zone/.ccting"
                        && file.name == "ccting-own-1.db"
                        && file.kind == StorageKind::Generation
                        && file.bytes == Some(1)
                })
            }) {
                failures.push(format!(
                    "checkout-2: missing classified generation: {step:?}"
                ));
            }
            if !step.is_some_and(|step| {
                step.files.iter().any(|file| {
                    file.area == "state"
                        && file.name
                            == "graphs/c7831706f5c8ee3723c6f75e0be46d35b0e01428d9d72b3309a9a728b3552ef7.db"
                        && file.kind == StorageKind::Graph
                        && file.bytes.is_none()
                })
            }) {
                failures.push(format!("checkout-2: missing inferred graph: {step:?}"));
            }
        }
        Err(error) => failures.push(format!("read storage: {error}")),
    }
}

fn check_judged(shape: &ShapeRun, failures: &mut Vec<String>) {
    use super::done::lineage::judge_lineage_run;

    match read_lineage_run(&shape.answer) {
        Ok(run) => {
            let rows = judge_lineage_run(&run);
            let mut expected: Vec<_> = (1..=3)
                .map(|level| format!("moot-sparse-3/parent/level-{level}"))
                .collect();
            for level in 1..=2 {
                for query in [
                    "query",
                    "callers-root",
                    "callers-callee",
                    "explore",
                    "node",
                    "callees",
                    "impact",
                    "files",
                    "status",
                ] {
                    expected.push(format!("moot-sparse-3/level-{level}/head-fresh/{query}"));
                }
            }
            for id in expected {
                if !rows
                    .iter()
                    .any(|row| row.answer == id && matches!(&row.outcome, RuleOutcome::Pass))
                {
                    failures.push(format!("missing Pass for {id}: {rows:?}"));
                }
            }
            for row in &rows {
                if row.answer.starts_with("moot-sparse-3/level-")
                    && matches!(&row.outcome, RuleOutcome::Fail(_))
                {
                    failures.push(format!("unexpected Fail: {row:?}"));
                }
            }
        }
        Err(error) => failures.push(format!("read lineage run: {error}")),
    }
}

fn check_fresh_cleanup(clone: &Path, folder: &Path, failures: &mut Vec<String>) {
    for (args, forbidden) in [
        (vec!["branch", "--list", "lineage-fresh"], "lineage-fresh"),
        (
            vec!["config", "--list", "--name-only"],
            "branch.lineage-fresh.ccvcslibparent",
        ),
        (
            vec!["worktree", "list", "--porcelain"],
            folder.to_str().unwrap(),
        ),
    ] {
        match git_output(clone, &args) {
            Ok(output)
                if !output.lines().any(|line| {
                    line.to_ascii_lowercase()
                        .contains(&forbidden.to_ascii_lowercase())
                }) => {}
            actual => failures.push(format!("clone {args:?}: unexpected {actual:?}")),
        }
    }
    if folder.exists() {
        failures.push(format!("fresh folder not removed: {}", folder.display()));
    }
}

#[test]
fn done_16_sh_run_shape_cuts_a_fresh_worktree() {
    let shape = run_shape(
        "plain-3",
        &[
            ("FAKE_MISMATCH", "callees"),
            ("PARITY_LINEAGE_STOP", "levels"),
        ],
        false,
        false,
    );
    let mut failures = Vec::new();
    if shape.out.code != 0 {
        failures.push(format!("exit: expected 0, got {}", shape.out.code));
    }
    let text = read_evidence(&shape.answer.join("facts.tsv"), &mut failures);
    let facts: Facts = text
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect();
    let common_dir = shape._root.path.join("run16/clone/.git");
    if facts.get("fresh_common_dir").map(Path::new) != Some(common_dir.as_path()) {
        failures.push(format!(
            "fresh_common_dir: expected {common_dir:?}, got {:?}",
            facts.get("fresh_common_dir")
        ));
    }
    for (key, value) in [
        ("fresh_worktree", "cut"),
        ("fresh_parent", "lineage-request"),
        ("fresh_first_call_exit", "75"),
        ("fresh_first_call_note", "queued"),
        ("fresh_status", "taken exit 75"),
        ("fresh_ready_exit", "0"),
        ("fresh_removed", "yes"),
    ] {
        if facts.get(key).map(String::as_str) != Some(value) {
            failures.push(format!(
                "{key}: expected {value:?}, got {:?}",
                facts.get(key)
            ));
        }
    }
    let fresh_root = facts.get("fresh_root").map(String::as_str).unwrap_or("");
    if !Path::new(fresh_root).ends_with("levels/3-fresh") {
        failures.push(format!("fresh_root: unexpected {fresh_root:?}"));
    }
    if facts.get("ting_root_level_4").map(String::as_str) != Some(fresh_root)
        || fresh_root.is_empty()
    {
        failures.push(format!(
            "ting_root_level_4: expected {fresh_root:?}, got {:?}",
            facts.get("ting_root_level_4")
        ));
    }
    let commit = facts.get("fresh_commit").map(String::as_str).unwrap_or("");
    if commit.len() != 40
        || !commit.bytes().all(|byte| byte.is_ascii_hexdigit())
        || facts
            .get("commit_level_3")
            .is_none_or(|level| level.len() != 40 || level == commit)
        || facts.get("head_level_4").map(String::as_str) != Some(commit)
    {
        failures.push(format!(
            "fresh_commit: {commit:?}, commit_level_3: {:?}",
            facts.get("commit_level_3")
        ));
    }
    if !facts
        .get("seconds_fresh_ready")
        .is_some_and(|value| value.parse::<u64>().is_ok())
    {
        failures.push(format!(
            "seconds_fresh_ready: {:?}",
            facts.get("seconds_fresh_ready")
        ));
    }
    let jobs: Vec<_> = text
        .lines()
        .filter_map(|line| line.strip_prefix("fresh_job\t"))
        .collect();
    if fresh_root.is_empty()
        || !jobs
            .iter()
            .any(|line| line.ends_with(&format!(" job start open {fresh_root}")))
    {
        failures.push(format!(
            "fresh_job: missing open for {fresh_root:?}: {jobs:?}"
        ));
    }
    for line in &jobs {
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields.get(1..3) == Some(&["job", "start"])
            && fields.get(3).is_some_and(|kind| {
                ["cold-build", "build-root-graph", "prepare-graph"].contains(kind)
            })
        {
            failures.push(format!("fresh_job: unexpected full build: {line}"));
        }
    }
    for (file, ending) in [
        ("first-call.txt", "--- exit 75 ---"),
        ("ready.txt", "--- exit 0 ---"),
    ] {
        let answer = read_evidence(
            &shape.answer.join("fresh-worktree").join(file),
            &mut failures,
        );
        if !answer.trim_end().ends_with(ending) {
            failures.push(format!(
                "fresh-worktree/{file}: expected {ending}, got {answer:?}"
            ));
        }
    }
    for file in ["builder.log", "status-queued.json"] {
        if !shape.answer.join("fresh-worktree").join(file).is_file() {
            failures.push(format!("missing fresh-worktree/{file}"));
        }
    }
    let tools = [
        "query",
        "callers-root",
        "callers-callee",
        "explore",
        "node",
        "callees",
        "impact",
        "files",
        "status",
    ];
    for tool in tools {
        for side in ["ting", "expected"] {
            let file = format!("level-4/head-fresh/{tool}.{side}.txt");
            if !shape.answer.join(&file).is_file() {
                failures.push(format!("missing {file}"));
            }
        }
    }
    match read_lineage_run(&shape.answer) {
        Ok(run) => {
            let rows = judge_lineage_run(&run);
            let ids = [
                "first-call",
                "status",
                "ready",
                "open-job",
                "no-full-build",
                "answers",
                "own-commit",
            ]
            .into_iter()
            .map(|part| format!("moot-plain-3/fresh-worktree/{part}"))
            .chain(
                tools
                    .into_iter()
                    .filter(|tool| *tool != "callees")
                    .map(|tool| format!("moot-plain-3/level-4/head-fresh/{tool}")),
            );
            for id in ids {
                if !rows
                    .iter()
                    .any(|row| row.answer == id && row.outcome == RuleOutcome::Pass)
                {
                    failures.push(format!("missing Pass for {id}"));
                }
            }
            if run.fact("lineage_stop") != "levels" {
                failures.push(format!("lineage_stop: {:?}", run.fact("lineage_stop")));
            }
            if shape.answer.join("edit").exists() {
                failures.push("edit case ran after the levels stop".to_owned());
            }
            for level in [1, 4] {
                for tool in tools {
                    let id = format!("moot-plain-3/level-{level}/head-fresh/{tool}");
                    match rows
                        .iter()
                        .find(|row| row.answer == id)
                        .map(|row| &row.outcome)
                    {
                        Some(RuleOutcome::Fail(why))
                            if tool == "callees" && why.starts_with("line ") => {}
                        Some(RuleOutcome::Pass) if tool != "callees" => {}
                        other => failures.push(format!("{id}: unexpected {other:?}")),
                    }
                }
            }
            let table = level_tool_table(&run, &rows);
            match table.lines().find(|line| line.starts_with("| 1 | ")) {
                Some(first)
                    if first
                        .split('|')
                        .nth(7)
                        .is_some_and(|cell| cell.trim() != "match") => {}
                other => failures.push(format!(
                    "level table row 1: callees cell is a match or missing: {other:?}"
                )),
            }
            if !render_lineage_report("plain", &[run], &rows).contains("Fresh worktree: 3-fresh") {
                failures.push("report missing Fresh worktree: 3-fresh".to_owned());
            }
        }
        Err(error) => failures.push(format!("read lineage run: {error}")),
    }
    assert!(
        failures.is_empty(),
        "{}\nstdout: {}\nstderr: {}",
        failures.join("\n"),
        shape.out.stdout,
        shape.out.stderr
    );
}

#[test]
fn done_16_sh_run_shape_runs_given_folders() {
    let shape = run_shape("given-4", &[], false, false);
    let given = shape.given.as_ref().unwrap();
    let mut failures = Vec::new();
    if shape.out.code != 0 {
        failures.push(format!("exit: expected 0, got {}", shape.out.code));
    }
    let text = read_evidence(&shape.answer.join("facts.tsv"), &mut failures);
    let facts: Facts = text
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect();
    let mut expected = vec![
        ("layout".to_owned(), "given".to_owned()),
        ("corpus".to_owned(), "moot".to_owned()),
        ("shape".to_owned(), "given-4".to_owned()),
        ("trunk".to_owned(), "zone/z".to_owned()),
        (
            "branches".to_owned(),
            "zone/z req/z/r2 req/z/r3 req/z/r4".to_owned(),
        ),
        ("parent_level_2".to_owned(), "zone/z".to_owned()),
        ("parent_level_3".to_owned(), "req/z/r2".to_owned()),
        ("parent_level_4".to_owned(), "req/z/r3".to_owned()),
        ("sparse_reference".to_owned(), "level-1-cone".to_owned()),
        (
            "sparse_patterns_level_1".to_owned(),
            concat!(
                "/* !/*/ /apps/ !/apps/*/ /apps/mootx01/ !/apps/mootx01/*/ ",
                "/apps/mootx01/Sources/ !/apps/mootx01/Sources/*/ ",
                "/apps/mootx01/Sources/MootInstallerCore/ /parity-lineage/",
            )
            .to_owned(),
        ),
        (
            "inheritance_level_1".to_owned(),
            "trunk: own layer only; holds parity-lineage/Level0.swift".to_owned(),
        ),
        (
            "inheritance_level_2".to_owned(),
            concat!(
                "own commits: parity-lineage/Level1.swift; ",
                "from the parent layer alone: parity-lineage/Level0.swift",
            )
            .to_owned(),
        ),
        (
            "inheritance_level_3".to_owned(),
            format!(
                concat!(
                    "parent req/z/r2 ({}) is not an ancestor of HEAD; ",
                    "pinned at the merge base {}; ",
                    "own commits since it: parity-lineage/Level1.swift ",
                    "parity-lineage/Level2.swift; ",
                    "from the parent layer at the merge base alone: ",
                    "parity-lineage/Level0.swift; ",
                    "the parent's tip holds: parity-lineage/Level0.swift ",
                    "parity-lineage/Level1.swift",
                ),
                &given.heads[1][..12],
                &given.heads[0][..12]
            ),
        ),
        (
            "inheritance_level_4".to_owned(),
            format!(
                concat!(
                    "parent req/z/r3 ({}) is not an ancestor of HEAD; ",
                    "pinned at the merge base {}; ",
                    "own commits since it: parity-lineage/Level1.swift ",
                    "parity-lineage/Level2.swift parity-lineage/Level3.swift; ",
                    "from the parent layer at the merge base alone: ",
                    "parity-lineage/Level0.swift; ",
                    "the parent's tip holds: parity-lineage/Level0.swift ",
                    "parity-lineage/Level1.swift parity-lineage/Level2.swift",
                ),
                &given.heads[2][..12],
                &given.heads[0][..12]
            ),
        ),
        ("parent_moves_branch".to_owned(), "req/z/r3".to_owned()),
        (
            "parent_moves_parent".to_owned(),
            given.levels[2].display().to_string(),
        ),
        (
            "parent_moves_child".to_owned(),
            given.levels[3].display().to_string(),
        ),
        (
            "parent_moves_commit".to_owned(),
            git_output(&given.levels[2], &["rev-parse", "HEAD"]).unwrap(),
        ),
        (
            "parent_moves_symbol".to_owned(),
            "parityLineageParentMoved".to_owned(),
        ),
        ("parent_moves_recorded".to_owned(), "yes".to_owned()),
    ];
    let tools = [
        "query",
        "callers-root",
        "callers-callee",
        "explore",
        "node",
        "callees",
        "impact",
        "files",
        "status",
    ];
    for (index, folder) in given.levels.iter().enumerate() {
        let level = index + 1;
        expected.extend([
            (format!("commit_level_{level}"), given.heads[index].clone()),
            (
                format!("ting_root_level_{level}"),
                folder.display().to_string(),
            ),
            (
                format!("scope_level_{level}"),
                if level == 1 {
                    "apps/mootx01/Sources/MootInstallerCore parity-lineage"
                } else {
                    "full"
                }
                .to_owned(),
            ),
            (format!("depth_level_{level}"), level.to_string()),
            (
                format!("sparse_config_level_{level}"),
                "core.sparseCheckout=true core.sparseCheckoutCone=true".to_owned(),
            ),
        ]);
        let key = format!("expected_root_level_{level}");
        if !facts
            .get(&key)
            .is_some_and(|value| Path::new(value).ends_with(format!("views/level-{level}")))
        {
            failures.push(format!("{key}: unexpected {:?}", facts.get(&key)));
        }
        for tool in tools {
            for side in ["ting", "expected"] {
                let file = format!("level-{level}/head-fresh/{tool}.{side}.txt");
                if !shape.answer.join(&file).is_file() {
                    failures.push(format!("missing {file}"));
                }
            }
        }
        let head = if level <= 2 { "HEAD" } else { "HEAD^" };
        let actual = git_output(folder, &["rev-parse", head]);
        if actual.as_ref().ok() != Some(&given.heads[index]) {
            failures.push(format!(
                "level {level} {head}: {actual:?}, expected {}",
                given.heads[index]
            ));
        }
        let status = git_output(folder, &["status", "--porcelain", "--untracked-files=no"]);
        if status.as_deref() != Ok("") {
            failures.push(format!("level {level} tracked status: {status:?}"));
        }
        if !folder.is_dir() {
            failures.push(format!("missing given folder {}", folder.display()));
        }
    }
    for (index, file) in [
        (2, "parity-lineage/ParentMoves.swift"),
        (3, "parity-outside/Outside.swift"),
    ] {
        let actual = git_output(
            &given.levels[index],
            &["show", "--name-only", "--format=", "HEAD"],
        );
        if actual.as_deref() != Ok(file) {
            failures.push(format!(
                "level {} commit files: expected {file:?}, got {actual:?}",
                index + 1
            ));
        }
    }
    for (key, value) in expected {
        if facts.get(&key) != Some(&value) {
            failures.push(format!(
                "{key}: expected {value:?}, got {:?}",
                facts.get(&key)
            ));
        }
    }
    if !facts
        .get("outside_cone_tree")
        .is_some_and(|value| value.ends_with("\tparity-outside/Outside.swift"))
    {
        failures.push(format!(
            "outside_cone_tree: {:?}",
            facts.get("outside_cone_tree")
        ));
    }
    for folder in [
        "edit",
        "untracked",
        "missed-watch",
        "sparse-set",
        "commit-head",
    ] {
        if shape.answer.join(folder).exists() {
            failures.push(format!("unexpected answer folder {folder}"));
        }
    }
    for (args, expected) in [
        (vec!["rev-parse", "HEAD"], given.clone_head.as_str()),
        (
            vec!["symbolic-ref", "--short", "HEAD"],
            given.clone_branch.as_str(),
        ),
        (vec!["config", "--get", "ccvcslib.trunk"], "zone/z"),
        (
            vec!["config", "--get", "branch.req/z/r2.ccvcslibParent"],
            "zone/z",
        ),
        (
            vec!["config", "--get", "branch.req/z/r3.ccvcslibParent"],
            "req/z/r2",
        ),
        (
            vec!["config", "--get", "branch.req/z/r4.ccvcslibParent"],
            "req/z/r3",
        ),
    ] {
        let actual = git_output(&given.clone, &args);
        if actual.as_deref() != Ok(expected) {
            failures.push(format!(
                "clone {args:?}: expected {expected:?}, got {actual:?}"
            ));
        }
    }
    let listing = git_output(&given.clone, &["worktree", "list", "--porcelain"]);
    for folder in &given.levels {
        let entry = format!("worktree {}\n", folder.display());
        if !listing.as_ref().ok().is_some_and(|text| {
            text.split("\n\n").any(|block| {
                block.starts_with(&entry)
                    && block.lines().any(|line| line == "locked ccwuji folder")
            })
        }) {
            failures.push(format!(
                "missing locked worktree {}: {listing:?}",
                folder.display()
            ));
        }
    }
    let sparse = git_output(&given.levels[3], &["sparse-checkout", "list"]);
    if !sparse.as_ref().ok().is_some_and(|text| {
        text.lines().collect::<BTreeSet<_>>()
            == BTreeSet::from(["apps/mootx01/Sources/MootInstallerCore", "parity-lineage"])
    }) {
        failures.push(format!("level 4 sparse checkout: {sparse:?}"));
    }
    let storage = shape.answer.join("storage");
    let steps: Vec<_> = match fs::read_dir(&storage) {
        Ok(entries) => entries
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.is_dir())
            .collect(),
        Err(error) => {
            failures.push(format!("{}: {error}", storage.display()));
            Vec::new()
        }
    };
    for (label, count) in [
        ("first-checkout", 1),
        ("checkout-4", 4),
        ("pre-removed", 0),
        ("removed", 0),
    ] {
        let matching: Vec<_> = steps
            .iter()
            .filter(|path| {
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .strip_suffix(&format!("-{label}"))
                    .is_some_and(|prefix| {
                        prefix.len() == 2 && prefix.bytes().all(|byte| byte.is_ascii_digit())
                    })
            })
            .collect();
        let wanted = usize::from(count != 0);
        if matching.len() != wanted {
            failures.push(format!(
                "storage {label}: expected {wanted} steps, got {}",
                matching.len()
            ));
        }
        for step in matching {
            let folders = read_evidence(&step.join("folders.tsv"), &mut failures);
            let expected_rows: BTreeSet<_> = (1..=count)
                .map(|n| format!("{n}\tgiven/level-{n}"))
                .collect();
            let actual_rows: BTreeSet<_> = folders.lines().map(str::to_owned).collect();
            if actual_rows != expected_rows || folders.lines().count() != count {
                failures.push(format!("{}: unexpected rows {folders:?}", step.display()));
            }
            if label == "first-checkout" {
                let files = read_evidence(&step.join("files.tsv"), &mut failures);
                if !has_storage_row(&files, "given/level-1/.ccting", "ccting.db", 0) {
                    failures.push(format!("{}: missing level 1 database row", step.display()));
                }
            }
        }
    }
    match read_lineage_run(&shape.answer) {
        Ok(run) => {
            let rows = judge_lineage_run(&run);
            for level in 1..=4 {
                for tool in tools {
                    let id = format!("moot-given-4/level-{level}/head-fresh/{tool}");
                    if !rows
                        .iter()
                        .any(|row| row.answer == id && row.outcome == RuleOutcome::Pass)
                    {
                        failures.push(format!("missing Pass for {id}"));
                    }
                }
            }
            let mut required = Vec::new();
            for suffix in [
                "pins",
                "not-seen",
                "builder-log",
                "taken",
                "ended-ok",
                "parent-sync",
            ] {
                required.push(format!("moot-given-4/parent-moves/{suffix}"));
            }
            for case in ["committed", "committed-fresh"] {
                for tool in tools {
                    required.push(format!("moot-given-4/outside-cone/{case}/{tool}"));
                }
            }
            for id in required {
                if !rows
                    .iter()
                    .any(|row| row.answer == id && row.outcome == RuleOutcome::Pass)
                {
                    failures.push(format!("missing Pass for {id}"));
                }
            }
            for row in &rows {
                if row.answer.starts_with("moot-given-4/")
                    && matches!(&row.outcome, RuleOutcome::Fail(_))
                {
                    failures.push(format!("unexpected Fail: {row:?}"));
                }
            }
            let inheritance = facts
                .get("inheritance_level_2")
                .map(String::as_str)
                .unwrap_or("");
            if inheritance.is_empty()
                || !render_lineage_report("given", &[run], &rows).contains(inheritance)
            {
                failures.push(format!(
                    "report missing inheritance_level_2: {inheritance:?}"
                ));
            }
        }
        Err(error) => failures.push(format!("read lineage run: {error}")),
    }
    assert!(
        failures.is_empty(),
        "{}\nstdout: {}\nstderr: {}",
        failures.join("\n"),
        shape.out.stdout,
        shape.out.stderr
    );

    let folder = &given.levels[1];
    let file = folder.join("parity-lineage/Level1.swift");
    let head = git_output(folder, &["rev-parse", "HEAD"]).unwrap();
    fs::write(&file, format!("{}\n", fs::read_to_string(&file).unwrap())).unwrap();
    let answers = shape._root.path.join("answers16-dirty");
    let mut args = shape.args.clone();
    args[3] = answers.display().to_string();
    let out = run_sh_in(
        &shape.script,
        &args.iter().map(String::as_str).collect::<Vec<_>>(),
        &shape.env,
        &shape._root.path,
    );
    assert_eq!(
        out.code, 2,
        "stdout: {}\nstderr: {}",
        out.stdout, out.stderr
    );
    assert!(
        out.stderr.contains("dirty") && out.stderr.contains(folder.to_str().unwrap()),
        "stderr: {}",
        out.stderr
    );
    assert!(!answers.exists(), "dirty run wrote {}", answers.display());
    assert_eq!(git_output(folder, &["rev-parse", "HEAD"]).unwrap(), head);
}

#[test]
fn done_16_sh_run_shape_stops_given_folders_before_comparing() {
    let shape = run_shape(
        "given-4",
        &[("PARITY_LINEAGE_STOP", "levels"), ("FAKE_FULL_TRUNK", "1")],
        false,
        false,
    );
    let diag = format!("stdout: {}\nstderr: {}", shape.out.stdout, shape.out.stderr);
    assert_eq!(shape.out.code, 0, "{diag}");
    let run = read_lineage_run(&shape.answer).unwrap_or_else(|error| panic!("{error}; {diag}"));
    let mut failures = Vec::new();
    for (key, expected) in [
        ("layout", "given"),
        ("levels", "4"),
        ("lineage_stop", "levels"),
        ("fresh_worktree", "cut"),
        ("fresh_parent", "req/z/r4"),
        ("fresh_removed", "yes"),
        ("sparse_reference", "full"),
        ("scope_level_1", "full"),
    ] {
        let actual = run.fact(key);
        if actual != expected {
            failures.push(format!("{key}: expected {expected:?}, got {actual:?}"));
        }
    }
    let given = shape.given.as_ref().unwrap();
    check_fresh_cleanup(
        &given.clone,
        &shape._root.path.join("run16/levels/4-fresh"),
        &mut failures,
    );
    let listing = git_output(&given.clone, &["worktree", "list", "--porcelain"]).unwrap();
    if listing
        .lines()
        .any(|line| line.starts_with("worktree ") && line.ends_with("/4-fresh"))
    {
        failures.push(format!("fresh worktree still listed: {listing:?}"));
    }
    let rows = judge_lineage_run(&run);
    for part in [
        "first-call",
        "open-job",
        "no-full-build",
        "answers",
        "own-commit",
    ] {
        let id = format!("moot-given-4/fresh-worktree/{part}");
        if !rows
            .iter()
            .any(|row| row.answer == id && row.outcome == RuleOutcome::Pass)
        {
            failures.push(format!("missing Pass for {id}"));
        }
    }
    if shape.answer.join("outside-cone").exists() {
        failures.push("unexpected answer folder outside-cone".to_owned());
    }
    assert!(failures.is_empty(), "{}\n{diag}", failures.join("\n"));
}

#[test]
fn done_16_sh_run_shape_refuses_a_bad_lineage_stop() {
    let shape = run_shape("plain-3", &[("PARITY_LINEAGE_STOP", "bogus")], false, false);
    assert_eq!(
        shape.out.code, 2,
        "stdout: {}\nstderr: {}",
        shape.out.stdout, shape.out.stderr
    );
    assert!(
        shape.out.stderr.contains("PARITY_LINEAGE_STOP"),
        "{}",
        shape.out.stderr
    );
    assert!(!shape.answer.exists(), "answers made for a refused stop");
}

#[test]
fn done_16_sh_run_shape_compares_every_level() {
    let shape = run_shape(
        "sparse-3",
        &[("PARITY_SPARSE_REFERENCE", "cone")],
        false,
        true,
    );
    let mut failures = Vec::new();
    let facts = check_facts(&shape, &mut failures);
    check_head_and_scope(&facts, &mut failures);
    check_level_evidence(&shape, &mut failures);
    check_storage(&shape, &mut failures);
    check_storage_read(&shape, &mut failures);
    check_judged(&shape, &mut failures);
    assert!(
        failures.is_empty(),
        "{}\nstdout: {}\nstderr: {}",
        failures.join("\n"),
        shape.out.stdout,
        shape.out.stderr
    );
}

#[test]
fn done_16_sh_run_shape_writes_depth_and_ninth_evidence() {
    let shape = run_shape("plain-9", &[], true, false);
    let (out, answer) = (&shape.out, &shape.answer);
    let diag = format!("stdout: {}\nstderr: {}", out.stdout, out.stderr);
    assert_eq!(out.code, 0, "{diag}");
    let read = |name: &str| {
        fs::read_to_string(answer.join(name))
            .unwrap_or_else(|error| panic!("{name}: {error}; {diag}"))
    };
    let text = read("facts.tsv");
    let facts: BTreeMap<_, _> = text
        .lines()
        .map(|line| line.split_once('\t').unwrap())
        .collect();
    assert!(
        facts
            .get("seconds_prepare_cache")
            .is_some_and(|s| s.parse::<u64>().is_ok()),
        "{text}"
    );
    assert!(
        shape.work.join("corpus/.git").is_dir(),
        "moot cache not prepared: {diag}"
    );
    let run_id = facts.get("run_id").copied().unwrap_or("");
    assert_eq!(
        run_id.len(),
        "20260101T000000Z-moot-plain-9".len(),
        "{run_id}"
    );
    assert!(run_id.ends_with("-moot-plain-9"), "{run_id}");
    for (i, byte) in run_id.bytes().take(16).enumerate() {
        assert!(
            match i {
                8 => byte == b'T',
                15 => byte == b'Z',
                _ => byte.is_ascii_digit(),
            },
            "{run_id}"
        );
    }
    for (level, parent) in ["develop", "l1", "l2", "l3", "l4", "l5", "l6", "l7"]
        .iter()
        .enumerate()
    {
        let key = format!("parent_level_{}", level + 2);
        assert_eq!(
            facts.get(key.as_str()).copied(),
            Some(format!("lineage-{parent}").as_str()),
            "{key}"
        );
    }
    for level in 1..=8 {
        let key = format!("depth_level_{level}");
        assert_eq!(
            facts.get(key.as_str()).copied(),
            Some(level.to_string().as_str()),
            "{key}"
        );
        let json: serde_json::Value =
            serde_json::from_str(&read(&format!("depth/level-{level}.json"))).unwrap();
        assert_eq!(
            json["indexState"].as_array().map(Vec::len),
            Some(level),
            "level {level}"
        );
    }
    for key in ["depth_level_9", "levels", "broke", "rss_peak_kb_level_1"] {
        assert!(!facts.contains_key(key), "unexpected {key}: {text}");
    }
    assert_eq!(facts.get("depth_read").copied(), Some("refused"));
    assert!(!answer.join("depth/level-9.json").exists());
    for (key, suffix) in [
        ("parent_moves_child", "levels/7-l7"),
        ("parent_moves_parent", "levels/6-l6"),
    ] {
        assert!(
            facts.get(key).is_some_and(|value| value.ends_with(suffix)),
            "{key}: {text}"
        );
    }
    assert_eq!(
        facts.get("parent_moves_branch").copied(),
        Some("lineage-l6"),
        "{text}"
    );
    assert_eq!(
        facts.get("parent_moves_symbol").copied(),
        Some("parityLineageParentMoved"),
        "{text}"
    );
    assert_eq!(
        facts.get("parent_moves_recorded").copied(),
        Some("yes"),
        "{text}"
    );
    assert!(
        facts.get("parent_moves_commit").is_some_and(|value| {
            value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
        }),
        "{text}"
    );
    assert!(
        facts
            .get("parent_moves_wait")
            .is_some_and(|value| value.starts_with("waited ")),
        "{text}"
    );
    for file in [
        "pins-before.txt",
        "pins-after.txt",
        "answer-first.txt",
        "answer.txt",
        "builder.log",
    ] {
        assert!(
            answer.join("parent-moves").join(file).is_file(),
            "missing parent-moves/{file}: {diag}"
        );
    }
    for file in ["answer-first.txt", "answer.txt"] {
        assert_eq!(
            read(&format!("parent-moves/{file}")),
            "{\"results\":[]}\n--- exit 0 ---\n",
            "{file}"
        );
    }
    let run = read_lineage_run(answer).unwrap();
    let rows = judge_parent_moves(&run);
    for suffix in [
        "pins",
        "not-seen",
        "builder-log",
        "taken",
        "ended-ok",
        "parent-sync",
    ] {
        let id = format!("moot-plain-9/parent-moves/{suffix}");
        assert!(
            rows.iter()
                .any(|row| row.answer == id && matches!(&row.outcome, RuleOutcome::Pass)),
            "{id}: {rows:?}"
        );
    }
    assert!(
        rows.iter().any(|row| {
            row.answer == "moot-plain-9/parent-moves/parent-sync"
                && matches!(&row.outcome, RuleOutcome::Pass)
                && row.owner.starts_with("recorded:")
        }),
        "{rows:?}"
    );
    let mut paths = Vec::new();
    for file in ["ninth/before.tsv", "ninth/after.tsv"] {
        let listing = read(file);
        assert!(!listing.is_empty(), "{file} is empty");
        let mut names = BTreeSet::new();
        for line in listing.lines() {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 3, "{file}: {line}");
            assert!(
                fields[0].starts_with("state/")
                    || fields[0].starts_with("clone/.ccting/")
                    || fields[0].starts_with("levels/"),
                "{file}: {line}"
            );
            assert!(
                !fields[1].is_empty() && fields[1].bytes().all(|b| b.is_ascii_digit()),
                "{file}: {line}"
            );
            assert!(
                fields[2].len() == 64 && fields[2].bytes().all(|b| b.is_ascii_hexdigit()),
                "{file}: {line}"
            );
            names.insert(fields[0].to_owned());
        }
        paths.push(names);
    }
    assert_eq!(paths[0], paths[1], "ninth-level path listing changed");
    let log = read("ninth/builder.log");
    let job_for = |folder: &str| {
        log.lines().any(|line| {
            let fields: Vec<_> = line.split_whitespace().collect();
            fields.len() >= 5
                && fields[1] == "job"
                && ["start", "end"].contains(&fields[2])
                && fields[4].trim_end_matches('/').ends_with(folder)
        })
    };
    assert!(job_for("levels/7-l7"), "{log}");
    assert!(!job_for("levels/8-request"), "{log}");
    for (k, name) in (1..).zip(["l1", "l2", "l3", "l4", "l5", "l6", "l7"]) {
        let fact = |key: &str| {
            facts
                .get(format!("{key}_{k}").as_str())
                .copied()
                .unwrap_or("")
        };
        let ends = |file: &str, last: &str| {
            read(&format!("first-call/level-{k}{file}"))
                .trim_end()
                .ends_with(last)
        };
        assert_eq!(fact("first_call_exit"), "75", "level {k}: {text}");
        assert!(
            ends(".txt", "--- exit 75 ---"),
            "level {k}: first-call/level-{k}.txt"
        );
        assert!(
            fact("status_building").starts_with("taken exit 75"),
            "level {k}: {text}"
        );
        assert!(
            read(&format!("first-call/level-{k}-status-building.json")).contains("\"indexBuild\""),
            "level {k}"
        );
        assert_eq!(fact("ready_exit"), "0", "level {k}: {text}");
        assert!(
            ends("-ready.txt", "--- exit 0 ---"),
            "level {k}: first-call/level-{k}-ready.txt"
        );
        assert!(
            fact("builder_line").ends_with(&format!("levels/{k}-{name}")),
            "level {k}: {text}"
        );
        assert!(
            read(&format!("first-call/level-{k}-builder.txt")).contains(" job start "),
            "level {k}"
        );
    }
    for file in [
        "level-8.txt",
        "level-8-status-building.json",
        "level-8-ready.txt",
        "level-8-builder.txt",
    ] {
        assert!(
            !answer.join("first-call").join(file).exists(),
            "unexpected first-call/{file}"
        );
    }
    for key in [
        "first_call_exit_8",
        "status_building_8",
        "ready_exit_8",
        "builder_line_8",
    ] {
        assert!(!facts.contains_key(key), "unexpected {key}: {text}");
    }
}

#[test]
fn done_16_sh_run_shape_records_a_level_not_ready() {
    let shape = run_corpus_shape(
        "moot",
        "plain-4",
        &[
            ("PARITY_LINEAGE_READY_S", "8"),
            ("FAKE_NOT_READY", "levels/2-sub-zone"),
            ("FAKE_PREBUILT", "levels/1-zone"),
            ("FAKE_FUZZY_FIRST", "levels/1-zone"),
        ],
        false,
        false,
        true,
    );
    let diag = format!("stdout: {}\nstderr: {}", shape.out.stdout, shape.out.stderr);
    assert_eq!(shape.out.code, 1, "{diag}");
    let text = fs::read_to_string(shape.answer.join("facts.tsv"))
        .unwrap_or_else(|error| panic!("facts.tsv: {error}; {diag}"));
    let facts: BTreeMap<_, _> = text
        .lines()
        .map(|line| line.split_once('\t').unwrap())
        .collect();
    let seconds = facts
        .get("not_ready")
        .and_then(|value| value.strip_prefix("level_2 "))
        .unwrap_or("");
    assert!(
        seconds.parse::<u64>().is_ok_and(|waited| waited >= 8),
        "not_ready: {text}"
    );
    let broke = facts.get("broke").copied().unwrap_or("");
    assert!(
        broke.starts_with("level_2: not ready after 8 seconds"),
        "broke: {text}"
    );
    let probe = fs::read_to_string(shape.answer.join("depth/ready-level-2.txt"))
        .unwrap_or_else(|error| panic!("depth/ready-level-2.txt: {error}; {diag}"));
    assert!(
        probe.trim_end().ends_with("--- exit 75 ---"),
        "depth/ready-level-2.txt: {probe}"
    );
    for (key, value) in [
        ("depth_level_1", "1"),
        ("depth_level_2", "2"),
        ("parent_level_2", "lineage-develop"),
        ("parent_level_3", "lineage-zone"),
        ("first_call_exit_1", "0 without parityLineage1"),
        (
            "status_building_1",
            "not taken: no building answer before ready",
        ),
        ("ready_exit_1", "0"),
        ("status_building_2", "taken exit 75"),
        ("rss_peak_kb_level_2", "2048"),
    ] {
        assert_eq!(facts.get(key).copied(), Some(value), "{key}: {text}");
    }
    for key in ["depth_level_3", "rss_peak_kb_level_3"] {
        assert!(!facts.contains_key(key), "unexpected {key}: {text}");
    }
    let stopped = fs::read_to_string(shape.answer.join("rss/level-3.json"))
        .unwrap_or_else(|error| panic!("rss/level-3.json: {error}; {diag}"));
    let stopped: serde_json::Value = serde_json::from_str(&stopped).unwrap();
    assert_eq!(
        stopped["summary"]["peak"]["totalRssKb"].as_u64(),
        Some(3072),
        "{stopped}"
    );
    let first = fs::read_to_string(shape.answer.join("first-call/level-1.txt"))
        .unwrap_or_else(|error| panic!("first-call/level-1.txt: {error}; {diag}"));
    assert!(
        first.trim_end().ends_with("--- exit 0 ---"),
        "first-call/level-1.txt: {first}"
    );
    assert!(
        !first.contains("\"parityLineage1\""),
        "first-call/level-1.txt: {first}"
    );
    let ready = fs::read_to_string(shape.answer.join("first-call/level-1-ready.txt"))
        .unwrap_or_else(|error| panic!("first-call/level-1-ready.txt: {error}; {diag}"));
    assert!(
        ready.contains("\"name\":\"parityLineage1\""),
        "first-call/level-1-ready.txt: {ready}"
    );
    assert!(
        !shape
            .answer
            .join("first-call/level-1-status-building.json")
            .exists(),
        "{diag}"
    );
}

#[test]
fn done_16_sh_run_shape_breaks_on_a_broken_level() {
    let mut failed = Vec::new();
    for (name, switch, folder, broke, absent, (probe, last)) in [
        (
            "query exit 1",
            "FAKE_QUERY_FAIL",
            "levels/2-sub-zone",
            "level_2: query exit 1",
            "not_ready",
            ("depth/ready-level-2.txt", "--- exit 1 ---"),
        ),
        (
            "uninitialized level",
            "FAKE_UNINITIALIZED",
            "levels/1-zone",
            "depth_level_2: initialized false",
            "depth_level_2",
            ("depth/ready-level-1.txt", "--- exit 0 ---"),
        ),
    ] {
        if std::panic::catch_unwind(|| {
            let shape = run_shape("plain-4", &[(switch, folder)], false, false);
            let diag = format!(
                "{name}: stdout: {}\nstderr: {}",
                shape.out.stdout, shape.out.stderr
            );
            assert_eq!(shape.out.code, 1, "{diag}");
            let text = fs::read_to_string(shape.answer.join("facts.tsv"))
                .unwrap_or_else(|error| panic!("facts.tsv: {error}; {diag}"));
            let facts: BTreeMap<_, _> = text
                .lines()
                .map(|line| line.split_once('\t').unwrap())
                .collect();
            assert_eq!(
                facts.get("broke").and_then(|value| value.split(',').next()),
                Some(broke),
                "{name}: {text}"
            );
            assert!(
                !facts.contains_key(absent),
                "{name}: unexpected {absent}: {text}"
            );
            let answer = fs::read_to_string(shape.answer.join(probe))
                .unwrap_or_else(|error| panic!("{name}: {probe}: {error}"));
            assert!(
                answer.trim_end().ends_with(last),
                "{name}: {probe}: {answer}"
            );
        })
        .is_err()
        {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn done_16_sh_run_shape_runs_large_isolated_and_sampled() {
    let shape = run_corpus_shape(
        "large",
        "sparse-4",
        &[("PARITY_LINEAGE_STOP", "sparse-set")],
        false,
        false,
        true,
    );
    let diag = format!("stdout: {}\nstderr: {}", shape.out.stdout, shape.out.stderr);
    assert_eq!(shape.out.code, 0, "{diag}");
    let read = |name: &str| {
        fs::read_to_string(shape.answer.join(name))
            .unwrap_or_else(|error| panic!("{name}: {error}; {diag}"))
    };
    let text = read("facts.tsv");
    let facts: BTreeMap<_, _> = text
        .lines()
        .map(|line| line.split_once('\t').unwrap())
        .collect();
    assert_eq!(
        facts.get("lineage_stop").copied(),
        Some("sparse-set"),
        "{text}"
    );
    assert!(
        !shape.answer.join("level-1").exists(),
        "levels compared after the sparse-set stop: {diag}"
    );
    assert!(
        !shape.answer.join("edit").exists(),
        "edit case ran after the sparse-set stop: {diag}"
    );
    assert_eq!(facts.get("corpus").copied(), Some("large"), "{text}");
    assert_eq!(
        facts.get("edited sparse-set/widened").copied(),
        Some("packages/kits/WorkPacketKit/WorkPacket.swift"),
        "{text}"
    );
    assert_eq!(facts.get("rss_match").copied(), Some("state-dir"), "{text}");
    for (level, peak) in [(1, "1024"), (2, "2048"), (3, "3072"), (4, "4096")] {
        let key = format!("rss_peak_kb_level_{level}");
        assert_eq!(
            facts.get(key.as_str()).copied(),
            Some(peak),
            "{key}: {text}"
        );
        let json: serde_json::Value =
            serde_json::from_str(&read(&format!("rss/level-{level}.json"))).unwrap();
        assert_eq!(
            json["summary"]["peak"]["totalRssKb"].to_string(),
            peak,
            "level {level}: {json}"
        );
        assert!(
            json["samples"]
                .as_array()
                .is_some_and(|samples| samples.len() >= 2),
            "level {level}: {json}"
        );
    }
    let line_of = |key: &str| {
        text.lines()
            .position(|line| line.split('\t').next() == Some(key))
            .unwrap_or_else(|| panic!("no {key}: {text}"))
    };
    for (earlier, later) in [
        ("rss_peak_kb_level_3", "parent_moves_commit"),
        ("parent_moves_commit", "rss_peak_kb_level_4"),
        ("edited sparse-set/widened", "rss_peak_kb_level_4"),
    ] {
        assert!(
            line_of(earlier) < line_of(later),
            "{earlier} not before {later}: {text}"
        );
    }
    let objects = fs::read_to_string(shape._root.path.join("clone-objects.txt"))
        .unwrap_or_else(|error| panic!("clone-objects.txt: {error}; {diag}"));
    assert!(!objects.is_empty(), "the run's clone holds no object files");
    let borrowed: Vec<_> = objects
        .lines()
        .filter(|line| !line.starts_with("1 ") || line.ends_with("/info/alternates"))
        .collect();
    assert!(
        borrowed.is_empty(),
        "the run's clone shares objects: {borrowed:?}"
    );
    let git = shape.work.join("corpus-large/.git");
    assert!(git.is_dir(), "large cache not prepared: {diag}");
    assert!(
        !git.join("objects/info/alternates").exists(),
        "large cache borrows objects through alternates"
    );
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
    assert!(
        linked.is_empty(),
        "large cache objects hardlinked: {linked:?}"
    );
}

#[test]
fn done_16_sh_run_shape_compares_four_levels() {
    let shape = run_shape(
        "sparse-4",
        &[("FAKE_STATUS_LATE", "levels/2-sub-zone")],
        false,
        true,
    );
    let diag = format!("stdout: {}\nstderr: {}", shape.out.stdout, shape.out.stderr);
    assert_eq!(shape.out.code, 0, "{diag}");
    let run = read_lineage_run(&shape.answer).unwrap();
    assert_eq!(run.fact("sparse_reference"), "full", "{diag}");
    for level in 1..=3 {
        assert_eq!(
            run.fact(&format!("scope_level_{level}")),
            "full",
            "level {level}: {diag}"
        );
    }
    assert_eq!(run.fact("depth_level_3"), "3", "{diag}");
    assert_eq!(run.fact("not_read_in_time_level_3"), "1", "{diag}");
    assert!(
        shape.answer.join("depth/level-3-not-read-1.json").is_file(),
        "{diag}"
    );
    assert!(
        render_lineage_report("sparse", std::slice::from_ref(&run), &[])
            .contains("| 3 (shape 3); notReadInTime 1 |"),
        "{diag}"
    );
    let rows = judge_lineage_run(&run);
    let tools = [
        "query",
        "callers-root",
        "callers-callee",
        "explore",
        "node",
        "callees",
        "impact",
        "files",
        "status",
    ];
    for level in 1..=3 {
        for tool in tools {
            let id = format!("moot-sparse-4/level-{level}/head-fresh/{tool}");
            assert!(
                rows.iter()
                    .any(|row| row.answer == id && row.outcome == RuleOutcome::Pass),
                "{id}: {rows:?}"
            );
        }
    }
    for (id, _, _) in &run.steps {
        if !id.contains("/level-") {
            assert!(
                rows.iter()
                    .any(|row| row.answer == *id && !matches!(row.outcome, RuleOutcome::Fail(_))),
                "{id}: {rows:?}"
            );
        }
    }
    for stage in ["committed", "committed-fresh"] {
        for tool in tools {
            for side in ["ting", "expected"] {
                let file = shape
                    .answer
                    .join(format!("outside-cone/{stage}/{tool}.{side}.txt"));
                assert!(file.is_file(), "missing {}", file.display());
            }
        }
    }
    let facts: BTreeMap<_, _> = run
        .facts
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    assert_eq!(
        facts.get("outside_cone_file"),
        Some(&"parity-outside/Outside.swift")
    );
    assert!(!facts.contains_key("sparse_config_level_1"));
    assert!(!facts.contains_key("sparse_patterns_level_1"));
    for level in 2..=4 {
        let config = format!("sparse_config_level_{level}");
        let patterns = format!("sparse_patterns_level_{level}");
        assert_eq!(
            facts.get(config.as_str()),
            Some(&"core.sparseCheckout=true core.sparseCheckoutCone=true")
        );
        let value = facts.get(patterns.as_str()).copied().unwrap_or("");
        assert!(value.starts_with("/* !/*/"), "{patterns}: {value}");
        assert!(
            value.split_whitespace().any(|p| p == "/parity-lineage/"),
            "{patterns}: {value}"
        );
        assert!(
            value
                .split_whitespace()
                .any(|p| p == "/apps/mootx01/Sources/MootInstallerCore/"),
            "{patterns}: {value}"
        );
    }
    let tree = facts.get("outside_cone_tree").copied().unwrap_or("");
    assert!(
        tree.starts_with("100644 blob ") && tree.ends_with("\tparity-outside/Outside.swift"),
        "{tree}"
    );
    let report = render_lineage_report("sparse", &[run], &rows);
    assert!(
        report.contains(
            "| 1 | match | match | match | match | match | match | match | match | match |"
        ),
        "{report}"
    );
}
