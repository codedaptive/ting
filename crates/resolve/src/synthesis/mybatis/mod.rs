//! MyBatis mapper synthesis (4fdda779, callback-synthesizer.ts:3458-3535).

mod mybatis_java_xml_edges;
#[cfg(test)]
mod mybatis_java_xml_edges_tests;

pub use mybatis_java_xml_edges::mybatis_java_xml_edges;

mod mybatis_reach;
pub(crate) use mybatis_reach::mybatis_reach;

#[cfg(test)]
mod mybatis_reach_tests;

mod jvm_key;
mod statement_key;
