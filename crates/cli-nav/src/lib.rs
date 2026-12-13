//! Command-line navigation queries and their presentation, the `explore`, `context` and `affected` commands, and the
//! `checkpoint` command (a report; `--fresh` syncs through the server's builder). Each command's CLI side asks the
//! machine server; its server side (the `*CliCommand` types) renders the answer from the server's open project.

pub mod checkpoint_command {
    pub use cli_nav_checkpoint::{checkpoint_command, CheckpointCliCommand};
    pub use cli_nav_snapshot::format_checkpoint_json;
}

pub mod explore_commands {
    pub use cli_nav_affected::{affected_command, AffectedCliCommand};
    pub use cli_nav_context::{context_command, explore_command, ContextCliCommand};
}

pub mod nav_commands {
    pub mod support {
        pub use cli_nav_support::strip_color_flags;
    }
    pub use cli_nav_cycles::cycles_command;
    pub use cli_nav_hierarchy::implementations_command;
    pub use cli_nav_listing::nav_command;
    pub use cli_nav_server::NavCliCommand;
}
