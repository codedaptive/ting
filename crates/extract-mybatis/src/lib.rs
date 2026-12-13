//! The XML extractor: the fork's `MyBatisExtractor` (`src/extraction/mybatis-extractor.ts`), regex and string
//! scans over the source's UTF-16 units, as the fork's are. MyBatis 3 and iBatis 2 mapper files give a method node
//! per SQL statement; every other XML file gives its file node alone.

mod build_signature;
mod extract_mybatis;
mod find_mapper_root;
mod include_refids;
mod include_target;
mod mapper_root;
mod preview_sql;
mod qualify_statement;
mod quoted_attr;
mod scan_statements;
mod statement;
mod statement_node;
mod strip_xml_comments;
pub(crate) use build_signature::build_signature;
pub use extract_mybatis::extract_mybatis;
pub(crate) use find_mapper_root::find_mapper_root;
pub(crate) use include_refids::include_refids;
pub(crate) use include_target::include_target;
pub(crate) use mapper_root::MapperRoot;
pub(crate) use preview_sql::preview_sql;
pub(crate) use qualify_statement::qualify_statement;
pub(crate) use quoted_attr::quoted_attr;
pub(crate) use scan_statements::scan_statements;
pub(crate) use statement::Statement;
pub(crate) use statement_node::statement_node;
pub(crate) use strip_xml_comments::strip_xml_comments;
