//! Sync rebind: an incremental sync must reach the edges a cold build of the same tree reaches, though resolution
//! binds a name project-wide and the sync re-reads only the files that changed. The cases are the fork's convergence
//! suite (fork 4fdda779, `__tests__/sync-rebuild-convergence.test.ts`). Each caller file is left unchanged by the
//! sync, so only a rebind can move its edge.

use crate::sync_rebind_support::indexed;

const CALLER: (&str, &str) = ("src/caller.ts", "export function run(): number {\n  return pct(1);\n}\n");

fn pct(times: u32) -> String {
    format!("export function pct(n: number): number {{\n  return n * {times};\n}}\n")
}

type Files<'a> = &'a [(&'a str, &'a str)];

/// Each edit leaves the caller alone. A missing body deletes the file.
struct Edit<'a> {
    name: &'a str,
    initial: Files<'a>,
    edits: &'a [(&'a str, Option<&'a str>)],
    targets: &'a [(&'a str, &'a [&'a str])],
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    let (alpha, zeta, omega) = ("src/alpha.ts", "src/zeta.ts", "src/util/omega.ts");
    let call_fmt = ("src/caller.ts", "export function run(): number {\n  return fmt(2);\n}\n");
    let fmt = "export function fmt(n: number): number {\n  return n;\n}\n";
    let keep = "export function keep(): number {\n  return 0;\n}\n";
    let rows = [
        // Convergence:297 step 2. The callee's node id moves with its line.
        Edit {
            name: "rebind-shift", initial: &[CALLER, (zeta, &pct(1))],
            edits: &[(zeta, Some(&format!("// moved down\n\n{}", pct(3))))],
            targets: &[("pct", &[zeta])],
        },
        // Convergence:297 step 3. The definition moves to another file.
        Edit {
            name: "rebind-move", initial: &[call_fmt, (omega, fmt)],
            edits: &[(omega, Some("export function other(n: number): number {\n  return n;\n}\n")),
                     ("src/util/beta.ts", Some(fmt))],
            targets: &[("fmt", &["src/util/beta.ts"])],
        },
        // The old caller loses its edge and a previously unresolved caller gains one.
        Edit {
            name: "rebind-rename",
            initial: &[call_fmt, ("src/later.ts", "export function later(): number {\n  return format(3);\n}\n"), (omega, fmt)],
            edits: &[(omega, Some("export function format(n: number): number {\n  return n + 0;\n}\n"))],
            targets: &[("fmt", &[]), ("format", &[omega])],
        },
        // Convergence:251, 144 and 160. The first remaining definition wins.
        Edit {
            name: "rebind-delete", initial: &[CALLER, (alpha, &pct(1)), (zeta, &pct(2))],
            edits: &[(alpha, None)], targets: &[("pct", &[zeta])],
        },
        Edit {
            name: "rebind-add-first", initial: &[CALLER, (zeta, &pct(1))],
            edits: &[(alpha, Some(&pct(2)))], targets: &[("pct", &[alpha])],
        },
        Edit {
            name: "rebind-add-last", initial: &[CALLER, (alpha, &pct(1))],
            edits: &[(zeta, Some(&pct(2)))], targets: &[("pct", &[alpha])],
        },
        // Convergence:274. A batch-wide name set would cancel the addition in alpha.ts.
        Edit {
            name: "rebind-per-file", initial: &[CALLER, (zeta, &format!("{}{keep}", pct(1)))],
            edits: &[(alpha, Some(&pct(2))), (zeta, Some(&format!("{}{keep}", pct(3))))],
            targets: &[("pct", &[alpha])],
        },
    ];
    for row in rows {
        cases.check_now(row.name, || {
            let fixture = indexed(row.name, row.initial);
            for &(path, body) in row.edits {
                match body {
                    Some(source) => fixture.write(path, source),
                    None => fixture.remove(path),
                }
            }
            fixture.sync();
            for &(name, targets) in row.targets {
                assert_eq!(fixture.call_targets(name), targets, "{name}");
            }
            fixture.assert_converged();
        });
    }
}
