//! Save As must store the new filename in the native manifest, not just the in-session tab name.

use photowaraq_automation::{Headless, files};
use serde_json::json;

#[test]
fn native_save_as_reopens_with_the_written_filename() {
    let dir = std::env::temp_dir().join(format!(
        "pc-native-save-name-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let first = dir.join("FirstTest.pwaraq");
    let second = dir.join("SecondTest.pwaraq");
    let mut headless = Headless::trusted_local();
    headless.handle("doc.new", json!({"width": 8, "height": 8, "name": "Old Title"})).unwrap();
    headless.handle("doc.save", json!({"path": first.to_str().unwrap()})).unwrap();
    assert_eq!(files::open(&first).unwrap().document.name, "FirstTest.pwaraq");
    headless.handle("doc.save", json!({"path": second.to_str().unwrap()})).unwrap();
    assert_eq!(headless.session.active().unwrap().doc.name, "SecondTest.pwaraq");
    assert_eq!(files::open(&second).unwrap().document.name, "SecondTest.pwaraq");
    // Save back in place and retain the correct title after another edit.
    headless.handle("engine.execute", json!({"command":"image.adjustments.invert", "params":{}})).unwrap();
    headless.handle("doc.save", json!({})).unwrap();
    assert_eq!(files::open(&second).unwrap().document.name, "SecondTest.pwaraq");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn workspace_encoded_native_bundle_uses_requested_name_without_mutating_source() {
    let mut headless = Headless::trusted_local();
    headless.handle("doc.new", json!({"width": 8, "height": 8, "name": "Original"})).unwrap();
    let doc = &headless.session.active().unwrap().doc;
    let (bytes, warnings) = files::save_bytes(doc, "exports/Renamed.pwaraq", None, &Default::default()).unwrap();
    assert!(warnings.is_empty());
    let reopened = files::open_bytes("Renamed.pwaraq", &bytes).unwrap().document;
    assert_eq!(reopened.name, "Renamed.pwaraq");
    assert_eq!(doc.name, "Original", "a copy should not retarget the open document");
}

#[cfg(unix)]
#[test]
fn native_save_preserves_backslashes_in_the_written_filename() {
    let dir = std::env::temp_dir().join(format!(
        "pc-native-backslash-name-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let filename = r"Renamed\Copy.pwaraq";
    let path = dir.join(filename);
    let mut headless = Headless::trusted_local();
    headless.handle("doc.new", json!({"width": 8, "height": 8, "name": "Original"})).unwrap();
    let doc = &headless.session.active().unwrap().doc;

    files::save(doc, &path, None, &Default::default(), None).unwrap();

    let manifest = photowaraq_format::read_manifest(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(manifest.document.name, filename);
    assert_eq!(files::open(&path).unwrap().document.name, filename);
    assert_eq!(doc.name, "Original", "saving a snapshot must not rename the source");
    drop(headless);
    std::fs::remove_dir_all(dir).unwrap();
}
