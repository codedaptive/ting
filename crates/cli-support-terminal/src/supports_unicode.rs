//! Whether the terminal is known to show UTF-8 glyphs.

/// True when the command line may print `UNICODE_GLYPHS`; `env` reads one environment variable and `windows` is
/// whether this is Windows. The fork's `supportsUnicode`, in order: `CCTING_ASCII=1` gives ASCII on any
/// terminal; `CCTING_UNICODE=1` gives Unicode; on Windows only the terminals `is-unicode-supported`
/// recognises (a legacy console's OEM codepage shows UTF-8 bytes as mojibake); elsewhere everything but the
/// Linux kernel console (`TERM=linux`).
pub fn supports_unicode(env: &dyn Fn(&str) -> Option<String>, windows: bool) -> bool {
    let is = |name: &str, value: &str| env(name).as_deref() == Some(value);
    if is("CCTING_ASCII", "1") {
        return false;
    }
    if is("CCTING_UNICODE", "1") {
        return true;
    }
    if windows {
        let set = |name: &str| env(name).is_some_and(|v| !v.is_empty());
        return set("CI")
            || set("WT_SESSION")
            || set("TERMINUS_SUBLIME")
            || is("ConEmuTask", "{cmd::Cmder}")
            || is("TERM_PROGRAM", "Terminus-Sublime")
            || is("TERM_PROGRAM", "vscode")
            || is("TERM", "xterm-256color")
            || is("TERM", "alacritty")
            || is("TERMINAL_EMULATOR", "JetBrains-JediTerm");
    }
    !is("TERM", "linux")
}
