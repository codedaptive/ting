// codechi:test rit
use std::cell::OnceCell;
use std::collections::HashMap;

use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::shared::Language;

use super::export_memo::ExportMemo;
use super::imports_of::ImportsOf;
use super::jsx_file::JsxFile;

#[test]
fn each_imported_name_maps_to_the_project_file_it_resolves_to() {
    // 4fdda779 callback-synthesizer.ts:2069-2078: an import nothing resolves is left out.
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.jsx", "import Card from './Card';\nimport { Button } from 'antd';");
    ctx.add_file("src/Card.jsx", "export default function Card() {}");
    let (cfg, exports) = (ProjectConfig::default(), ExportMemo::default());
    let f = JsxFile::new(&ctx, &cfg, "src/a.jsx", &exports);
    let cell = OnceCell::new();
    let imports = f.imports(ImportsOf { cell: &cell, language: Language::Jsx });
    assert_eq!(imports, &HashMap::from([("Card".to_string(), "src/Card.jsx".to_string())]));
    assert!(std::ptr::eq(imports, f.imports(ImportsOf { cell: &cell, language: Language::Jsx })));
}
