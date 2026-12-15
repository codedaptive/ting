//! Read only the comment header of the text already handed to extraction.

use ::shared::Language;

pub(super) fn test_level(content: &str, language: Language) -> Option<String> {
    use Language::*;
    let (markers, blocks): (&[&str], &[(&str, &str)]) = match language {
        Python | Ruby | R | Yaml => (&["#"], &[]),
        Properties => (&["#", "!"], &[]),
        Nix => (&["#"], &[("/*", "*/")]),
        Terraform | Php => (&["#", "//"], &[("/*", "*/")]),
        Lua | Luau => (&["--"], &[("--[[", "]]")]),
        Erlang => (&["%"], &[]),
        Vbnet => (&["'"], &[]),
        Cobol => (&["*>"], &[]),
        Pascal => (&["//"], &[("(*", "*)"), ("{", "}")]),
        Xml | Vue | Svelte | Astro => (&[], &[("<!--", "-->")]),
        Cfml => (&[], &[("<!---", "--->")]),
        Cfquery => (&["--"], &[("/*", "*/")]),
        Twig => (&[], &[("{#", "#}")]),
        Liquid => (&[], &[("{% comment %}", "{% endcomment %}")]),
        Razor => (&[], &[("@*", "*@")]),
        Unknown => return None,
        _ => (&["//"], &[("/*", "*/")]),
    };
    let mut rest = content.trim_start_matches('\u{feff}');
    if rest.starts_with("#!") && !rest.starts_with("#![") {
        rest = rest.split_once('\n')?.1;
    }
    loop {
        rest = rest.trim_start();
        if let Some((open, close)) = blocks.iter().find(|(open, _)| rest.starts_with(open)) {
            let (body, tail) = rest[open.len()..].split_once(close)?;
            if !body.contains('\n') && tail.lines().next().unwrap_or("").trim().is_empty() {
                if let Some(level) = declaration(body) {
                    return Some(level);
                }
            }
            rest = tail;
            continue;
        }
        let comment = markers.iter().find_map(|marker| rest.strip_prefix(marker))?;
        let (line, tail) = comment.split_once('\n').unwrap_or((comment, ""));
        if let Some(level) = declaration(line) {
            return Some(level);
        }
        rest = tail;
    }
}

fn declaration(body: &str) -> Option<String> {
    let mut words = body.split_whitespace();
    if words.next()? != "codechi:test" {
        return None;
    }
    let level = words.next()?;
    (words.next().is_none()
        && level.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
        .then(|| level.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_valid_declaration_in_the_header_wins() {
        let rust = "/* licence\n */\n// codechi:test Bad\n// codechi:test a-2\n// codechi:test zit\nfn f() {}";
        assert_eq!(test_level(rust, Language::Rust).as_deref(), Some("a-2"));
        let python = "#!/usr/bin/python\r\n\r\n # codechi:test zit\r\npass";
        assert_eq!(test_level(python, Language::Python).as_deref(), Some("zit"));
        assert_eq!(test_level("/* codechi:test zut */", Language::C).as_deref(), Some("zut"));
    }

    #[test]
    fn ignores_late_malformed_and_foreign_comments() {
        for text in [
            "fn f() {}\n// codechi:test zut",
            "// codechi:test bad_level",
            "// codechi:test zut extra",
            "// codechi:test",
            "# codechi:test zit",
            "/* start\n// codechi:test zut\n*/",
            "#[cfg(test)]\n// codechi:test zut",
        ] {
            assert_eq!(test_level(text, Language::Rust), None, "{text}");
        }
    }
}
