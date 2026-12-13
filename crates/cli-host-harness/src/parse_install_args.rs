//! `parse_install_args`: `install`'s command line.

use super::harness::Harness;
use super::install_location::InstallLocation;
use super::install_mode::InstallMode;
use super::install_options::InstallOptions;

/// Reads `--target <list>`, `--mode <m>`, `--location <l>` (each also as `--opt=value`), `-y`/`--yes`, `--no-place`
/// and `-h`/`--help`. The error is the message after `error: `.
pub fn parse_install_args(args: &[String]) -> Result<InstallOptions, String> {
    let mut opts = InstallOptions {
        targets: None,
        mode: None,
        location: InstallLocation::Global,
        yes: false,
        no_place: false,
        help: false,
    };
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let (name, inline) = match arg.split_once('=') {
            Some((name, value)) if name.starts_with("--") => (name, Some(value.to_owned())),
            _ => (arg.as_str(), None),
        };
        match name {
            "-y" | "--yes" => opts.yes = true,
            "--no-place" => opts.no_place = true,
            "-h" | "--help" => opts.help = true,
            "--target" | "--mode" | "--location" => {
                let value = inline.or_else(|| rest.next().cloned()).ok_or_else(|| format!("{name} needs a value"))?;
                set_value(&mut opts, name, &value)?;
            }
            _ => return Err(format!("unknown option '{arg}'")),
        }
    }
    Ok(opts)
}

fn set_value(opts: &mut InstallOptions, name: &str, value: &str) -> Result<(), String> {
    match name {
        "--target" => opts.targets = Some(value.split(',').map(|id| id.trim()).map(parse_harness).collect::<Result<_, _>>()?),
        "--mode" => {
            opts.mode = Some(match value {
                "skill" => InstallMode::Skill,
                "mcp" => InstallMode::Mcp,
                "both" => InstallMode::Both,
                _ => return Err("--mode must be skill, mcp or both".to_owned()),
            })
        }
        _ => {
            opts.location = match value {
                "global" => InstallLocation::Global,
                "local" => InstallLocation::Local,
                _ => return Err("--location must be global or local".to_owned()),
            }
        }
    }
    Ok(())
}

fn parse_harness(id: &str) -> Result<Harness, String> {
    Harness::from_id(id).ok_or_else(|| {
        let known = Harness::ALL.map(Harness::id).join(", ");
        format!("unknown harness '{id}' (known: {known})")
    })
}
