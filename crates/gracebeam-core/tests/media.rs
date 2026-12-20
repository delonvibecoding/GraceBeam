use gracebeam_core::media::scan;
use gracebeam_core::model::MediaKind;

#[test]
fn scans_nested_media_and_skips_others() {
    let d = std::env::temp_dir().join(format!("gb-media-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("Motions/Sub")).unwrap();
    std::fs::create_dir_all(d.join(".hidden")).unwrap();
    for f in ["a.JPG", "Motions/b.mp4", "Motions/Sub/c.webm", "notes.txt", ".hidden/x.png", "Motions/old.wmv"] {
        std::fs::write(d.join(f), b"x").unwrap();
    }
    let root = d.to_string_lossy().into_owned();
    let found = scan(std::slice::from_ref(&root), 100);
    let names: Vec<_> = found.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["a.JPG", "b.mp4", "c.webm"]);
    assert_eq!(found[0].kind, MediaKind::Image);
    assert_eq!(found[1].kind, MediaKind::Video);
    assert_eq!(scan(std::slice::from_ref(&root), 2).len(), 2, "limit respected");
    assert!(scan(&["/does/not/exist".into()], 10).is_empty());
    std::fs::remove_dir_all(&d).unwrap();
}
