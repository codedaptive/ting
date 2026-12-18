pub(super) fn asks_for_json(command: &str, args: &[String]) -> bool {
    let end = args.iter().position(|arg| arg == "--").unwrap_or(args.len());
    let args = &args[..end];
    args.iter().any(|arg| arg == "--json" || (command == "status" && arg == "-j"))
        || (command == "context" && last_format(args) == Some("json"))
}

fn last_format(args: &[String]) -> Option<&str> {
    let mut format = None;
    let mut words = args.iter();
    while let Some(arg) = words.next() {
        if arg == "--format" {
            format = words.next().map(String::as_str);
        } else if let Some(value) = arg.strip_prefix("--format=") {
            format = Some(value);
        }
    }
    format
}
