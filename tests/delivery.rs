use std::process::Command;
#[test]
fn nested_numbers_survive_a_multiline_message() {
    let dir = std::env::temp_dir().join(format!("synapse-delivery-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let call = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_synapse"))
            .current_dir(&dir)
            .args(args)
            .output()
            .unwrap()
    };
    let body =
        "{\r\n  \"job\": [18446744073709551617, 1.234567890123456789],\n  \"text\": \"a\\nb\"\n}";
    let sent = call(&["send", "ali\"ce", "bob", body]);
    let received = call(&["read", "bob"]);
    std::fs::remove_dir_all(dir).unwrap();
    assert!(sent.status.success() && received.status.success());
    let output = String::from_utf8(received.stdout).unwrap();
    assert_eq!(output.lines().count(), 1);
    assert!(output.contains("18446744073709551617"), "{output}");
    assert!(output.contains("1.234567890123456789"));
    let v: serde_json::Value = serde_json::from_str(&output).unwrap();
    assert_eq!(v["from"], "ali\"ce");
    assert_eq!(v["payload"]["text"], "a\nb");
}
