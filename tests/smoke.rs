#[test]
fn package_has_expected_name() {
    assert_eq!(env!("CARGO_PKG_NAME"), "unixfetch");
}
