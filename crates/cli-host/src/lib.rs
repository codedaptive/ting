//! Command-line server and builder startup, supervision, worktree hooks, the project registry command, install and
//! uninstall, and the CLI forms of the grep, blast, suspects, orphans and Xiu tools (symbol,
//! symbols-in, changed, references, reachable, orphaned-by, module-path, imports, inline-check and parse-check).

pub mod install {
    pub use cli_host_harness::{InstallEnv, InstallSystem};
    pub use cli_host_install::{install_command, uninstall_command};
}

pub mod tool_forms {
    pub mod refactor;
    pub mod blast { pub use cli_host_checks::blast_command; }
    pub mod orphans { pub use cli_host_checks::orphans_command; }
    pub mod suspects { pub use cli_host_checks::suspects_command; }
    pub use cli_host_checks::{blast_command, orphans_command, suspects_command};
    pub use cli_host_forms::ToolFormIndexGate;
    pub use cli_host_grep as grep;
    pub use cli_host_grep::grep_command;
    pub use cli_host_xiu as xiu;
    pub use cli_host_xiu::*;
}

pub use cli_host_hook as prompt_hook_command;
pub use cli_host_hook::prompt_hook_command;
pub use cli_host_project as project_command;
pub use cli_host_project::project_command;
pub use cli_host_server::*;
pub use install::{install_command, uninstall_command, InstallEnv, InstallSystem};
pub use tool_forms::{blast_command, grep_command, orphans_command, suspects_command};
pub use tool_forms::{changed_command, symbol_command, symbols_in_command};
