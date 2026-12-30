use std::io::Write;
use std::process::{Command, Output, Stdio};

fn kapsid(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kapsid"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // The child may exit before reading its input, so a broken pipe is fine here.
    let _ = child.stdin.take().unwrap().write_all(input);
    child.wait_with_output().unwrap()
}

#[test]
fn a12_empty_input_exits_with_zero() {
    let result = kapsid(&[], b"");
    assert_eq!(result.status.code(), Some(0));
    assert!(result.stdout.is_empty());
}

#[test]
fn list_gives_line_and_column_but_not_the_number() {
    let result = kapsid(&[], "first line\nZoë 10000000146\n".as_bytes());
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(result.stdout).unwrap(),
        "-:2:5  TR_ID  …46\n"
    );
}

#[test]
fn mask_exits_with_zero() {
    let result = kapsid(&["--mask"], b"id 10000000146\n");
    assert_eq!(result.status.code(), Some(0));
    assert_eq!(result.stdout, b"id [TR_ID]\n");
}

#[test]
fn unreadable_input_does_not_count_as_clean() {
    assert_eq!(kapsid(&[], &[0xff, 0xfe]).status.code(), Some(2));
    assert_eq!(kapsid(&["no-such-file"], b"").status.code(), Some(2));
}
