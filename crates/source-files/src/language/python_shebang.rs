pub(crate) fn python_shebang(source: &str) -> bool {
    let Some(line) = source.strip_prefix("#!").and_then(|rest| rest.lines().next()) else {
        return false;
    };
    let mut tokens = line.split_whitespace();
    let Some(program) = tokens.next().map(basename) else {
        return false;
    };
    if program != "env" {
        return python_name(program);
    }
    while let Some(token) = tokens.next() {
        match token {
            "-u" | "--unset" | "-C" | "--chdir" | "-P" => {
                tokens.next();
            }
            _ if token.starts_with('-') || token.contains('=') => continue,
            _ => return python_name(basename(token)),
        }
    }
    false
}

fn basename(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

fn python_name(name: &str) -> bool {
    let Some(version) = name.strip_prefix("python") else {
        return false;
    };
    if matches!(version, "" | "3") {
        return true;
    }
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    version.split_once('.').is_some_and(|(major, minor)| digits(major) && digits(minor))
}
