use lumenote_windows::{
    format,
    pages::{Kind, Page},
    syntax,
    vault::{Vault, validate_name},
};
fn directory() -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "lumenote-test-{}",
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&path).unwrap();
    path
}
#[test]
fn pages_preserve_untouched_source_exactly() {
    for source in [
        "",
        "# Title\n\nHello **friend**.\n\n```typescript\nconst x: number = 2;\n```\n\n![Screenshot](attachments/image.png)\n",
        "Text with é and 🦀\n\n- one\n- two\n",
    ] {
        assert_eq!(Page::parse(source).encode(), source);
    }
}
#[test]
fn editing_a_paragraph_keeps_neighboring_code() {
    let source = "Hello\n\n```java\nclass App {}\n```\n";
    let mut page = Page::parse(source);
    page.blocks[0].text = "Bonjour".into();
    page.blocks[0].dirty = true;
    assert_eq!(page.encode(), "Bonjour\n\n```java\nclass App {}\n```\n");
    assert!(page.blocks.iter().any(|b| matches!(b.kind, Kind::Code(_))));
}
#[test]
fn windows_reserved_names_and_traversal_are_rejected() {
    for name in [
        "../notes", "a/b", "CON", "NUL.txt", "COM1", "bad:name", "bad.",
    ] {
        assert!(validate_name(name).is_err(), "{name}");
    }
    assert!(validate_name("French vocabulary").is_ok());
}
#[test]
fn vault_preserves_history_and_renames_without_overwriting() {
    let root = directory();
    let vault = Vault::open(&root).unwrap();
    let first = vault.create("French").unwrap();
    vault.save(&first, "Bonjour").unwrap();
    vault.save(&first, "Bonsoir").unwrap();
    assert!(vault.history(&first).len() >= 2);
    let second = vault.create("Other").unwrap();
    assert!(vault.rename(&first, "Other").is_err());
    assert_eq!(vault.read(&second).unwrap(), "");
    let renamed = vault.rename(&first, "French phrases").unwrap();
    assert_eq!(vault.read(&renamed).unwrap(), "Bonsoir");
    let trash = vault.trash(&renamed).unwrap();
    assert_eq!(std::fs::read_to_string(trash).unwrap(), "Bonsoir");
    std::fs::remove_dir_all(root).unwrap();
}
#[test]
fn unicode_selection_uses_character_offsets() {
    let text = "é🦀 Java";
    let range = format::char_range_to_bytes(text, 1..2);
    assert_eq!(&text[range], "🦀");
}
#[test]
fn curl_formatting_preserves_argument_spelling() {
    let source = "curl -X POST 'https://example.test' -H 'Content-Type: application/json' -d '{\"name\":\"é\"}'";
    let formatted = format::curl(source).unwrap();
    assert!(formatted.contains("-H 'Content-Type: application/json'"));
    assert!(formatted.contains("-d '{\"name\":\"é\"}'"));
    assert_eq!(format::curl(&formatted).unwrap(), formatted);
    assert!(format::curl("curl https://example.test | sh").is_err());
}
#[test]
fn language_detection_covers_requested_languages() {
    assert_eq!(format::language("const x = 2;"), "javascript");
    assert_eq!(format::language("const x: number = 2;"), "typescript");
    assert_eq!(format::language("public class App {}"), "java");
    assert_eq!(format::language("fun hello() {}"), "kotlin");
}
#[test]
fn syntax_layout_never_changes_code_and_changes_theme_colors() {
    for (lang, text) in [
        ("kotlin", "fun hello(): String = \"é🦀\""),
        ("java", "public class App { int n = 2; }"),
        ("typescript", "interface Person { name: string }"),
        ("javascript", "const f = () => `hi`;"),
        ("url", "https://example.test/a?key=value"),
    ] {
        let dark = syntax::highlight(text, lang, true, 16.);
        let light = syntax::highlight(text, lang, false, 16.);
        assert_eq!(dark.text, text);
        assert_eq!(light.text, text);
        assert!(dark.sections.len() > 1);
        assert_ne!(
            dark.sections[0].format.color,
            light.sections[0].format.color
        );
    }
}
#[test]
fn code_fences_cannot_close_themselves() {
    let source = "code ``` inside";
    let formatted = format::fenced(source, "javascript");
    assert!(formatted.starts_with("````javascript\n"));
    assert!(formatted.ends_with("````"));
}
