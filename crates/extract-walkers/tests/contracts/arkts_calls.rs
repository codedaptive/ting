//! Expected decorators and calls are from fork 4fdda779's extractFromSource on this exact source as Calls.ets.

use serde_json::Value;
use ::shared_model::{ExtractionResult};

const SOURCE: &str = r#"@Entry
@Component
struct Screen {
  @State count: number = 0
  @Prop @Watch('x') v: string = ''
  @Builder renderItem() { Text(this.v) }
  build() {
    Column({space: 8}) { Text(this.title).fontSize(16).onClick(this.handleTap) }.height('100%')
    Image(x).width(10).onClick(this.f)
    this.vm.load()
    svc.save()
    Column() {
      Row() {
        Text('nested')
      }
      .onClick(this.h)
    }
  }
}
@Builder function makeItem() { Text('item') }
@Extend(Text) function fancy() { .fontSize(12) }
@Component export struct Exported { build() { Text('exported') } }
"#;

fn extract() -> ExtractionResult {
    let walker = extract_walkers::non_kernel_walker_extractor(
        shared_model::Language::Arkts, "Calls.ets", SOURCE,
    ).expect("native route");
    extract_base::tree_sitter::extract_tree_sitter_timed(
        "Calls.ets", SOURCE, walker.as_ref(), &extract_base::ExtractCancel::new(),
    ).expect("native extraction")
}

#[test]
fn zit_arkts_decorators_match_fork() {
    let result = extract();
    let nodes: Vec<Value> = result.nodes.iter().map(|n| serde_json::to_value(n).unwrap()).collect();
    for (name, decorators) in [
        ("Screen", vec!["Entry", "Component"]),
        ("count", vec!["State"]),
        ("v", vec!["Prop", "Watch"]),
        ("renderItem", vec!["Builder"]),
        ("makeItem", vec!["Builder"]),
        ("fancy", vec!["Extend"]),
        ("Exported", vec!["Component"]),
    ] {
        let node = nodes.iter().find(|node| node["name"] == name).unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(node["decorators"], serde_json::json!(decorators), "{name}");
    }
}

#[test]
fn zit_arkts_component_calls_match_fork() {
    let result = extract();
    let refs: Vec<Value> = result.unresolved_references.iter().map(|r| serde_json::to_value(r).unwrap())
        .filter(|r| r["referenceKind"] == "calls").collect();
    let build = "method:768a3965a2368d1cbde397d952d967b3";
    let expected = [
        ("Text", 6, 26, "method:e947dda1735a2df474dedac737883a6b"),
        ("Column", 8, 4, build), (".height", 8, 81, build), ("Text", 8, 25, build),
        (".fontSize", 8, 42, build), (".onClick", 8, 55, build), ("handleTap", 8, 63, build),
        ("Image", 9, 4, build), (".width", 9, 13, build), (".onClick", 9, 23, build),
        ("f", 9, 31, build), ("vm.load", 10, 9, build), (".save", 11, 8, build),
        ("Column", 12, 4, build), ("Row", 13, 6, build), (".onClick", 16, 7, build),
        ("h", 16, 15, build), ("Text", 14, 8, build),
        ("Text", 20, 31, "function:db61c80787680bdb3f73cbc20ce0f004"),
        (".fontSize", 21, 34, "function:c82683ef787884faece5c0b94221229d"),
        ("Text", 22, 46, "method:e2f7875bbb965f6a0ac0d45cd4bf698a"),
    ];
    let tuple = |r: &Value| (
        r["referenceName"].as_str().unwrap().to_owned(),
        r["line"].as_u64().unwrap(), r["column"].as_u64().unwrap(),
        r["fromNodeId"].as_str().unwrap().to_owned(),
    );
    let mut actual: Vec<_> = refs.iter().map(tuple).collect();
    let mut expected: Vec<_> = expected.into_iter().map(|(n, l, c, f)| (n.to_owned(), l, c, f.to_owned())).collect();
    actual.sort();
    expected.sort();
    assert_eq!(actual, expected);
}
