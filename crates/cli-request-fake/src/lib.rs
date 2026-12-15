//! Guard argument-only tests against any server or lock access.

/// Every operation is unexpected when the parser should exit locally.
pub const NO_CONTACT: cli_support_requests::Server = cli_support_requests::Server {
    command: |_, request| panic!("unexpected command {}", request.command),
    quiet: |_, request| panic!("unexpected quiet command {}", request.command),
    tool: |_, name, _, _, _| panic!("unexpected tool {name}"),
    rebuilding: |root, _| panic!("unexpected rebuild probe at {}", root.display()),
};
