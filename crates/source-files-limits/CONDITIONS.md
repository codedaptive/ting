# Source limits

- read_bounded_source preserves empty and regular files through the limit → tests/reads.rs::returns_the_bytes_up_to_the_limit_and_none_past_it
- read_bounded_source returns metadata alone above the limit → tests/reads.rs::returns_the_bytes_up_to_the_limit_and_none_past_it
- read_bounded_source distinguishes non-files from absent paths → tests/reads.rs::a_nonregular_path_and_an_absent_path_have_distinct_io_errors
- read_bounded_source rejects a FIFO without a writer → tests/fifo.rs::fifo_refuses_a_writerless_fifo_at_the_path
- open_source uses nonblocking opens on Unix → tests/fifo.rs::a_fifo_swapped_in_after_the_pre_stat_is_refused_by_the_non_blocking_open
- read_bounded_with rejects a FIFO substituted after the path check → tests/fifo.rs::a_fifo_swapped_in_after_the_pre_stat_is_refused_by_the_non_blocking_open
- stat reports file size and time → tests/reads.rs::regular_file_metadata
- stat rejects directories and distinguishes missing paths → tests/reads.rs::regular_file_metadata
- stat_of uses the supplied size and preserves the timestamp → tests/reads.rs::regular_file_metadata
