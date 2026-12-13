//! Done 4, the cold index: judges the run records `bin/done-4.sh` writes for four cold indexes of the mootx01-ce
//! corpus, interleaved fork, tessera, tessera, fork, into one PASS, FAIL or NOT RUN.
mod cold_index_runs;
mod cpu_peak;
mod judge_cold_index;
mod read_run_records;
mod render_done_4;
pub(crate) mod run_done_4;
mod run_record;
mod seconds_text;
mod side;
mod side_name;

pub use cold_index_runs::ColdIndexRuns;
pub use cpu_peak::CpuPeak;
pub use judge_cold_index::judge_cold_index;
pub use read_run_records::read_run_records;
pub use render_done_4::render_done_4;
pub use run_record::RunRecord;
pub use seconds_text::seconds_text;
pub use side::Side;
pub use side_name::side_name;
