//! `synthesis_inputs_migration`: the step from version 1 to 2, which adds `synthesis_inputs`.

use persistence_kit::Migration;
use persistence_kit::SchemaOperation;

/// The fork's DDL for `synthesis_inputs` exactly (fork 4fdda779, `src/db/schema.sql` and migration 10 in
/// `src/db/migrations.ts`), then migration 10's `synthesis_pending` flag, set here only where `files` has rows.
const SQL: &str = "CREATE TABLE IF NOT EXISTS synthesis_inputs (file_path TEXT PRIMARY KEY REFERENCES files(path) ON DELETE CASCADE);
INSERT OR REPLACE INTO project_metadata (key, value, updated_at) SELECT 'synthesis_pending', '1', 0 WHERE EXISTS (SELECT 1 FROM files);";

/// Version 1 to 2: create `synthesis_inputs` (the files the last synthesis read) and, on an index that already
/// holds files, flag that synthesis has not run on it yet. The table is SQL rather than a `TableDeclaration`: the
/// Kit cannot declare a foreign key, and it creates declared tables before it runs migrations, so the fork's
/// `REFERENCES files(path)` is only reachable here. The Kit replays this step on a fresh file (recorded version 0)
/// once the declared tables exist, and on a version 1 file. The fork's migration sets the flag on every file it
/// migrates, but a fresh fork file is made from `schema.sql`, runs no migrations and gets no flag; a fresh file here
/// does run this step, so the flag is limited to files that hold an index.
pub(super) fn synthesis_inputs_migration() -> Migration {
    Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::Custom { sqlite: Some(SQL.to_string()), postgresql: None }],
    }
}
