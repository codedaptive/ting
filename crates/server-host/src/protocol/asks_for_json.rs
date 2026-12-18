pub(super) fn asks_for_json(command: &str, args: &[String]) -> bool {
    args.iter()
        .take_while(|arg| *arg != "--")
        .any(|arg| arg == "--json" || (command == "status" && arg == "-j"))
}
