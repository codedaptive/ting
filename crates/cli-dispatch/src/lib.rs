//! Dispatch the program arguments and process streams.

mod run;

pub use run::run;

use cli_support_server::ServeEnv;
use cli_support_terminal::Glyphs;
use std::io::{BufRead, Read, Stdin, Stdout, Write};
use std::path::Path;

/// The operations that need the program's server, builder, process and transport implementations.
pub struct Host {
    pub parent_pid: fn() -> u32,
    pub hook: fn(&mut dyn Read, &mut dyn Write) -> i32,
    pub builder: fn(&ServeEnv, Stdin, Stdout, &mut dyn Write) -> i32,
    pub daemon: fn(&[String], &ServeEnv, &Glyphs, &mut dyn Write, &mut dyn Write) -> i32,
    pub serve: fn(&[String], &Path, &ServeEnv, bool, &mut dyn BufRead, Stdout, &mut dyn Write) -> i32,
    pub botlink: fn(&[String], &ServeEnv, Option<&Path>, &mut dyn Read, &mut dyn Write) -> i32,
    pub maintenance: fn(
        &str, &[String], &Path, &ServeEnv, &Glyphs, bool, &mut dyn BufRead, &mut dyn Write, &mut dyn Write,
    ) -> i32,
}
