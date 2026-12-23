use super::*;

fn parse(args: &[&str]) -> anyhow::Result<Request> {
    Request::parse(
        args.iter().map(OsString::from).collect(),
        std::env::temp_dir(),
    )
}

#[test]
fn external_launches_use_the_callers_directory() {
    assert_eq!(parse(&[]).unwrap().directory(), std::env::temp_dir());
    assert!(!parse(&[]).unwrap().new_window);
    assert!(parse(&["--new-window"]).unwrap().new_window);
}

#[test]
fn directory_aliases_and_relative_paths_agree() {
    let cwd = std::env::current_dir().unwrap();
    for flag in ["--working-directory", "--workdir", "--directory"] {
        let args = vec![OsString::from(flag), cwd.as_os_str().to_owned()];
        assert_eq!(
            Request::parse(args, std::env::temp_dir())
                .unwrap()
                .directory(),
            cwd
        );
        let arg = OsString::from(format!("{flag}={}", cwd.display()));
        assert_eq!(
            Request::parse(vec![arg], std::env::temp_dir())
                .unwrap()
                .directory(),
            cwd
        );
    }
    let request = Request::parse(vec!["--workdir".into(), ".".into()], cwd.clone()).unwrap();
    assert_eq!(request.directory(), cwd.join("."));
}

#[test]
fn paths_survive_the_wire_without_shell_quoting_or_utf8_conversion() {
    use std::os::unix::ffi::OsStringExt;
    let mut request = parse(&[]).unwrap();
    request.directory = b"/tmp/\xe4\xb8\xad\xe6\x96\x87 ' \" $() \xff".to_vec();
    let bytes = serde_json::to_vec(&request).unwrap();
    let decoded: Request = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        decoded.directory().into_os_string().into_vec(),
        request.directory
    );
}

#[test]
fn commands_keep_arguments_including_flags_literal() {
    let request = parse(&[
        "--new-window",
        "-e",
        "printf",
        "%s",
        "hello world",
        "--new-window",
    ])
    .unwrap();
    assert_eq!(
        request.command,
        ["printf", "%s", "hello world", "--new-window"]
    );
    assert!(request.new_window);
    assert_eq!(
        parse(&["--command", "printf hi | cat"]).unwrap().command,
        ["printf hi | cat"]
    );
}

#[test]
fn invalid_launches_are_rejected_before_reaching_the_window() {
    for args in [
        &["--workdir"][..],
        &["--workdir="],
        &["-e"],
        &["--unknown"],
        &["--workdir", "/definitely-not-an-ely-directory"],
    ] {
        assert!(parse(args).is_err(), "{args:?}");
    }
    let mut request = parse(&[]).unwrap();
    request.command = vec!["bad\0command".into()];
    assert!(request.validate().is_err());
}

#[test]
fn pane_program_preserves_custom_command_semantics() {
    let default = parse(&[]).unwrap().program("/bin/fish");
    assert_eq!(default.shell, "/bin/fish");
    assert!(default.args.is_empty());
    assert!(!default.written);
    let single = parse(&["-e", "printf hi | cat"])
        .unwrap()
        .program("/bin/fish");
    assert_eq!(single.shell, "/bin/sh");
    assert_eq!(single.args, ["-c", "printf hi | cat"]);
    assert!(single.written);
    let explicit = parse(&["-e", "printf", "%s", "hello world"])
        .unwrap()
        .program("/bin/fish");
    assert_eq!(explicit.shell, "printf");
    assert_eq!(explicit.args, ["%s", "hello world"]);
    assert!(explicit.written);
}

#[test]
fn titles_are_preserved_in_an_existing_instance_request() {
    let titled = parse(&["-T", " shell title ", "-e", "printf", "-T"]).unwrap();
    assert_eq!(titled.title.as_deref(), Some("shell title"));
    assert_eq!(titled.command, ["printf", "-T"]);
    let bytes = serde_json::to_vec(&titled).unwrap();
    let roundtrip: Request = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(roundtrip.title, titled.title);
    assert!(parse(&["-T"]).is_err());
    assert!(parse(&["-T", "  "]).is_err());
    assert!(parse(&["-T", "first", "-T", "again"]).is_err());
    let old = serde_json::to_vec(&parse(&[]).unwrap()).unwrap();
    assert!(!String::from_utf8_lossy(&old).contains("title"));
    let old: Request = serde_json::from_slice(&old).unwrap();
    assert!(old.title.is_none());
}

#[test]
fn noclose_only_holds_an_explicit_command() {
    assert!(!parse(&["--noclose"]).unwrap().program("/bin/sh").hold);
    let ordinary = parse(&["-e", "printf", "--noclose"]).unwrap();
    assert!(!ordinary.program("/bin/sh").hold);
    assert_eq!(ordinary.program("/bin/sh").args, ["--noclose"]);
    let held = parse(&["--noclose", "-e", "printf", "hello"]).unwrap();
    assert!(held.program("/bin/sh").hold);
    assert!(
        serde_json::to_value(ordinary)
            .unwrap()
            .get("hold")
            .is_none()
    );
}
