// codechi:test zit
use super::test_suspect::sample;
use super::*;

#[test]
fn json_text_uses_two_space_indentation_and_fork_order() {
    assert_eq!(suspects_json_text(&[sample(1.0)]), r#"{
  "version": 1,
  "suspects": [
    {
      "targetId": "t",
      "targetName": "f",
      "targetQualifiedName": "T::f",
      "targetKind": "method",
      "targetFile": "t.rs",
      "targetLine": 3,
      "language": "rust",
      "flags": [
        "low-confidence"
      ],
      "definitions": 2,
      "score": 1,
      "edgeCount": 1,
      "edges": [
        {
          "callerId": "c",
          "callerName": "call",
          "callerFile": "c.rs",
          "line": null,
          "refName": null,
          "resolvedBy": "fuzzy",
          "confidence": 1,
          "flags": [
            "low-confidence"
          ]
        }
      ]
    }
  ]
}"#);
}
