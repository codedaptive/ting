use super::LOGIN_SERVICE_ENV;

#[test]
fn zut_names_the_login_service_variable() {
    assert_eq!(LOGIN_SERVICE_ENV, "CCTING_LOGIN_SERVICE");
}
