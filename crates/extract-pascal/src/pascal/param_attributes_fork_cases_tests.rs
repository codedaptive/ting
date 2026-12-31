// codechi:test rit
use super::fork_case_tests_support::compare;

macro_rules! case {
    ($test:ident, $file:literal) => {
        #[test]
        #[ignore = "reads fixtures from disk"]
        fn $test() {
            compare(include_str!(concat!("../../fixtures/fork_cases/param_attributes/", $file, ".pas")),
                include_str!(concat!("../../fixtures/fork_cases/param_attributes/", $file, ".pas.fork.rows")));
        }
    };
}

// pascal-param-attributes.test.ts:78,99,105
case!(fork_cases_remaining_attribute_members_signature_and_calls, "min");
// pascal-param-attributes.test.ts:91
case!(fork_cases_remaining_attribute_last_parameter, "min_last");
// pascal-param-attributes.test.ts:114
case!(fork_cases_remaining_stacked_parameter_attributes, "people");

// pascal-param-attributes.test.ts:99-102
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_remaining_written_attribute_signature() {
    let graph = extract_base::tree_sitter::extract_tree_sitter("Min.pas", include_str!("../../fixtures/fork_cases/param_attributes/min.pas"), &super::PascalExtractor);
    let node = graph.nodes.iter().find(|n| n.qualified_name == "TMin::WithRef").unwrap();
    assert_eq!(node.signature.as_deref(), Some("(const [ref] AValue: Integer; const AOther: string)"));
}

// pascal-param-attributes.test.ts:156-158
#[test]
#[ignore = "reads fixtures from disk"]
fn fork_cases_remaining_stacked_attribute_signatures() {
    let graph = extract_base::tree_sitter::extract_tree_sitter("People.pas", include_str!("../../fixtures/fork_cases/param_attributes/people.pas"), &super::PascalExtractor);
    let signature = |name: &str| graph.nodes.iter().find(|n| n.qualified_name == name).unwrap().signature.as_deref();
    assert_eq!(signature("TPeopleController::CreatePerson"), Some("([MVCFromBody] const Person: TPerson): IMVCResponse"));
    assert_eq!(signature("TRec::CopyFrom"), Some("([ref] const Source: TRec)"));
}
