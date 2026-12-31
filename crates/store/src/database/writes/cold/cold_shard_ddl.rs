pub(super) const COLD_SHARD_DDL: &str = "PRAGMA journal_mode = OFF;
    PRAGMA synchronous = OFF;
    CREATE TABLE nodes (
        id TEXT NOT NULL PRIMARY KEY,
        kind TEXT NOT NULL,
        name TEXT NOT NULL,
        name_lower TEXT NOT NULL,
        qualified_name TEXT NOT NULL,
        file_path TEXT NOT NULL,
        language TEXT NOT NULL,
        start_line INTEGER NOT NULL,
        end_line INTEGER NOT NULL,
        start_column INTEGER NOT NULL,
        end_column INTEGER NOT NULL,
        docstring TEXT,
        signature TEXT,
        visibility TEXT,
        is_exported INTEGER NOT NULL DEFAULT 0,
        is_async INTEGER NOT NULL DEFAULT 0,
        is_static INTEGER NOT NULL DEFAULT 0,
        is_abstract INTEGER NOT NULL DEFAULT 0,
        decorators TEXT,
        type_parameters TEXT,
        return_type TEXT,
        updated_at INTEGER NOT NULL,
        row_id INTEGER NOT NULL
    );
    CREATE TABLE name_segment_vocab (
        segment TEXT NOT NULL,
        name TEXT NOT NULL,
        PRIMARY KEY (segment, name)
    );
    CREATE TABLE edges (
        source TEXT NOT NULL,
        target TEXT NOT NULL,
        kind TEXT NOT NULL,
        metadata TEXT,
        line INTEGER NOT NULL DEFAULT -1,
        col INTEGER NOT NULL DEFAULT -1,
        provenance TEXT,
        ref_name TEXT,
        ref_name_tail TEXT,
        ref_member_tail TEXT
    );
    CREATE TABLE unresolved_refs (
        from_node_id TEXT NOT NULL,
        reference_name TEXT NOT NULL,
        reference_kind TEXT NOT NULL,
        line INTEGER NOT NULL,
        col INTEGER NOT NULL,
        candidates TEXT,
        file_path TEXT NOT NULL DEFAULT '',
        language TEXT NOT NULL DEFAULT 'unknown',
        status TEXT NOT NULL DEFAULT 'pending',
        name_tail TEXT NOT NULL DEFAULT '',
        member_tail TEXT NOT NULL,
        module_parked INTEGER NOT NULL DEFAULT 0,
        copy_ordinal INTEGER
    );
    CREATE TABLE files (
        path TEXT NOT NULL PRIMARY KEY,
        content_hash TEXT NOT NULL,
        language TEXT NOT NULL,
        size INTEGER NOT NULL,
        modified_at INTEGER NOT NULL,
        indexed_at INTEGER NOT NULL,
        node_count INTEGER NOT NULL DEFAULT 0,
        errors TEXT,
        generated INTEGER NOT NULL DEFAULT 0,
        test_level TEXT
    );";
