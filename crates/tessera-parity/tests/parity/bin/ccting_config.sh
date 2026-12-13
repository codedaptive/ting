# ccting_config <home>: writes <home>/.config/ccting/config.toml holding `savings_line = false`, Ting's off switch for
# its tokens-saved line (server spec rule 27); parity runs set it (rule 30), so no answer carries the line. It sits at
# ~/.config/ccting/config.toml of the run's HOME, and every launch of Ting in a run also sets
# XDG_CONFIG_HOME=<home>/.config beside HOME, the same folder. Sourced by bin/lib.sh and tool/tessera_gate.sh.
# For Ting's side only. Fails when the folder or the file cannot be made.
# shellcheck shell=sh
ccting_config() {
  mkdir -p "$1/.config/ccting" && printf 'savings_line = false\n' >"$1/.config/ccting/config.toml"
}
