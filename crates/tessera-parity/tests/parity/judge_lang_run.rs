//! Whether one language's run gives a usable answer set.
use crate::answer_json::answer_json;
use crate::lang_outcome::LangOutcome;
use crate::status_text_facts::status_text_facts;

/// The outcome of one language from its run `state` (bin/lang-harness.sh writes it) and, for an answered run, the
/// text of its normalised status answer: JSON (`status/json`, read with answer_json) or MCP text (`status/text`,
/// read with status_text_facts):
/// - `no-location` (LANG_TEST_DIR is missing) and `no-sample` (the sample is not at its commit): skipped;
/// - `index-failed`: failed;
/// - `no-golden` (a Tessera run with no fork golden to compare with): failed;
/// - `answered`: failed when the status answer is missing or in neither form; else passed only when the index
///   holds nodes and lists `indexed_as` among its languages (the language the sample is for, or the file language
///   that carries it: cfquery lives in cfml files). A sample that indexes to nothing is a failure, not a pass;
/// - any other state: failed, naming it.
pub fn judge_lang_run(state: &str, status: Option<&str>, indexed_as: &str) -> LangOutcome {
    match state {
        "no-location" => LangOutcome::Skipped("LANG_TEST_DIR does not exist".into()),
        "no-sample" => LangOutcome::Skipped("the sample is not checked out at its commit".into()),
        "index-failed" => LangOutcome::Failed("the index build failed".into()),
        "no-golden" => LangOutcome::Failed("no fork golden to compare with".into()),
        "answered" => judge_status(status, indexed_as),
        other => LangOutcome::Failed(format!("unknown run state '{other}'")),
    }
}

fn judge_status(status: Option<&str>, indexed_as: &str) -> LangOutcome {
    let Some((nodes, languages)) = status.and_then(status_facts) else {
        return LangOutcome::Failed("no status answer".into());
    };
    if nodes == 0 {
        return LangOutcome::Failed("the sample indexes to an empty graph".into());
    }
    if !languages.iter().any(|l| l == indexed_as) {
        return LangOutcome::Failed(format!("{indexed_as} is not among the indexed languages"));
    }
    LangOutcome::Passed
}

/// The node count and language names of a status answer, from its JSON form or else its MCP text form.
fn status_facts(text: &str) -> Option<(u64, Vec<String>)> {
    let Some(json) = answer_json(text) else {
        return status_text_facts(text);
    };
    let languages = json["languages"]
        .as_array()
        .map(|ls| ls.iter().filter_map(|l| l.as_str().map(String::from)).collect())
        .unwrap_or_default();
    Some((json["nodeCount"].as_u64().unwrap_or(0), languages))
}
