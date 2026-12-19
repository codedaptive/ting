use persistence_kit::{EstateConfiguration, SqliteShard, StorageResult};

pub(super) fn unsynced_shard(
    path: &str,
    configuration: &EstateConfiguration,
    ddl: &str,
) -> StorageResult<SqliteShard> {
    let shard = SqliteShard::create(path, configuration)?;
    shard.exec("PRAGMA journal_mode = OFF; PRAGMA synchronous = OFF;")?;
    shard.exec(ddl)?;
    Ok(shard)
}
