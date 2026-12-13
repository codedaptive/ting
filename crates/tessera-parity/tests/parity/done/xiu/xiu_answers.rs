//! Everything done-11.sh wrote to its ANSWERS folder, held in memory.
use std::collections::BTreeMap;

/// The ANSWERS folder: `facts.tsv` as a map, `list.json`'s text, `calls/<case>.json` by case, the copied files of
/// `bytes/<case>/<path>` by (case, repo-relative path), `cli/<spec name>.out` and `cli/<spec name>.err` by spec name,
/// and `manifest/<digest key>.txt` (one `shasum` line per file the digest covers) by digest key.
#[derive(Clone, Debug, Default)]
pub struct XiuAnswers {
    pub facts: BTreeMap<String, String>,
    pub list: String,
    pub calls: BTreeMap<String, String>,
    pub bytes: BTreeMap<(String, String), Vec<u8>>,
    pub cli: BTreeMap<String, String>,
    pub cli_err: BTreeMap<String, String>,
    pub manifests: BTreeMap<String, String>,
}
