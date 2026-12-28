// SPDX-License-Identifier: GPL-3.0-or-later
use std::process::Command;

fn run(args: &[&str]) -> (String, String, i32) {
    let o = Command::new(env!("CARGO_BIN_EXE_sigmaos-setarch"))
        .args(args)
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
        o.status.code().unwrap_or(-1),
    )
}

#[test]
fn show_default() {
    let (o, e, rc) = run(&["--show"]);
    assert_eq!(rc, 0);
    assert!(o.starts_with("PER_LINUX"));
    assert!(e.is_empty());
}

#[test]
fn show_hex_option() {
    let (o, _, rc) = run(&["--show=0x40000"]);
    assert_eq!(rc, 0);
    assert_eq!(o, "PER_LINUX (ADDR_NO_RANDOMIZE)\n");
}

#[test]
fn show_bad_personality() {
    let (_, e, rc) = run(&["--show=xyz"]);
    assert_eq!(rc, 1);
    assert_eq!(e, "setarch: could not parse personality: 'xyz'\n");
}

#[test]
fn show_range_error() {
    let (_, e, rc) = run(&["--show=ffffffff"]);
    assert_eq!(rc, 1);
    assert!(e.contains("could not parse personality: 'ffffffff'"));
    assert!(e.contains("out of range"));
}

#[test]
fn list_archs() {
    let (o, _, rc) = run(&["--list"]);
    assert_eq!(rc, 0);
    for a in ["uname26", "linux32", "linux64", "i386", "x86_64"] {
        assert!(o.lines().any(|l| l == a), "missing {a}");
    }
}

#[test]
fn no_args_no_options() {
    let (_, e, rc) = run(&[]);
    assert_eq!(rc, 1);
    assert_eq!(
        e,
        "setarch: no architecture argument or personality flags specified\n"
    );
}

#[test]
fn verbose_only_still_errors() {
    let (o, e, rc) = run(&["-v"]);
    assert_eq!(rc, 1);
    assert!(o.is_empty());
    assert_eq!(
        e,
        "setarch: no architecture argument or personality flags specified\n"
    );
}

#[test]
fn unrecognized_arch() {
    let (_, e, rc) = run(&["bogus", "/bin/true"]);
    assert_eq!(rc, 1);
    assert_eq!(e, "setarch: bogus: Unrecognized architecture\n");
}

#[test]
fn exec_missing_command() {
    let (_, e, rc) = run(&["-R", "nonexistent-cmd-xyz"]);
    assert_eq!(rc, 127);
    assert_eq!(
        e,
        "setarch: failed to execute nonexistent-cmd-xyz: No such file or directory\n"
    );
}

#[test]
fn exec_non_exec_file() {
    let (_, e, rc) = run(&["-R", "/etc/hostname"]);
    assert_eq!(rc, 126);
    assert!(e.contains("failed to execute /etc/hostname: Permission denied"));
}

#[test]
fn verbose_exec_true() {
    let (o, e, rc) = run(&["-v", "-R", "/bin/true"]);
    assert_eq!(rc, 0);
    assert_eq!(
        o,
        "Switching on ADDR_NO_RANDOMIZE.\nExecute command `/bin/true'.\n"
    );
    assert!(e.is_empty());
}

#[test]
fn verbose_exec_failure_order() {
    let (o, e, rc) = run(&["-v", "-R", "nonexistent-xyz"]);
    assert_eq!(rc, 127);
    assert_eq!(
        o,
        "Switching on ADDR_NO_RANDOMIZE.\nExecute command `nonexistent-xyz'.\n"
    );
    assert!(e.contains("failed to execute nonexistent-xyz"));
}

#[test]
fn bad_short_option() {
    let (_, e, rc) = run(&["-Q"]);
    assert_eq!(rc, 1);
    assert_eq!(
        e,
        "setarch: invalid option -- 'Q'\nTry 'setarch --help' for more information.\n"
    );
}

#[test]
fn bad_long_option() {
    let (_, e, rc) = run(&["--bad"]);
    assert_eq!(rc, 1);
    assert_eq!(
        e,
        "setarch: unrecognized option '--bad'\nTry 'setarch --help' for more information.\n"
    );
}

#[test]
fn ambiguous_long_option() {
    let (_, e, rc) = run(&["--sh"]);
    assert_eq!(rc, 1);
    assert_eq!(
        e,
        "setarch: option '--sh' is ambiguous; possibilities: '--short-inode' '--show'\nTry 'setarch --help' for more information.\n"
    );
}

#[test]
fn long_option_with_arg_rejected() {
    let (_, e, rc) = run(&["--verbose=1"]);
    assert_eq!(rc, 1);
    assert!(e.contains("option '--verbose' doesn't allow an argument"));
}

#[test]
fn uname26_release() {
    // --uname-2.6 makes uname report a 2.6.x release
    let (o, _, rc) = run(&["--uname-2.6", "uname", "-r"]);
    assert_eq!(rc, 0);
    assert!(o.starts_with("2.6."), "got {o}");
}

#[test]
fn linux32_machine() {
    let (o, _, rc) = run(&["linux32", "uname", "-m"]);
    assert_eq!(rc, 0);
    assert!(o.contains("i386") || o.contains("i686"), "got {o}");
}

#[test]
fn help_exits_zero() {
    let (o, _, rc) = run(&["--help"]);
    assert_eq!(rc, 0);
    assert!(o.contains("Usage:"));
    assert!(o.contains("--uname-2.6"));
}
