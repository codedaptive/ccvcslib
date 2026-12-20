// codechi:test zut
use super::read_system_version::read_system_version;
use ccvcslib_data::SystemVersion;

#[test]
fn read_system_version_reads_found_and_the_write_floor() {
    let read = |found: &str, meets_write_floor: bool| Some(SystemVersion { found: found.into(), meets_write_floor });
    for (line, answer) in [
        ("git version 2.46.0", read("2.46.0", true)),
        ("git version 2.39.5 (Apple Git-154)", read("2.39.5 (Apple Git-154)", false)),
        ("git version 2.46.0.windows.1", read("2.46.0.windows.1", true)),
        ("git version 2.46", read("2.46", true)),
        ("git version 2.45.9", read("2.45.9", false)),
        ("git version 2.47.0-rc1", read("2.47.0-rc1", true)),
        ("git version 3.0", read("3.0", true)),
        ("git version 2.100.1", read("2.100.1", true)),
        ("git version 10.0.0", read("10.0.0", true)),
        ("git version 2.46.rc0", read("2.46.rc0", true)),
        ("git version 2.45.99999999999", None),
        ("git version 2.99999999999.0", None),
        ("", None),
        ("git version ", None),
        ("version 2.46.0", None),
        ("git version abc", None),
        ("git version 2", None),
        ("git version 2.x", None),
    ] {
        assert_eq!(read_system_version(line), answer, "{line:?}");
    }
}
