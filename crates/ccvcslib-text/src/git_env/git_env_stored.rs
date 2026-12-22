pub const GIT_ENV_STORED: [(&str, Option<&str>); 3] =
    [("GIT_NO_REPLACE_OBJECTS", Some("1")), ("GIT_GRAFT_FILE", Some("/dev/null")), ("GIT_ADVICE", Some("0"))];
