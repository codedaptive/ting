# cli-support-terminal

- Only exact flags override the environment and no color wins: tests/cases/ansi_colors_enabled_tests.rs::only_exact_flags_override_the_environment_and_no_color_wins
- No color then force color take precedence over the terminal: tests/cases/ansi_colors_enabled_tests.rs::no_color_then_force_color_take_precedence_over_the_terminal
- Terminal and ci determine color without overrides: tests/cases/ansi_colors_enabled_tests.rs::terminal_and_ci_determine_color_without_overrides
- Clack note uses character width when title is widest: tests/cases/clack_note_tests.rs::clack_note_uses_character_width_when_title_is_widest
- Clack uses terminal support even when ting has an override: tests/cases/clack_symbols_for_tests.rs::clack_uses_terminal_support_even_when_ting_has_an_override
- Plain paint preserves text: tests/cases/colors_paint_tests.rs::plain_paint_preserves_text
- Paint uses the supplied code and receivers reset: tests/cases/colors_paint_tests.rs::paint_uses_the_supplied_code_and_receivers_reset
- Glyphs round trips every choice through its wire form: tests/cases/glyph_choice_glyphs_tests.rs::zut_glyphs_round_trips_every_choice_through_its_wire_form
- Unicode off windows except on the linux console: tests/cases/supports_unicode_tests.rs::unicode_off_windows_except_on_the_linux_console
- The escape hatches win and ascii beats unicode: tests/cases/supports_unicode_tests.rs::the_escape_hatches_win_and_ascii_beats_unicode
- Windows is ascii unless a known terminal says otherwise: tests/cases/supports_unicode_tests.rs::windows_is_ascii_unless_a_known_terminal_says_otherwise
- clack_intro prints the ASCII start marker and title: tests/frame.rs::terminal_frames_preserve_blank_lines_and_level_markers
- clack_log uses the rail on continuation lines: tests/frame.rs::terminal_frames_preserve_blank_lines_and_level_markers
- clack_log renders the Unicode level marker for an empty message at each level: tests/frame.rs::terminal_frames_preserve_blank_lines_and_level_markers
- clack_outro writes a rail, the final message and a blank line: tests/frame.rs::terminal_frames_preserve_blank_lines_and_level_markers
- clack_intro returns a failed write: tests/frame.rs::frame_writers_propagate_failed_writes
- clack_log returns a failed write: tests/frame.rs::frame_writers_propagate_failed_writes
- clack_outro returns a failed write: tests/frame.rs::frame_writers_propagate_failed_writes
