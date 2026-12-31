// codechi:test zut
use super::kebab_to_pascal;

#[test]
fn upper_cases_each_part() {
    assert_eq!(kebab_to_pascal("my-button"), "MyButton");
    assert_eq!(kebab_to_pascal("keep-alive"), "KeepAlive");
    assert_eq!(kebab_to_pascal("a--b-"), "AB");
    assert_eq!(kebab_to_pascal("x1-y_z"), "X1Y_z");
}
