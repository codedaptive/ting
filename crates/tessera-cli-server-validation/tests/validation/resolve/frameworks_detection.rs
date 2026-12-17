//! The default framework detectors on mootx01-ce at commit `4e076e80da2779acfb84086b17f6173b0df5568e`.
//! The ignored test is a parity harness step; it reads `$PARITY_WORK/corpus`, or
//! `<checkout>/target/parity-work/corpus` when `PARITY_WORK` is unset. The pin is read, never checked out: the file
//! list comes from `git ls-tree` and file text from one long-lived `git cat-file --batch` process, both read-only. The
//! sample's working tree is not read. A missing sample fails the test.
//! Run: `make zone-test-one DIR=crates/tessera-cli-server-validation/tests/validation CARGO_TEST_ARGS='frameworks_detection -- --include-ignored'`.
//!
//! What this proves: the fifteen default detectors, run on the pin, name `swiftui` and `uikit` in registry order, and the
//! two files that make that so say what they cite. It does not prove the TypeScript runtime's answer: the fork
//! did not run here, and no runtime comparison is claimed.

mod detectors;

use std::cell::RefCell;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use ::resolve_base_model::context::ResolutionContext;
use ::resolve_frameworks::FrameworkRegistry;
use ::shared_model::Node;

const PIN: &str = "4e076e80da2779acfb84086b17f6173b0df5568e";

struct Batch {
    child: Child,
    stdin: ChildStdin,
    out: BufReader<ChildStdout>,
}

/// The pin as a resolution context: its files and their text. The graph reads answer no nodes, so the cics
/// detector, which asks `has_cobol_module` (the default reads each file's nodes), answers false from the empty graph,
/// not from the pin's files.
struct PinContext {
    files: Vec<String>,
    batch: RefCell<Batch>,
}

impl PinContext {
    fn open() -> PinContext {
        let repo = std::env::var_os("PARITY_WORK")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/parity-work"))
            .join("corpus");
        let listing = Command::new("git")
            .arg("-C").arg(&repo).args(["ls-tree", "-r", "-z", "--name-only", PIN])
            .output()
            .expect("run git ls-tree on the parity pin");
        assert!(
            listing.status.success(),
            "git ls-tree of the pin failed: {}",
            String::from_utf8_lossy(&listing.stderr)
        );
        let mut files: Vec<String> = listing
            .stdout
            .split(|b| *b == 0)
            .filter(|s| !s.is_empty())
            .map(|s| String::from_utf8_lossy(s).into_owned())
            .collect();
        files.sort();
        let mut child = Command::new("git")
            .arg("-C").arg(&repo).args(["cat-file", "--batch"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("start git cat-file on the parity pin");
        let stdin = child.stdin.take().expect("cat-file stdin");
        let out = BufReader::new(child.stdout.take().expect("cat-file stdout"));
        PinContext {
            files,
            batch: RefCell::new(Batch { child, stdin, out }),
        }
    }

    /// One file's text at the pin, read through the batch process.
    fn blob(&self, path: &str) -> Option<String> {
        let mut batch = self.batch.borrow_mut();
        writeln!(batch.stdin, "{PIN}:{path}").ok()?;
        batch.stdin.flush().ok()?;
        let mut header = String::new();
        batch.out.read_line(&mut header).ok()?;
        let parts: Vec<&str> = header.split_whitespace().collect();
        if parts.len() != 3 || parts[1] != "blob" {
            return None;
        }
        let size: usize = parts[2].parse().ok()?;
        let mut content = vec![0u8; size + 1];
        batch.out.read_exact(&mut content).ok()?;
        content.truncate(size);
        String::from_utf8(content).ok()
    }
}

impl Drop for PinContext {
    fn drop(&mut self) {
        let batch = self.batch.get_mut();
        let _ = batch.child.kill();
        let _ = batch.child.wait();
    }
}

impl ResolutionContext for PinContext {
    fn get_nodes_in_file(&self, _file_path: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_nodes_by_name(&self, _name: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_nodes_by_qualified_name(&self, _qualified_name: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_node_by_id(&self, _id: &str) -> Option<Node> {
        None
    }
    fn get_all_files(&self) -> Vec<String> {
        self.files.clone()
    }
    fn is_indexed_file(&self, path: &str) -> bool {
        self.files.binary_search_by(|f| f.as_str().cmp(path)).is_ok()
    }
    fn read_file(&self, path: &str) -> Option<String> {
        if self.is_indexed_file(path) {
            self.blob(path)
        } else {
            None
        }
    }
    fn file_exists(&self, path: &str) -> bool {
        self.is_indexed_file(path)
    }
    fn is_directory(&self, path: &str) -> bool {
        let prefix = format!("{path}/");
        self.files.iter().any(|f| f.starts_with(&prefix))
    }
    fn list_directories(&self, path: &str) -> Vec<String> {
        let prefix = if path.is_empty() { String::new() } else { format!("{path}/") };
        let mut dirs: Vec<String> = self
            .files
            .iter()
            .filter_map(|f| f.strip_prefix(&prefix)?.split_once('/').map(|(dir, _)| dir.to_string()))
            .collect();
        dirs.sort();
        dirs.dedup();
        dirs
    }
    fn get_supertype_nodes(&self, _node_id: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_unresolved_supertype_names(&self, _node_id: &str) -> Vec<String> {
        Vec::new()
    }
}
