use crate::discovery_support::{temp_tree, write};
use ::shared::{Language, NodeKind};
use ::source_files::ScanConfig;

#[test]
fn python_shebang_scripts_are_discovered_detected_and_extracted() {
    let tree = temp_tree("python-shebang");
    let source = "#!/usr/bin/env -S python3.12 -u\ndef main():\n    pass\n\nmain()\n";
    for (path, body) in [
        ("bin/codeteam-land", source),
        ("v1.2/land", "#!/usr/bin/python3\ndef run():\n    pass\n"),
        ("bin/tool", "#!/usr/bin/env python3\nprint('hi')\n"),
        ("bin/direct", "#!/usr/bin/python3.12\nprint('hi')\n"),
        ("bin/.pythonrc", "#!/usr/bin/env python3\nprint('hi')\n"),
        ("bin/deploy", "#!/bin/sh\necho hi\n"),
        ("bin/notes", "plain text\n"),
        ("bin/serve", "#!/usr/bin/env node\nconsole.log('hi');\n"),
        ("bin/ios", "#!/usr/bin/pythonista\nprint('hi')\n"),
    ] {
        write(&tree.root, path, body);
    }

    let mut files = ::source_files::scan_directory(&tree.root, &ScanConfig::default());
    files.sort();
    assert_eq!(
        files,
        vec!["bin/.pythonrc", "bin/codeteam-land", "bin/direct", "bin/tool", "v1.2/land"]
    );
    assert_eq!(
        ::source_files::detect_language("bin/codeteam-land", Some(source), None, Some(&tree.root)),
        Language::Python
    );
    assert_eq!(
        ::source_files::detect_language("bin/codeteam-land", None, None, Some(&tree.root)),
        Language::Python
    );
    let result = ::extract::extract_language_source("bin/codeteam-land", source, Language::Python).unwrap();
    assert!(result.nodes.iter().any(|node| node.kind == NodeKind::Function && node.name == "main"));
}
