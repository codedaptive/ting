use search_api::contracts;
use search_memory::MemorySearch;

#[test]
fn reads() {
    contracts::reads(&MemorySearch(vec![contracts::definition()]));
}
