//! Filters of an app on the Home beyond choice and yes/no: tags, number and date ranges, a box on the map,
//! grouped in panels; counts and extents only over what the caller may see.

use mosaikit_kernel::catalog::{catalog, CatalogQuery};
use mosaikit_kernel::testing::{pack_dir, start};
use mosaikit_kernel::{crud, Kind};
use serde_json::{json, Value};

const ID: &str = "com.example.datasets";

fn package() -> Vec<u8> {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("plugin.toml"),
        r#"
id = "com.example.datasets"
name = "Datasets"
version = "1.0.0"
kind = "app"
description = "Datasets with a profile"
[requires]
mosaikit = ">=1.6, <2"
api = 1
[contribution]
icon = "D"
label = "Datasets"
[[resources]]
name = "datasets"
label = "Datasets"
title_field = "title"
fields = [
  { key = "title", label = "Title", kind = "text", required = true },
  { key = "themes", label = "Themes", kind = "tags", filter = true, group = "Content" },
  { key = "year", label = "Year", kind = "number", filter = true, group = "Content" },
  { key = "updated", label = "Updated", kind = "date", filter = true, group = "Time" },
  { key = "extent", label = "Extent", kind = "bbox", filter = true, group = "Place" },
]
[[metadata]]
fields = [
  { key = "theme", label = "Theme", kind = "choice", options = ["roads", "water"], filter = true, group = "ISO sheet" },
  { key = "scale", label = "Scale", kind = "number", filter = true, group = "ISO sheet" },
]
[ui]
entry = "index.html"
"#,
    )
    .unwrap();
    std::fs::create_dir_all(dir.path().join("ui")).unwrap();
    std::fs::write(dir.path().join("ui").join("index.html"), "<!doctype html><title>d</title>").unwrap();
    pack_dir(dir.path(), None)
}

fn q(attr: &[&str], range: &[&str], bbox: &[&str]) -> CatalogQuery {
    let v = |l: &[&str]| l.iter().map(|x| x.to_string()).collect();
    CatalogQuery {
        plugin: vec![ID.into()],
        attr: v(attr),
        range: v(range),
        bbox: v(bbox),
        ..Default::default()
    }
}

#[tokio::test]
async fn an_app_filters_on_tags_ranges_and_a_box() {
    let t = start().await;
    t.install_package(&package()).await.expect("install");
    let g = t.tenant("alfa").await;
    let anna = t.member(&g, "anna").await;
    let anna = t.home(&anna).await;
    let add = |v: Value| {
        let (t, anna) = (&t, &anna);
        async move { crud::create(t, anna, ID, "datasets", v.as_object().unwrap(), None).await }
    };
    // a text of words is a list; repeats (any case) and blanks go away
    let r = add(json!({ "title": "roads", "themes": " Roads, transport ,roads,", "year": 2019,
        "updated": "2024-03-01", "extent": [6.0, 36.0, 19.0, 47.0] }))
    .await
    .unwrap();
    assert_eq!(r["values"]["themes"], json!(["Roads", "transport"]));
    assert_eq!(r["values"]["extent"], json!([6.0, 36.0, 19.0, 47.0]));
    add(json!({ "title": "rivers", "themes": ["water"], "year": 2021, "updated": "2025-06-15",
        "extent": [10.0, 40.0, 12.0, 42.0] }))
    .await
    .unwrap();
    add(json!({ "title": "plain" })).await.unwrap();

    // bad values are refused
    for bad in [
        json!({ "title": "x", "themes": [1] }),
        json!({ "title": "x", "extent": [1, 2, 3] }),
        json!({ "title": "x", "extent": [10, 0, 5, 1] }),
        json!({ "title": "x", "extent": [0, -91, 1, 1] }),
    ] {
        assert_eq!(add(bad).await.unwrap_err().kind, Kind::BadRequest);
    }

    // the facets: tags with counts, the extent of numbers and dates, the box that holds all the boxes, and the panels
    let c = catalog(&t, &anna, &q(&[], &[], &[])).await.unwrap();
    assert_eq!(c.total, 3);
    let f = |k: &str| c.facets.iter().find(|f| f.key == format!("attr:{k}")).unwrap_or_else(|| panic!("{k}"));
    let themes = f("themes");
    assert_eq!((themes.kind.as_str(), themes.group.as_str()), ("tags", "Content"));
    let counts: Vec<_> = themes.values.iter().map(|v| (v.value.as_str(), v.count)).collect();
    assert_eq!(counts, [("Roads", 1), ("transport", 1), ("water", 1)]);
    let year = f("year");
    assert_eq!(
        (year.kind.as_str(), year.min.as_deref(), year.max.as_deref()),
        ("number", Some("2019"), Some("2021"))
    );
    let updated = f("updated");
    assert_eq!(
        (updated.kind.as_str(), updated.group.as_str(), updated.min.as_deref(), updated.max.as_deref()),
        ("date", "Time", Some("2024-03-01"), Some("2025-06-15"))
    );
    assert_eq!(f("extent").extent, Some([6.0, 36.0, 19.0, 47.0]));
    assert_eq!(f("extent").group, "Place");

    // a tag (any case), a range of numbers, a range of dates, a box that intersects
    assert_eq!(catalog(&t, &anna, &q(&["themes=roads"], &[], &[])).await.unwrap().total, 1);
    assert_eq!(catalog(&t, &anna, &q(&["themes=roads", "themes=water"], &[], &[])).await.unwrap().total, 2);
    assert_eq!(catalog(&t, &anna, &q(&[], &["year=2020.."], &[])).await.unwrap().total, 1);
    assert_eq!(catalog(&t, &anna, &q(&[], &["year=..2019"], &[])).await.unwrap().total, 1);
    assert_eq!(catalog(&t, &anna, &q(&[], &["updated=2024-01-01..2024-12-31"], &[])).await.unwrap().total, 1);
    assert_eq!(catalog(&t, &anna, &q(&[], &[], &["extent=11,41,30,50"])).await.unwrap().total, 2);
    assert_eq!(catalog(&t, &anna, &q(&[], &[], &["extent=20,0,30,10"])).await.unwrap().total, 0);
    // the other filters narrow the counts and the extents, not the one being edited
    let c = catalog(&t, &anna, &q(&["themes=water"], &[], &[])).await.unwrap();
    let year = c.facets.iter().find(|f| f.key == "attr:year").unwrap();
    assert_eq!((year.min.as_deref(), year.max.as_deref()), (Some("2021"), Some("2021")));
    let themes = c.facets.iter().find(|f| f.key == "attr:themes").unwrap();
    assert_eq!(themes.values.len(), 3, "the filter being edited keeps its own values");

    // the values are kept when an item changes, and cleared when emptied
    let id = catalog(&t, &anna, &q(&["themes=water"], &[], &[])).await.unwrap().items[0].id;
    crud::update(&t, &anna, ID, "datasets", id, json!({ "themes": [], "year": null }).as_object().unwrap())
        .await
        .unwrap();
    assert_eq!(catalog(&t, &anna, &q(&["themes=water"], &[], &[])).await.unwrap().total, 0);
    assert_eq!(catalog(&t, &anna, &q(&[], &["year=2021.."], &[])).await.unwrap().total, 0);
}

#[tokio::test]
async fn the_metadata_sheet_is_filterable() {
    let t = start().await;
    t.install_package(&package()).await.expect("install");
    let g = t.tenant("alfa").await;
    let anna = t.member(&g, "anna").await;
    let anna = t.home(&anna).await;
    let mut ids = vec![];
    for (title, sheet) in [
        (
            "roads",
            json!({ "keywords": ["Roads"], "licence": "CC-BY", "language": "it, en", "theme": "roads", "scale": 5000 }),
        ),
        (
            "rivers",
            json!({ "keywords": ["water"], "licence": "ODbL", "language": "it", "theme": "water", "scale": 25000 }),
        ),
    ] {
        let r = crud::create(&t, &anna, ID, "datasets", json!({ "title": title }).as_object().unwrap(), None)
            .await
            .unwrap();
        let id: uuid::Uuid = r["id"].as_str().unwrap().parse().unwrap();
        mosaikit_kernel::metadata::put(&t, &anna, id, sheet.as_object().unwrap()).await.unwrap();
        ids.push(id);
    }
    // the base fields are offered with no app chosen, in one group; the ones of the app once it is chosen
    let all = |plugin: Vec<String>| CatalogQuery { plugin, ..Default::default() };
    let c = catalog(&t, &anna, &all(vec![])).await.unwrap();
    let f = |k: &str| {
        c.facets.iter().find(|f| f.key == format!("attr:meta.{k}")).unwrap_or_else(|| panic!("{k}"))
    };
    assert_eq!(f("licence").group, "Metadata");
    assert_eq!(f("licence").values.len(), 2);
    let langs: Vec<_> = f("language").values.iter().map(|v| (v.value.as_str(), v.count)).collect();
    assert_eq!(langs, [("it", 2), ("en", 1)]);
    assert!(c.facets.iter().all(|f| f.key != "attr:meta.theme"));
    let c = catalog(&t, &anna, &all(vec![ID.into()])).await.unwrap();
    let theme = c.facets.iter().find(|f| f.key == "attr:meta.theme").expect("theme");
    assert_eq!((theme.group.as_str(), theme.label.as_str()), ("ISO sheet", "Theme"));
    let scale = c.facets.iter().find(|f| f.key == "attr:meta.scale").expect("scale");
    assert_eq!((scale.min.as_deref(), scale.max.as_deref()), (Some("5000"), Some("25000")));
    // combined filters narrow the result
    let with = |attr: &[&str], range: &[&str]| CatalogQuery {
        plugin: vec![ID.into()],
        attr: attr.iter().map(|x| x.to_string()).collect(),
        range: range.iter().map(|x| x.to_string()).collect(),
        ..Default::default()
    };
    assert_eq!(catalog(&t, &anna, &with(&["meta.licence=CC-BY"], &[])).await.unwrap().total, 1);
    assert_eq!(catalog(&t, &anna, &with(&["meta.language=en"], &[])).await.unwrap().total, 1);
    assert_eq!(catalog(&t, &anna, &with(&[], &["meta.scale=10000.."])).await.unwrap().total, 1);
    assert_eq!(
        catalog(&t, &anna, &with(&["meta.theme=roads", "meta.licence=ODbL"], &[])).await.unwrap().total,
        0
    );
}
