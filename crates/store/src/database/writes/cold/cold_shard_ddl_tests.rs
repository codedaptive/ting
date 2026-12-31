// codechi:test zit
use super::cold_shard_ddl::COLD_SHARD_DDL;
use crate::database::test_store::writer;
use persistence_kit::{SqliteShard, Storage};

#[test]
fn shard_accepts_all_five_column_lists_and_defaults_to_pending() {
    let (_dir, store) = writer("cold-ddl");
    let path = format!("{}.ddl", store.path().display());
    let shard = SqliteShard::create(&path, store.storage().configuration()).unwrap();
    shard.exec(COLD_SHARD_DDL).unwrap();
    shard.exec("INSERT INTO nodes (id, kind, name, qualified_name, file_path, language,
        start_line, end_line, start_column, end_column, docstring, signature, visibility,
        is_exported, is_async, is_static, is_abstract, decorators, type_parameters, return_type,
        updated_at, name_lower, row_id) VALUES ('n','function','Foo','Foo','a.ts','typescript',
        1,3,0,1,NULL,NULL,NULL,0,0,0,0,NULL,NULL,NULL,1,'foo',1);
        INSERT INTO name_segment_vocab (segment,name) VALUES ('foo','Foo');
        INSERT INTO edges (source,target,kind,metadata,line,col,provenance,ref_name,ref_name_tail,ref_member_tail)
        VALUES ('n','n','calls',NULL,-1,-1,NULL,NULL,NULL,NULL);
        INSERT INTO unresolved_refs (from_node_id,reference_name,reference_kind,line,col,
        candidates,file_path,language,name_tail,member_tail,module_parked,copy_ordinal)
        VALUES ('n','bar','calls',1,2,NULL,'a.ts','typescript','','bar',0,NULL);
        INSERT INTO files (path,content_hash,language,size,modified_at,indexed_at,node_count,
        errors,generated,test_level) VALUES ('a.ts','ha','typescript',10,1,2,1,NULL,0,NULL);").unwrap();
    shard.close().unwrap();
    let db = rusqlite::Connection::open(&path).unwrap();
    let status: String = db.query_row("SELECT status FROM unresolved_refs", [], |row| row.get(0)).unwrap();
    assert_eq!(status, "pending");
    drop(db);
    SqliteShard::remove_file(&path);
}
