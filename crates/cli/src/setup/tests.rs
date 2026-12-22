use super::pairing::*;
use super::*;

use std::fs::{self};

use anyherd_backend::{ApiKey, BackendError, Grant};

use std::io::Cursor;

#[test]
fn four_digits_are_accepted_after_trimming() {
    assert_eq!(validate_code("1234\n").unwrap(), "1234");
    assert_eq!(validate_code("  0042  ").unwrap(), "0042");
}

#[test]
fn anything_else_is_rejected() {
    assert!(validate_code("123").is_err());
    assert!(validate_code("12345").is_err());
    assert!(validate_code("12a4").is_err());
    assert!(validate_code("").is_err());
    assert!(validate_code("-123").is_err());
}

#[test]
fn prompt_reads_one_line_and_validates_it() {
    let mut output = Vec::new();
    let code = prompt_code(Cursor::new("4321\nignored\n"), &mut output).unwrap();
    assert_eq!(code, "4321");
    assert!(String::from_utf8(output).unwrap().contains("4-digit code"));
}

#[test]
fn prompt_retries_a_mistyped_code() {
    let mut output = Vec::new();
    let code = prompt_code(Cursor::new("12\n1234\n"), &mut output).unwrap();
    assert_eq!(code, "1234");
    assert!(String::from_utf8(output)
        .unwrap()
        .contains("Please try again"));
}

#[test]
fn prompt_gives_up_after_repeated_mistakes() {
    let error = prompt_code(Cursor::new("a\nb\nc\nd\n"), Vec::new()).unwrap_err();
    assert!(error.to_string().contains("exactly 4 digits"));
}

#[test]
fn prompt_fails_on_end_of_input() {
    let error = prompt_code(Cursor::new(""), Vec::new()).unwrap_err();
    assert!(error.to_string().contains("no code was entered"));
}

#[test]
fn grant_is_described_in_plain_words() {
    let grant = Grant {
        permission: "readwrite".into(),
        all_spaces: false,
    };
    assert_eq!(describe_grant(&grant), "readwrite, selected spaces");
    assert_eq!(
        describe_grant(&Grant::default()),
        "unknown permission, selected spaces"
    );
}

#[test]
fn server_error_during_start_mentions_the_desktop_app() {
    let error = start_error(
        BackendError::Status {
            status: 500,
            message: "server error (failed to create a new challenge)".into(),
        },
        "http://127.0.0.1:31009",
    );
    let text = error.to_string();
    assert!(text.contains("could not start pairing"));
    assert!(text.contains("desktop app is open"));
}

#[test]
fn rejected_code_asks_for_a_new_approval() {
    let error = finish_error(
        BackendError::Status {
            status: 401,
            message: String::new(),
        },
        "http://127.0.0.1:31009",
    );
    assert!(error.to_string().contains("did not accept that code"));
}

#[test]
fn saved_key_round_trips_and_is_private() {
    let dir = std::env::temp_dir().join(format!("anyherd-test-{}", std::process::id()));
    let path = dir.join("key");
    let key = ApiKey::new("anytype_test_key").unwrap();

    save_key(&path, &key).unwrap();
    let loaded = read_key_file(&path).unwrap().unwrap();
    assert_eq!(loaded, key);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn blank_key_file_counts_as_missing() {
    let dir = std::env::temp_dir().join(format!("anyherd-blank-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("key");
    fs::write(&path, "  \n").unwrap();
    assert!(read_key_file(&path).unwrap().is_none());
    fs::remove_dir_all(&dir).unwrap();
}
