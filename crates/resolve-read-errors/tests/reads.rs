use graph_data::GraphError;
use resolve_read_errors::ReadErrors;

#[test]
fn reads_keep_the_first_failure_until_taken() {
    let errors = ReadErrors::default();
    assert_eq!(errors.keep(Ok(7)), 7);
    assert_eq!(errors.take(), None);
    assert_eq!(errors.keep::<Option<String>>(Err(GraphError::ReadOnly)), None);
    assert!(errors.keep::<Vec<u8>>(Err(GraphError::ReservedPin)).is_empty());
    assert_eq!(errors.keep(Ok(8)), 8);
    assert_eq!(errors.take(), Some(GraphError::ReadOnly));
    assert_eq!(errors.take(), None);
    errors.keep::<()>(Err(GraphError::ReservedPin));
    assert_eq!(errors.take(), Some(GraphError::ReservedPin));
}
