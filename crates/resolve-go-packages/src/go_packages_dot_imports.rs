//! `GoPackages::dot_imports`.

use std::rc::Rc;
use std::sync::LazyLock;

use regex::Regex;
use resolve_base_model::context::ResolutionContext;

use crate::go_dot_imports::GoDotImports;
use crate::go_packages::GoPackages;

// Compile errors yield no match: the file then dot-imports nothing.
// A line opening another top-level declaration, which ends the imports.
static DECLARATION: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^(?:func|type|var|const)(?-u:\b)"));
// A dot import, single (`import . "path"`) or a block's spec (`. "path"`).
static DOT_IMPORT: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r#"^\s*(?:import\s+)?\.\s+"([^"]+)""#));

impl GoPackages {
    /// The packages `file` dot-imports, read from its lines up to the first other top-level declaration: the project
    /// directory of each one the project holds, and whether one is from outside the project. A relative or
    /// `/internal/` path is the project's own, mapped or not, so it is neither (fork
    /// `src/resolution/name-matcher.ts:26745-26763`, `goDotImports`).
    pub fn dot_imports(&self, ctx: &dyn ResolutionContext, file: &str) -> Rc<GoDotImports> {
        if let Some(hit) = self.dot_imports.borrow().get(file) {
            return Rc::clone(hit);
        }
        let mut found = GoDotImports::default();
        if let (Some(lines), Ok(declaration), Ok(dot_import)) =
            (self.lines(ctx, file), DECLARATION.as_ref(), DOT_IMPORT.as_ref())
        {
            for line in lines.iter().take_while(|line| !declaration.is_match(line)) {
                let Some(path) = dot_import.captures(line).and_then(|c| c.get(1)) else {
                    continue;
                };
                let path = path.as_str();
                match self.package_dir(ctx, path, file) {
                    Some(dir) => found.dirs.push(dir),
                    None if !path.starts_with('.') && !path.contains("/internal/") => found.outside = true,
                    None => {}
                }
            }
        }
        let found = Rc::new(found);
        self.dot_imports.borrow_mut().insert(file.to_string(), Rc::clone(&found));
        found
    }
}
