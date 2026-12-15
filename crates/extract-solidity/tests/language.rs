use extract_base_context::contracts::language;
use extract_probes::memory_walk;
use shared_model::Language;

#[test]
fn solidity_grammar() {
    language(
        &extract_solidity::solidity::SolidityExtractor, Language::Solidity, "a.sol",
        "contract Box { uint public size; }", memory_walk,
    );
}
