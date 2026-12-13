//! The credited file list follows the files shown in the answer.
use std::any::Any;
use std::sync::Mutex;
use serde_json::{json, Value};
use super::indexed_repo::IndexedRepo;
use tool_protocol::contracts::{Credit, TestSavings};
use super::tokens_saved_session::{args, call, call_with_slot, repo};

// SHA-256 of the fixture bytes, calculated independently of the tool's hash implementation.
fn hashes(paths: &[String]) -> Credit {
    let values = [
        ("src/hit00.ts", "78951ad1fe65f469eb503274d85dcd4628aace65bb7dc4214d80d6ea43707cd5"),
        ("src/hit01.ts", "e1a2e3f7fecdb123df948dccdb359eb47145a818d1c0389f0e42fdabde1c6eb6"),
        ("src/hit02.ts", "9b6e793112238be8db1be7c7455823b163cddab63b5e23273df694cef802b6aa"),
        ("src/hit03.ts", "9d7dcec06ea074977b89154bed35577f73d2a4b15c5684dfb5f163f4cb2de0b3"),
        ("src/hit04.ts", "0e6734d9f1e60dc923f3adbcbf1cbbe7a8f92d30ea684fdcbe380327b9fbddfb"),
        ("src/hit05.ts", "a500b467187ba7ccf543b41de19a7706e7fd0f2f7bf6a04fb4040e18a3e15784"),
        ("src/hit06.ts", "fdb29b52ad9021295169be6bc85e590142616a388a7741a33bcc25202dd0e7fd"),
        ("src/hit07.ts", "5b741d42c94addcb046caf4a6899765ec544c458f95ae0ad58f14477ee7132a7"),
        ("src/hit08.ts", "4dee6edc9367a8657990e106c74a9e76ffe9b4edc4a33cea58ab3dd828bf5898"),
        ("src/hit09.ts", "322ba914584c102425444b044a6fa7b650043903d8abe57064dab7e572bf8f3d"),
        ("src/hit10.ts", "1de166660c4a75f5ccccd67e4933920c90da2c8a3f44551e9a49a2b775ba33d7"),
        ("src/hit11.ts", "e938ad00d3ee8b8091377206ab777eab420f496ba5c45d61870411cffb94610c"),
        ("src/alpha.ts", "3ec20e4d2e02e79f31fbd654a956c6edf233ea512a495cee0e2b52d8852db2e9"),
        ("src/beta.ts", "83ade469dd3918ab5edb5d39d28d23dee7796af799572c43541bc7fa7b3dbfbd"),
        ("src/target.ts", "4ec63fa3db763ebe9f601883eb0da75da0a842ae1245214f98169bc228c695a5"),
        ("src/defa.ts", "60d02d78e25e0e1477750a3b287d67cec6470a442a64ef83b592692754ad4247"),
        ("src/defb.ts", "8371ed184955801b2dfba584200a53ff5327167a06766d70f90d33d7c48265d8"),
        ("src/calla.ts", "5ba9531353d576fd52ac42c66b53e26a7cfef88a1d8f3934a558deb8b191f524"),
        ("src/callb.ts", "5d04eb89ed99b85fd41f844ef607ce076dd8791781332a8866136f130dda9700"),
        ("src/longa.ts", "660ca6323c718d98fc66075374dcf4ca3fa470c0577359653c2900732d46d483"),
        ("src/longb.ts", "660ca6323c718d98fc66075374dcf4ca3fa470c0577359653c2900732d46d483"),
        ("src/longc.ts", "660ca6323c718d98fc66075374dcf4ca3fa470c0577359653c2900732d46d483"),
    ];
    paths.iter().map(|path| {
        let hash = values.iter().find(|(name, _)| *name == path).unwrap().1;
        (path.clone(), hash.to_string())
    }).collect()
}

fn tokens_saved_baseline_search_caps_distinct_files_in_shown_order() {
    let files: Vec<_> = (0..12).map(|i| (
        format!("src/hit{i:02}.ts"),
        format!("export function commonToken{i:02}() {{ return {i}; }}\n"),
    )).collect();
    let refs: Vec<_> = files.iter().map(|(path, text)| (path.as_str(), text.as_str())).collect();
    let repo = IndexedRepo::new("tokens-saved-cap", &refs);
    let savings = TestSavings::new(false);
    let result = call(&repo, "search", json!({"query": "commonToken", "limit": 20}), Some(&savings));
    let text = &result.content[0].text;
    let mut shown: Vec<_> = files.iter().map(|(path, _)| (text.find(path).expect("missing search hit"), path.clone())).collect();
    shown.sort_by_key(|(position, _)| *position);
    let expected: Vec<_> = shown.into_iter().take(8).map(|(_, path)| path).collect();
    let credits = savings.credits.lock().unwrap();
    assert_eq!(credits.len(), 1);
    assert_eq!(credits[0], hashes(&expected));
}

fn tokens_saved_baseline_callers_follow_shown_callers_and_repeat_credits_zero() {
    let repo = repo();
    let savings = TestSavings::new(false);
    let first = call(repo, "callers", args("callers"), Some(&savings));
    let text = &first.content[0].text;
    let mut shown: Vec<_> = ["src/alpha.ts", "src/beta.ts"].into_iter()
        .map(|path| (text.find(path).expect("missing caller"), path.to_string())).collect();
    shown.sort_by_key(|(position, _)| *position);
    let paths: Vec<_> = shown.into_iter().map(|(_, path)| path).collect();
    assert!(!text.contains("src/target.ts"), "{text}");
    let expected = hashes(&paths);
    call(repo, "callers", args("callers"), Some(&savings));
    assert_eq!(*savings.credits.lock().unwrap(), vec![expected.clone(), expected]);
    let records = savings.records.lock().unwrap();
    assert_eq!(records.len(), 2);
    assert!(records[0].3 > 0);
    assert_eq!(records[1].3, 0);
}

fn tokens_saved_baseline_callers_json_credits_each_definitions_shown_callers() {
    let files = [
        ("src/defa.ts", "export function sharedTarget() { return 1; }\n"),
        ("src/defb.ts", "export function sharedTarget() { return 2; }\n"),
        ("src/calla.ts", "import { sharedTarget } from './defa';\nexport function callerA() { return sharedTarget(); }\n"),
        ("src/callb.ts", "import { sharedTarget } from './defb';\nexport function callerB() { return sharedTarget(); }\n"),
    ];
    let repo = IndexedRepo::new("tokens-saved-callers-json", &files);
    let savings = TestSavings::new(false);
    let result = call(&repo, "callers", json!({"symbol": "sharedTarget", "format": "json", "limit": 1}), Some(&savings));
    let answer: Value = serde_json::from_str(&result.content[0].text).unwrap();
    let definitions = answer["definitions"].as_array().unwrap();
    assert_eq!(definitions.len(), 2, "{answer}");
    assert_eq!(answer["callers"].as_array().unwrap().len(), 1, "{answer}");
    for (definition, caller) in [("src/defa.ts", "src/calla.ts"), ("src/defb.ts", "src/callb.ts")] {
        let entry = definitions.iter().find(|row| row["definition"]["filePath"] == definition).unwrap();
        assert_eq!(entry["callers"].as_array().unwrap().len(), 1, "{answer}");
        assert_eq!(entry["callers"][0]["filePath"], caller, "{answer}");
    }
    let mut paths = Vec::new();
    for node in answer["targets"].as_array().unwrap().iter()
        .chain(definitions.iter().flat_map(|entry| entry["callers"].as_array().unwrap()))
        .chain(answer["callers"].as_array().unwrap()) {
        let path = node["filePath"].as_str().unwrap().to_string();
        if !paths.contains(&path) { paths.push(path); }
    }
    let credits = savings.credits.lock().unwrap();
    assert_eq!(credits.len(), 1);
    assert_eq!(credits[0], hashes(&paths));
}

fn tokens_saved_baseline_explore_fallback_credits_its_files() {
    let savings = TestSavings::new(false);
    let slot: Mutex<Option<Box<dyn Any + Send + Sync>>> = Mutex::new(Some(Box::new(String::new())));
    let result = call_with_slot(repo(), "explore", args("explore"), Some(&savings), &slot);
    let text = &result.content[0].text;
    assert!(text.contains("src/target.ts"), "{text}");
    // Explore credits the files of the sections it shows; targetShared's answer has the one section, src/target.ts
    // (alpha and beta appear only on its call-path lines).
    let credits = savings.credits.lock().unwrap();
    assert_eq!(credits.len(), 1);
    assert_eq!(credits[0], hashes(&["src/target.ts".to_string()]));
}

fn tokens_saved_baseline_search_credits_only_printed_hits() {
    let source = format!("export function longNeedle({}: string) {{ return 1; }}\n", "x".repeat(9000));
    let paths = ["src/longa.ts", "src/longb.ts", "src/longc.ts"];
    let files: Vec<_> = paths.iter().map(|path| (*path, source.as_str())).collect();
    let repo = IndexedRepo::new("tokens-saved-search-cut", &files);
    let savings = TestSavings::new(false);
    let result = call(&repo, "search", json!({"query": "longNeedle", "limit": 100}), Some(&savings));
    let text = &result.content[0].text;
    let mut shown: Vec<_> = paths.iter().filter_map(|path| text.find(path).map(|position| (position, path.to_string()))).collect();
    shown.sort_by_key(|(position, _)| *position);
    assert!(!shown.is_empty() && shown.len() < paths.len() && shown.len() < 8, "search did not cut the fixture: {text}");
    let expected: Vec<_> = shown.into_iter().take(8).map(|(_, path)| path).collect();
    let credits = savings.credits.lock().unwrap();
    assert_eq!(credits.len(), 1);
    assert_eq!(credits[0], hashes(&expected));
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        tokens_saved_baseline_search_caps_distinct_files_in_shown_order,
        tokens_saved_baseline_callers_follow_shown_callers_and_repeat_credits_zero,
        tokens_saved_baseline_callers_json_credits_each_definitions_shown_callers,
        tokens_saved_baseline_explore_fallback_credits_its_files,
        tokens_saved_baseline_search_credits_only_printed_hits,
    );
}
