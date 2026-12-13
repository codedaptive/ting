#!/bin/sh
# Stand-in for the harness's Rust steps: the sandbox's fake ccjin runs it with harness_<step> for each
# `ccjin run --live tessera-parity-<step>`. harness_normalise copies the raw answers into PARITY_OUT.
# harness_lang judges PARITY_OUTCOMES the way judge_lang_run does for the states these cases produce: answered
# passes, no-location and no-sample are skipped, any other state (index-failed, a failed stop) fails. Its exit is
# non-zero when a language failed. harness_compare and harness_scenarios print an empty run's summary line.
# harness_score prints a three-line stand-in SCORECARD text naming PARITY_SCORE_RUN and PARITY_SCORE_COMMIT, and
# writes it to PARITY_SCORECARD when that is set. harness_done-6, -7, -9, -11, -13, -14 and -15 print an empty run's
# summary line in the Rust step's form, and harness_done-4 a summary of 4 runs with 1 PASS; with FAKE_JUDGED_FAIL set,
# a summary counting 1 failure and exit 1 (the step panics after a FAIL); with FAKE_NOT_RUN set, done-4, 7, 13, 14
# and 15 print a summary counting 0 FAIL and 1 NOT RUN.
# Each step prints its summary line (parity:, lang-samples:, scenarios:, scorecard:, done-<n>:) as the Rust
# step does; with FAKE_NO_SUMMARY set, none does and each exits 0, as a command check whose filter matched no test
# does (normalise still copies the answers, score still writes its text).
summary() {
  [ -n "${FAKE_NO_SUMMARY:-}" ] || echo "$1"
}
case "$1" in
  harness_normalise*)
    cp -R "$PARITY_RAW/." "$PARITY_OUT/" || exit 1
    summary "parity: normalised $(find "$PARITY_RAW" -name '*.txt' | wc -l | tr -d ' ') answers from $PARITY_RAW into $PARITY_OUT" ;;
  harness_lang*)
    [ -z "${FAKE_NO_SUMMARY:-}" ] || exit 0
    p=0; f=0; s=0
    tab=$(printf '\t')
    while IFS=$tab read -r lang state _indexed _raw _out _subst _left; do
      case "$state" in
        answered) p=$((p + 1)); echo "lang $lang: passed" ;;
        no-location|no-sample) s=$((s + 1)); echo "lang $lang: skipped ($state)" ;;
        *) f=$((f + 1)); echo "lang $lang: failed ($state)" ;;
      esac
    done <"$PARITY_OUTCOMES"
    echo "lang-samples: $p passed, $f failed, $s skipped ($((p + f + s)) languages)"
    [ "$f" -eq 0 ] ;;
  harness_compare*)
    summary "parity: 0 left, 0 right, 0 differences, 0 known, 0 skipped, 0 unresolved, 0 better, 0 reported" ;;
  harness_scenarios*)
    summary "scenarios: 0 equal, 0 different, 0 not run, 0 missing" ;;
  harness_score*)
    card=$(printf 'STAND-IN SCORECARD\nrun: %s\ncommit: %s' "$PARITY_SCORE_RUN" "$PARITY_SCORE_COMMIT")
    echo "$card"
    [ -z "${PARITY_SCORECARD:-}" ] || echo "$card" >"$PARITY_SCORECARD"
    summary "scorecard: scored $(ls crates/tessera-parity/tests/parity/scorecard/labels/*.tsv | wc -l | tr -d ' ') examples" ;;
  harness_done-4)
    if [ -n "${FAKE_JUDGED_FAIL:-}" ]; then summary "done-4: judged 4 runs, 0 PASS, 1 FAIL, 0 NOT RUN"; exit 1; fi
    if [ -n "${FAKE_NOT_RUN:-}" ]; then summary "done-4: judged 0 runs, 0 PASS, 0 FAIL, 1 NOT RUN"; exit 0; fi
    summary "done-4: judged 4 runs, 1 PASS, 0 FAIL, 0 NOT RUN" ;;
  harness_done-6 | harness_done-9)
    if [ -n "${FAKE_JUDGED_FAIL:-}" ]; then summary "${1#harness_}: judged 1 assertions, 1 failed"; exit 1; fi
    summary "${1#harness_}: judged 0 assertions, 0 failed" ;;
  harness_done-11)
    if [ -n "${FAKE_JUDGED_FAIL:-}" ]; then
      summary "done-11: judged 1 requirements plus 0 diagnostic: 0 PASS, 1 FAIL, 0 by review"; exit 1
    fi
    summary "done-11: judged 0 requirements plus 0 diagnostic: 0 PASS, 0 FAIL, 0 by review" ;;
  harness_done-7 | harness_done-13 | harness_done-14 | harness_done-15)
    if [ -n "${FAKE_JUDGED_FAIL:-}" ]; then summary "${1#harness_}: judged 1 answers, 0 PASS, 1 FAIL, 0 NOT RUN"; exit 1; fi
    if [ -n "${FAKE_NOT_RUN:-}" ]; then summary "${1#harness_}: judged 1 answers, 0 PASS, 0 FAIL, 1 NOT RUN"; exit 0; fi
    summary "${1#harness_}: judged 0 answers, 0 PASS, 0 FAIL, 0 NOT RUN" ;;
esac
