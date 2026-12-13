//! `<program>-botLink`: the botlink command by the name the binary is invoked as.

use ::shared::PROGRAM_NAME;

/// The command line `run` dispatches on, given the program's `argv0` and `args` (after it), as mootx01's
/// argv0 dispatch: invoked as `<program>-botLink` (any directory), `botlink` is put first, unless `args`
/// already start with it; any other name leaves `args` as they are.
pub fn botlink_argv(argv0: Option<&str>, args: Vec<String>) -> Vec<String> {
    let invoked = argv0.map(|path| path.rsplit('/').next().unwrap_or(path));
    if invoked != Some(botlink_invocation_name().as_str()) || args.first().is_some_and(|a| a == "botlink") {
        return args;
    }
    std::iter::once("botlink".to_string()).chain(args).collect()
}

/// The invocation name that runs `botlink`: `PROGRAM_NAME` then `-botLink`, as mootx01's `mootx01-botLink`
/// (capital L included). A link of that name to the binary is the whole surface a cloud agent is given. It is
/// built at run time because `concat!` takes only literals and `PROGRAM_NAME` is a const.
fn botlink_invocation_name() -> String {
    format!("{PROGRAM_NAME}-botLink")
}
