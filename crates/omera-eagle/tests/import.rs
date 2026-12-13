//! Integration tests for the Eagle importer: fixture generation, mapping,
//! idempotency, source immutability and the acceptance-sized run.

use std::io::Write;
use std::path::{Path, PathBuf};

use omera_eagle::{preview_import, run_import, EagleImportOptions, EagleImportStatus};
use omera_storage::Database;

/// Build a tiny valid PNG so the copy and metadata paths run for real.
fn write_png(path: &Path) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    let file = std::fs::File::create(path).unwrap();
    let mut encoder = png::Encoder::new(file, 2, 2);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&[
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
        ])
        .unwrap();
    writer.finish().unwrap();
}

struct FixtureItem<'a> {
    id: &'a str,
    name: &'a str,
    folders: &'a [&'a str],
    tags: &'a [&'a str],
    star: Option<u8>,
    url: Option<&'a str>,
    annotation: Option<&'a str>,
    deleted: bool,
    write_media: bool,
}

fn build_library(root: &Path, items: &[FixtureItem<'_>]) {
    std::fs::create_dir_all(root.join("images")).unwrap();
    let metadata = serde_json::json!({
        "applicationVersion": "4.0.0",
        "folders": [
            { "id": "f-brand", "name": "Brand refresh", "children": [
                { "id": "f-brand-2026", "name": "2026", "children": [] }
            ]},
            { "id": "f-client-a", "name": "Client A", "children": [] },
            { "id": "f-locked", "name": "Locked", "password": "hunter2", "children": [] },
        ],
    });
    std::fs::write(
        root.join("metadata.json"),
        serde_json::to_vec_pretty(&metadata).unwrap(),
    )
    .unwrap();
    std::fs::write(
        root.join("tags.json"),
        serde_json::to_vec(&serde_json::json!({
            "historyTags": ["reference", "mood"],
            "starredTags": ["hero"]
        }))
        .unwrap(),
    )
    .unwrap();

    for item in items {
        let info = root.join("images").join(format!("{}.info", item.id));
        std::fs::create_dir_all(&info).unwrap();
        if item.write_media {
            write_png(&info.join(format!("{}.png", item.name)));
        }
        // Every real library has a thumbnail; it must never be imported.
        std::fs::write(info.join(format!("{}_thumbnail.png", item.name)), b"thumb").unwrap();
        let item_metadata = serde_json::json!({
            "id": item.id,
            "name": item.name,
            "ext": "png",
            "size": 1234,
            "folders": item.folders,
            "tags": item.tags,
            "star": item.star,
            "url": item.url,
            "annotation": item.annotation,
            "isDeleted": item.deleted,
            "palettes": [{"color": [12, 34, 56]}],
        });
        std::fs::write(
            info.join("metadata.json"),
            serde_json::to_vec_pretty(&item_metadata).unwrap(),
        )
        .unwrap();
    }
}

fn managed_vault(db: &Database, dir: &Path) -> i64 {
    std::fs::create_dir_all(dir).unwrap();
    db.add_folder_with_mode(&dir.to_string_lossy(), "managed", None, None, None, true)
        .unwrap()
        .id
}

fn options(root: &Path, target: i64) -> EagleImportOptions {
    EagleImportOptions {
        library_root: root.to_path_buf(),
        target_folder_id: target,
        target_album_id: None,
        preview_limit: 50,
    }
}

fn sample_items() -> Vec<FixtureItem<'static>> {
    vec![
        FixtureItem {
            id: "item-nested",
            name: "nested ref",
            folders: &["f-brand-2026"],
            tags: &["reference", "mood"],
            star: Some(5),
            url: Some("https://example.com/page"),
            annotation: Some("line one\nline two"),
            deleted: false,
            write_media: true,
        },
        FixtureItem {
            id: "item-unfiled",
            name: "unfiled ref",
            folders: &[],
            tags: &[],
            star: None,
            url: None,
            annotation: None,
            deleted: false,
            write_media: true,
        },
        FixtureItem {
            id: "item-multi",
            name: "multi folder",
            folders: &["f-brand", "f-client-a"],
            tags: &[],
            star: Some(3),
            url: None,
            annotation: None,
            deleted: false,
            write_media: true,
        },
        FixtureItem {
            id: "item-trashed",
            name: "trashed",
            folders: &["f-brand"],
            tags: &[],
            star: None,
            url: None,
            annotation: None,
            deleted: true,
            write_media: true,
        },
        FixtureItem {
            id: "item-locked",
            name: "locked folder item",
            folders: &["f-locked"],
            tags: &[],
            star: None,
            url: None,
            annotation: None,
            deleted: false,
            write_media: true,
        },
        FixtureItem {
            id: "item-broken",
            name: "missing media",
            folders: &[],
            tags: &[],
            star: None,
            url: None,
            annotation: None,
            deleted: false,
            write_media: false,
        },
    ]
}

#[test]
fn preview_classifies_every_item_without_writing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("Refs.library");
    build_library(&root, &sample_items());
    let vault = dir.path().join("vault");
    let db = Database::connect_in_memory().unwrap();
    let target = managed_vault(&db, &vault);

    let preview = preview_import(&db, &options(&root, target)).unwrap();
    assert_eq!(preview.total_items, 6);
    assert_eq!(preview.counts.get("imported"), Some(&3));
    assert_eq!(preview.counts.get("trashed"), Some(&1));
    assert_eq!(preview.counts.get("broken"), Some(&1));
    assert_eq!(preview.counts.get("unsupported"), Some(&1));
    // The locked folder's item is not placed in it; it imports unfiled.
    let nested = preview
        .items
        .iter()
        .find(|item| item.eagle_id == "item-nested")
        .unwrap();
    assert_eq!(nested.folder_path.as_deref(), Some("Brand refresh/2026"));
    let multi = preview
        .items
        .iter()
        .find(|item| item.eagle_id == "item-multi")
        .unwrap();
    assert_eq!(multi.folder_path.as_deref(), Some("Brand refresh"));
    assert_eq!(multi.extra_folders, vec!["Client A".to_string()]);
    let locked = preview
        .items
        .iter()
        .find(|item| item.eagle_id == "item-locked")
        .unwrap();
    assert_eq!(locked.status, EagleImportStatus::Unsupported);
    assert!(locked.folder_path.is_none(), "locked folders are not used");
    assert!(locked.detail.as_deref().unwrap().contains("encrypted"));

    // Preview wrote nothing: no files, no folders, no records.
    assert!(std::fs::read_dir(&vault).unwrap().next().is_none());
    assert_eq!(db.count_all_files().unwrap(), 0);
    assert_eq!(db.list_folders().unwrap().len(), 1); // just the vault root
}

#[test]
fn import_maps_folders_tags_ratings_notes_and_urls() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("Refs.library");
    build_library(&root, &sample_items());
    let vault = dir.path().join("vault");
    let db = Database::connect_in_memory().unwrap();
    let target = managed_vault(&db, &vault);

    let report = run_import(&db, &options(&root, target)).unwrap();
    assert_eq!(report.imported, 3);
    assert_eq!(report.trashed, 1);
    assert_eq!(report.broken, 1);
    assert_eq!(report.unsupported, 1);
    assert!(
        report.folder_tags >= 1,
        "extra membership became a folder tag"
    );

    let files = db.search_files(&Default::default()).unwrap();
    assert_eq!(files.len(), 3);
    let nested = files
        .iter()
        .find(|file| file.path.ends_with("nested ref.png"))
        .unwrap();
    assert_eq!(nested.rating, Some(10), "5 stars map to rating 10");
    assert_eq!(nested.notes.as_deref(), Some("line one\nline two"));
    assert_eq!(
        nested.source_url.as_deref(),
        Some("https://example.com/page")
    );
    assert!(nested.content_hash.is_some());
    let folder = db
        .find_folder_by_id(nested.folder_id.unwrap())
        .unwrap()
        .unwrap();
    assert!(folder.path.ends_with("Brand refresh/2026"));
    // Eagle tag names became file tags.
    let tags: Vec<String> = db
        .get_file_tags(nested.id.unwrap())
        .unwrap()
        .into_iter()
        .map(|tag| tag.name)
        .collect();
    assert!(tags.contains(&"reference".to_string()));
    assert!(tags.contains(&"mood".to_string()));

    let multi = files
        .iter()
        .find(|file| file.path.ends_with("multi folder.png"))
        .unwrap();
    assert_eq!(multi.rating, Some(6), "3 stars map to rating 6");
    let multi_tags: Vec<String> = db
        .get_file_tags(multi.id.unwrap())
        .unwrap()
        .into_iter()
        .map(|tag| tag.name)
        .collect();
    assert!(multi_tags.contains(&"Client A".to_string()));

    let unfiled = files
        .iter()
        .find(|file| file.path.ends_with("unfiled ref.png"))
        .unwrap();
    let inbox = db
        .search_files_cursor_page(&omera_domain::SearchCriteria {
            unfiled: Some(true),
            ..Default::default()
        })
        .unwrap();
    // Unfiled items live at the vault root, so they are filed under the vault
    // folder rather than folder-less; the Inbox predicate still reports none.
    assert!(!unfiled.path.contains("Brand refresh"));
    assert_eq!(inbox.total, 0);
}

#[test]
fn rerun_is_idempotent_and_source_is_byte_identical() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("Refs.library");
    build_library(&root, &sample_items());
    let vault = dir.path().join("vault");
    let db = Database::connect_in_memory().unwrap();
    let target = managed_vault(&db, &vault);

    let before = omera_eagle::importer_digest_for_test(&root);
    let first = run_import(&db, &options(&root, target)).unwrap();
    assert_eq!(first.imported, 3);
    let files_after_first = db.count_all_files().unwrap();
    let folders_after_first = db.list_folders().unwrap().len();
    let tags_after_first = db.list_tags().unwrap().len();

    let second = run_import(&db, &options(&root, target)).unwrap();
    assert_eq!(second.imported, 0);
    assert_eq!(second.duplicates, 3);
    assert_eq!(db.count_all_files().unwrap(), files_after_first);
    assert_eq!(db.list_folders().unwrap().len(), folders_after_first);
    assert_eq!(db.list_tags().unwrap().len(), tags_after_first);

    let after = omera_eagle::importer_digest_for_test(&root);
    assert_eq!(before, after, "the source library must not change");
}

#[test]
fn ten_thousand_item_library_imports_cleanly() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("Big.library");
    std::fs::create_dir_all(root.join("images")).unwrap();
    std::fs::write(
        root.join("metadata.json"),
        serde_json::to_vec(&serde_json::json!({
            "folders": [
                { "id": "a", "name": "Project A", "children": [
                    { "id": "b", "name": "B", "children": [] }
                ]},
            ]
        }))
        .unwrap(),
    )
    .unwrap();

    let png_bytes = {
        let tmp = dir.path().join("source.png");
        write_png(&tmp);
        std::fs::read(tmp).unwrap()
    };
    const COUNT: usize = 10_000;
    for index in 0..COUNT {
        let id = format!("item-{index:05}");
        let info = root.join("images").join(format!("{id}.info"));
        std::fs::create_dir_all(&info).unwrap();
        let mut file = std::fs::File::create(info.join("ref.png")).unwrap();
        file.write_all(&png_bytes).unwrap();
        let folders = if index % 5 == 0 {
            serde_json::json!(["b"])
        } else if index % 3 == 0 {
            serde_json::json!(["a"])
        } else {
            serde_json::json!([])
        };
        std::fs::write(
            info.join("metadata.json"),
            serde_json::to_vec(&serde_json::json!({
                "id": id, "name": format!("ref {index}"), "ext": "png",
                "folders": folders, "tags": ["bulk"], "star": (index % 6) as u8,
            }))
            .unwrap(),
        )
        .unwrap();
    }

    let vault = dir.path().join("vault");
    let db = Database::connect_in_memory().unwrap();
    let target = managed_vault(&db, &vault);
    let report = run_import(
        &db,
        &EagleImportOptions {
            preview_limit: 10,
            ..options(&root, target)
        },
    )
    .unwrap();
    assert_eq!(report.imported, COUNT);
    assert_eq!(db.count_all_files().unwrap() as usize, COUNT);

    let folder_b = db
        .list_folders()
        .unwrap()
        .into_iter()
        .find(|folder| folder.path.ends_with("Project A/B"))
        .unwrap();
    assert_eq!(db.count_files(folder_b.id).unwrap() as usize, COUNT / 5);
    // All items carry the Eagle tag.
    assert_eq!(db.list_tags().unwrap().len(), 1);
    assert_eq!(
        db.tag_counts().unwrap()[&db.list_tags().unwrap()[0].id],
        COUNT as i64
    );
}

#[test]
fn tags_json_is_optional_and_thumbnails_are_never_imported() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("Minimal.library");
    build_library(&root, &sample_items());
    std::fs::remove_file(root.join("tags.json")).unwrap();
    let vault = dir.path().join("vault");
    let db = Database::connect_in_memory().unwrap();
    let target = managed_vault(&db, &vault);
    let report = run_import(&db, &options(&root, target)).unwrap();
    assert_eq!(report.imported, 3);
    for file in db.search_files(&Default::default()).unwrap() {
        let name = PathBuf::from(&file.path)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string();
        assert!(!name.ends_with("_thumbnail.png"), "{name} is a thumbnail");
    }
}

#[test]
fn rejects_a_non_eagle_directory_and_a_locked_target() {
    let dir = tempfile::tempdir().unwrap();
    let not_a_library = dir.path().join("plain");
    std::fs::create_dir_all(&not_a_library).unwrap();
    let db = Database::connect_in_memory().unwrap();
    let vault = dir.path().join("vault");
    let target = managed_vault(&db, &vault);
    assert!(preview_import(&db, &options(&not_a_library, target)).is_err());

    let root = dir.path().join("Refs.library");
    build_library(&root, &sample_items());
    let link = dir.path().join("linked");
    std::fs::create_dir_all(&link).unwrap();
    let link_id = db
        .add_folder_with_mode(&link.to_string_lossy(), "link", None, None, None, true)
        .unwrap()
        .id;
    let error = run_import(&db, &options(&root, link_id)).unwrap_err();
    assert!(error.contains("managed"), "{error}");
}
