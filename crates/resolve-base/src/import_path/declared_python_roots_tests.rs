// codechi:test zut
use super::declared_python_roots::declared_python_roots;
use std::collections::HashMap;

#[test]
fn package_config_roots() {
    for (label, toml, cfg, expected) in [
        (
            "setuptools and cfg order",
            "[tool.setuptools.packages.find]\nwhere = ['one',\n 'two', '../bad']\n\
             [tool.setuptools.package-dir]\n\"\" = 'three'\n\
             [tool.setuptools]\npackage-dir = {'' = 'four'}",
            "[options]\npackage_dir =\n    = five\n[options.packages.find]\nwhere = six",
            vec!["s/one", "s/two", "s/three", "s/four", "s/five", "s/six"],
        ),
        (
            "poetry from entries",
            "[tool.poetry]\npackages = [\n{include='a', from='one'},\n{from=\"two\"}\n]",
            "",
            vec!["s/one", "s/two"],
        ),
        (
            "hatch parents",
            "[tool.hatch.build.targets.wheel]\npackages = ['a/b/pkg', 'pkg', 'lib/c']",
            "",
            vec!["s/a/b", "s/lib"],
        ),
        ("inline cfg", "", "[options]\npackage_dir = = lib", vec!["s/lib"]),
        ("wrong files", "[options.packages.find]\nwhere = x", "[tool.setuptools.packages.find]\nwhere = ['y']", vec![]),
    ] {
        let files = HashMap::from([("s/pyproject.toml", toml), ("s/setup.cfg", cfg)]);
        let roots = declared_python_roots("s", &|path| files.get(path).map(|s| s.to_string()));
        assert_eq!(roots, expected, "{label}");
    }
}
