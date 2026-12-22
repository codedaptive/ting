#!/bin/sh
# test_one.sh DIR GROUP: the tests of one crate, source module or test target in one group (three kinds of
# test). Groups differ only in which test targets run and which name filter libtest gets, so switching groups
# never rebuilds anything.
#   unit         the library's tests (--lib), minus any `integration` module inside them, plus the `unit::` module of
#                each test target in tests/ that has one. The default; the only group leads and the landing check run.
#   integration  the library's `integration::` modules, then every test target in tests/ except `validation`, minus
#                its `unit::` module.
#   validation   the crate's `validation` test target (tests/validation/main.rs), in release.
# A test target in tests/ is the integration group: only a module named `unit` inside it is unit, and its
# deterministic tests go there.
# DIR=crates/<crate>/src/<a>/<b> filters library tests to a::b:: (unit only: libtest ORs its name filters, so one
# call cannot select a module's `integration::` tests; run those with DIR=crates/<crate> GROUP=integration).
# DIR=crates/<crate>/tests runs the test targets in the group asked for (GROUP=validation: the validation target);
# DIR=crates/<crate>/tests/<target> runs that target in the group asked for (unit: its `unit::` module, if any;
# integration: the rest), and tests/validation runs in release like GROUP=validation. Any other <target> with neither
# tests/<target>.rs nor tests/<target>/main.rs prints "test-one: no test target <target> in crates/<crate>/tests"
# and exits 2, in every group.
# Test targets the crate's Cargo.toml declares with [[test]] (name and path) under tests/, except tests/validation,
# join the targets above in every group. DIR=crates/<crate>/tests/<target> also runs each declared target whose
# path is under tests/<target>/; a DIR naming a declared target's file runs that target, with no module filter.
# CARGO (default cargo) and CARGO_TEST_ARGS come from the environment. A bare CARGO_TEST_ARGS name replaces a module's
# filter; dash arguments are appended. Arguments after a `--` in CARGO_TEST_ARGS reach libtest beside the group filter.
set -u
dir=${1:-}
group=${2:-unit}
cargo=${CARGO:-cargo}
args=${CARGO_TEST_ARGS:-}

case "$group" in unit|integration|validation) ;; *) echo "test-one: GROUP must be unit, integration or validation"; exit 2 ;; esac
case "$dir" in crates/?*) ;; "") echo "test-one: set DIR"; exit 2 ;; *) echo "test-one: DIR must start with crates/"; exit 2 ;; esac

d=${dir%/}; p=${d#crates/}; p=${p%%/*}; rest=${d#crates/$p}; root=crates/$p
# The Cargo package can differ from its folder (crates/tessera holds package ccting): read [package] name.
pkgname=$(sed -n '/^\[package\]/,/^\[/{s/^name *= *"\(.*\)"/\1/p;}' "$root/Cargo.toml" 2>/dev/null | head -1); [ -n "$pkgname" ] && p=$pkgname

# libtest arguments go after one `--`: reuse the caller's when CARGO_TEST_ARGS has one.
case " $args " in *" -- "*) sep="" ;; *) sep="--" ;; esac

declared_targets() {
    [ -f "$root/Cargo.toml" ] || return 0
    awk '
        function val(s) { sub(/^[^=]*=[[:space:]]*"/, "", s); sub(/".*$/, "", s); return s }
        function emit() { if (intest && n != "" && f != "") print n, f }
        /^[[:space:]]*\[/ { emit(); intest = ($0 ~ /^[[:space:]]*\[\[test\]\][[:space:]]*(#.*)?$/); n = ""; f = ""; next }
        intest && /^[[:space:]]*name[[:space:]]*=/ { n = val($0) }
        intest && /^[[:space:]]*path[[:space:]]*=/ { f = val($0) }
        END { emit() }
    ' "$root/Cargo.toml" | while read -r _n _f; do
        _f=${_f#./}
        case "$_f" in tests/validation.rs|tests/validation/*) ;; tests/*) printf '%s %s\n' "$_n" "$_f" ;; esac
    done
}

declared_name() { declared_targets | awk -v f="$1" '$2 == f { print $1; exit }'; }
declared_path() { declared_targets | awk -v n="$1" '$1 == n { print $2; exit }'; }
declared_under() { declared_targets | awk -v d="tests/$1/" -v o="$2" 'index($2, d) == 1 && $1 != o { printf " %s", $1 }'; }

target_name() {
    for _f in "tests/$1.rs" "tests/$1/main.rs"; do
        [ -f "$root/$_f" ] || continue
        _n=$(declared_name "$_f"); printf '%s' "${_n:-$1}"; return 0
    done
    return 1
}

integration_targets() {
    _out=""
    for _f in "$root"/tests/*.rs "$root"/tests/*/main.rs; do
        [ -f "$_f" ] || continue
        [ -z "$(declared_name "${_f#$root/}")" ] || continue
        case "$_f" in */main.rs) _t=${_f%/main.rs}; _t=${_t##*/} ;; *) _t=${_f##*/}; _t=${_t%.rs} ;; esac
        [ "$_t" = validation ] || _out="$_out --test $_t"
    done
    for _t in $(declared_targets | awk '{ print $1 }'); do
        case "$_out " in *" --test $_t "*) ;; *) _out="$_out --test $_t" ;; esac
    done
    printf '%s' "$_out"
}

has_lib() { [ -f "$root/src/lib.rs" ]; }

has_unit_module() {
    _f=$(declared_path "$1")
    case "$_f" in
        "") if [ -d "$root/tests/$1" ]; then _f=tests/$1; else _f=tests/$1.rs; fi ;;
        */main.rs) _f=${_f%/main.rs} ;;
    esac
    grep -rqsE '^[[:space:]]*(pub[^ ]* )?mod unit([^[:alnum:]_]|$)' "$root/$_f"
}

unit_targets() {
    for pair in $(integration_targets | sed 's/ --test / /g'); do
        has_unit_module "$pair" && printf ' --test %s' "$pair"
    done
}

run_target_unit() {
    _ts=""
    for _t in $1; do has_unit_module "$_t" && _ts="$_ts --test $_t"; done
    [ -n "$_ts" ] || { echo "test-one: $3 holds integration tests; use GROUP=integration"; echo "test-one: $3: no tests"; return 0; }
    $cargo test -p "$p" $_ts $args $sep ${2:-unit::}
}

run_unit() {
    rc=0
    if has_lib; then $cargo test -p "$p" --lib $args $sep --skip integration:: || rc=1
    else echo "test-one: $p has no library, so no library unit tests"; fi
    targets=$(unit_targets)
    if [ -n "$targets" ]; then $cargo test -p "$p" $targets $args $sep unit:: || rc=1; fi
    return $rc
}

run_integration() {
    rc=0
    if has_lib; then $cargo test -p "$p" --lib $args $sep integration:: || rc=1; fi
    targets=$(integration_targets)
    if [ -n "$targets" ]; then $cargo test -p "$p" $targets $args $sep --skip unit:: || rc=1; fi
    return $rc
}

run_validation() {
    [ -f "$root/tests/validation/main.rs" ] || { echo "test-one: $p has no validation target"; return 0; }
    $cargo test -p "$p" --release --test validation $args
}

case "$rest" in
    "") "run_$group" ;;
    /src/*)
        m=${rest#/src/}; m=${m%.rs}; m=${m%/mod}
        case "$m" in lib|main) m="" ;; esac
        m=$(echo "$m" | sed 's|/|::|g')
        case "$group" in
            unit)
                case "$args" in
                    ""|-*) $cargo test -p "$p" --lib ${m:+$m::} $args $sep --skip integration:: ;;
                    *) $cargo test -p "$p" --lib $args $sep --skip integration:: ;;
                esac ;;
            integration)
                case "$args" in
                    ""|-*) $cargo test -p "$p" --lib ${m:+$m::}integration:: $args ;;
                    *) $cargo test -p "$p" --lib $args ;;
                esac ;;
            *) echo "test-one: a source module runs its unit or integration tests; use DIR=$root GROUP=$group"; exit 2 ;;
        esac ;;
    /tests)
        case "$group" in
            validation) run_validation ;;
            unit)
                targets=$(unit_targets)
                [ -n "$targets" ] || { echo "test-one: $root/tests holds integration tests; use GROUP=integration"; echo "test-one: $root/tests: no tests"; exit 0; }
                $cargo test -p "$p" $targets $args $sep unit:: ;;
            *)
                targets=$(integration_targets)
                [ -n "$targets" ] || { echo "test-one: $p has no integration targets"; exit 0; }
                $cargo test -p "$p" $targets $args $sep --skip unit:: ;;
        esac ;;
    /tests/validation) run_validation ;;
    /tests/*)
        rel=${rest#/}
        dn=$(declared_name "$rel"); [ -n "$dn" ] || dn=$(declared_name "$rel.rs")
        if [ -n "$dn" ]; then
            case "$group" in
                unit) run_target_unit "$dn" "" "$root/$rel" ;;
                *) $cargo test -p "$p" --test "$dn" $args $sep --skip unit:: ;;
            esac
            exit $?
        fi
        t=${rest#/tests/}; t=${t%%/*}
        sub=${rest#/tests/$t}; sub=${sub#/}; sub=${sub%.rs}; sub=${sub%/mod}
        own=$(target_name "$t")
        under=""
        [ -n "$sub" ] || under=$(declared_under "$t" "$own")
        [ -n "$own" ] || [ -n "$under" ] || { echo "test-one: no test target $t in $root/tests"; exit 2; }
        filter=""
        case "$sub" in ""|main) ;; *) filter="$(printf '%s' "$sub" | sed 's#/#::#g')::" ;; esac
        case "$group" in
            unit) run_target_unit "$own$under" "$filter" "$root/tests/$t" ;;
            *)
                targets=""
                for n in $own$under; do targets="$targets --test $n"; done
                $cargo test -p "$p" $targets $args $sep $filter --skip unit:: ;;
        esac ;;
    *) echo "test-one: DIR must name a crate, source module, or test target"; exit 2 ;;
esac
