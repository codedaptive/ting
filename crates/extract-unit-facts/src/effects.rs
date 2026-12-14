use super::{BTreeMap, Node, Text};

pub fn aliases(n: Node, s: Text, known: &mut BTreeMap<String, String>) {
    let raw = s(n).trim_start_matches("pub ").trim_end_matches(';');
    let (root, items) = if let Some(rest) = raw.strip_prefix("from ") {
        let Some((module, items)) = rest.split_once(" import ") else {
            return;
        };
        (format!("{module}."), items)
    } else if let Some(rest) = raw.strip_prefix("import ") {
        (String::new(), rest)
    } else if let Some(rest) = raw.strip_prefix("use ") {
        if let Some((root, items)) = rest.split_once("::{") {
            (format!("{root}::"), items)
        } else {
            (String::new(), rest)
        }
    } else {
        return;
    };
    for entry in items.trim_matches(['(', ')', '}']).split(',') {
        let entry = entry.trim();
        let (name, alias) = entry
            .split_once(" as ")
            .unwrap_or((entry, entry.rsplit("::").next().unwrap_or(entry)));
        known.insert(alias.into(), format!("{root}{name}"));
    }
}

pub fn effect(fun: &str, python: bool, known: &BTreeMap<String, String>) -> Option<String> {
    let fun = fun.trim_start_matches("::");
    let head = fun.split(['.', ':', '(']).next()?;
    let full = known
        .get(head)
        .map_or_else(|| fun.to_string(), |prefix| format!("{prefix}{}", &fun[head.len()..]));
    let yes = if python {
        matches!(
            full.as_str(),
            "open"
                | "io.open"
                | "builtins.open"
                | "os.open"
                | "os.popen"
                | "os.system"
                | "sqlite3.connect"
                | "socket.socket"
                | "socket.create_connection"
                | "subprocess.run"
                | "subprocess.Popen"
                | "subprocess.call"
                | "subprocess.check_call"
                | "subprocess.check_output"
        ) || full.starts_with("pathlib.Path(")
            && [".open", ".read_text", ".write_text", ".read_bytes", ".write_bytes"]
                .iter()
                .any(|tail| full.ends_with(tail))
    } else {
        matches!(
            full.as_str(),
            "std::fs::File::open"
                | "std::fs::File::create"
                | "std::fs::File::create_new"
                | "std::fs::read"
                | "std::fs::read_dir"
                | "std::fs::read_to_string"
                | "std::fs::write"
                | "std::fs::copy"
                | "std::net::TcpListener::bind"
                | "std::net::TcpStream::connect"
                | "std::net::UdpSocket::bind"
                | "std::os::unix::net::UnixStream::connect"
                | "std::os::unix::net::UnixListener::bind"
                | "rusqlite::Connection::open"
                | "rusqlite::Connection::open_with_flags"
        ) || full.starts_with("std::process::Command::new(")
            && [".spawn", ".output", ".status"].iter().any(|t| full.ends_with(t))
            || full.starts_with("std::fs::OpenOptions::new(") && full.ends_with(".open")
    };
    yes.then(|| full.split('(').next().unwrap_or(&full).to_string())
}
