#[test]
fn crate_version_matches_occt() {
    let cmake = include_str!("../OCCT/adm/cmake/version.cmake");
    for (key, expected) in [
        ("OCC_VERSION_MAJOR", env!("CARGO_PKG_VERSION_MAJOR")),
        ("OCC_VERSION_MINOR", env!("CARGO_PKG_VERSION_MINOR")),
        ("OCC_VERSION_MAINTENANCE", env!("CARGO_PKG_VERSION_PATCH")),
    ] {
        let actual = cmake.lines().find_map(|line| {
            let mut fields = line.split([' ', '\t', '(', ')']).filter(|s| !s.is_empty());
            if fields.next() == Some("set") && fields.next() == Some(key) {
                fields.next()
            } else {
                None
            }
        });
        assert_eq!(
            actual,
            Some(expected),
            "{key} in OCCT/adm/cmake/version.cmake"
        );
    }
}
