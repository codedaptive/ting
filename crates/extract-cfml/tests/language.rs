use extract_base_context::contracts::language;
use extract_probes::memory_walk;
use extract_cfml::{cfquery::CfqueryExtractor, cfscript::CfscriptExtractor};
use shared_model::Language;

#[test]
fn script_and_query_grammars() {
    language(&CfscriptExtractor, Language::Cfscript, "a.cfs", "function run() { return 1; }", memory_walk);
    language(&CfqueryExtractor, Language::Cfquery, "a.cfq", "SELECT * FROM pages WHERE id = #getSiteId()#", memory_walk);
}
