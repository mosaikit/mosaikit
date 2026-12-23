//! The public feed and the events of what is public: service keys, snapshot and changes with tombstones, the
//! reconciliation of what no hook saw, and the signed webhook with its retry.

use std::sync::{Arc, Mutex};

use mosaikit_kernel::feed;
use mosaikit_kernel::tenancy::set_settings;
use mosaikit_kernel::testing::{start_with, TestKernel};
use mosaikit_kernel::{crud, metadata, public_home, Caller, Kind};
use serde_json::{json, Value};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use uuid::Uuid;

const NOTES: &str = "com.mosaikit.notes";

async fn note(t: &TestKernel, c: &Caller, title: &str) -> Uuid {
    let row = crud::create(t, c, NOTES, "notes", json!({ "title": title }).as_object().unwrap(), None)
        .await
        .unwrap();
    row["id"].as_str().unwrap().parse().unwrap()
}

/// A receiver of webhooks: answers with `status` and keeps what it got (headers and body).
async fn receiver(status: u16) -> (String, Arc<Mutex<Vec<(String, String)>>>) {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/hook", l.local_addr().unwrap());
    let got: Arc<Mutex<Vec<(String, String)>>> = Arc::default();
    let keep = got.clone();
    tokio::spawn(async move {
        loop {
            let Ok((mut s, _)) = l.accept().await else { break };
            let mut buf = vec![0u8; 16 * 1024];
            let mut n = 0;
            // read the head, then the body by Content-Length
            loop {
                let r = s.read(&mut buf[n..]).await.unwrap_or(0);
                if r == 0 {
                    break;
                }
                n += r;
                let text = String::from_utf8_lossy(&buf[..n]).to_string();
                if let Some(i) = text.find("\r\n\r\n") {
                    let len = text
                        .lines()
                        .find_map(|l| {
                            l.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                        })
                        .unwrap_or(0);
                    if n >= i + 4 + len {
                        keep.lock()
                            .unwrap()
                            .push((text[..i].to_string(), text[i + 4..i + 4 + len].to_string()));
                        break;
                    }
                }
            }
            let _ = s
                .write_all(
                    format!("HTTP/1.1 {status} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                        .as_bytes(),
                )
                .await;
        }
    });
    (url, got)
}

#[tokio::test]
async fn the_feed_follows_what_is_public_and_the_webhook_is_signed_and_retried() {
    let t = start_with(|c| c.allow_private_fetch = true).await;
    t.install("notes").await;
    let g = t.tenant("alfa").await;
    let anna = t.member(&g, "anna").await;
    let (mgr, anna) = (t.home(&g).await, t.home(&anna).await);
    let mut s = mgr.tenant.settings.clone();
    s.public_access_enabled = true;
    set_settings(&t, &mgr, &s).await.unwrap();
    let anna = t.caller(&anna.user, "alfa").await;

    // keys: only a Tenant Manager makes them; the secret shows once and is checked by its hash
    assert_eq!(feed::create_key(&t, &anna, "x", None).await.unwrap_err().kind, Kind::Forbidden);
    assert_eq!(feed::create_key(&t, &mgr, " ", None).await.unwrap_err().kind, Kind::BadRequest);
    assert_eq!(feed::create_key(&t, &mgr, "x", Some("ftp://a/b")).await.unwrap_err().kind, Kind::BadRequest);
    let (info, secret) = feed::create_key(&t, &mgr, "catalog", None).await.unwrap();
    assert!(secret.starts_with("msk_svc_") && secret.starts_with(&info.prefix));
    let (_, tenant) = feed::authenticate(&t, &secret).await.unwrap();
    assert_eq!(tenant, mgr.tenant.tenant_id);
    assert!(feed::authenticate(&t, "msk_svc_nope").await.is_err());
    assert!(feed::authenticate(&t, "other").await.is_err());

    // an empty feed, then a published item
    let first = feed::snapshot(&t, tenant, 0, 50).await.unwrap();
    assert_eq!((first["enabled"].clone(), first["total"].clone()), (json!(true), json!(0)));
    let open = note(&t, &anna, "open").await;
    let closed = note(&t, &anna, "closed").await;
    public_home::publish(&t, &anna, open).await.unwrap();
    let snap = feed::snapshot(&t, tenant, 0, 50).await.unwrap();
    assert_eq!(snap["total"], 1);
    let it = &snap["items"][0];
    assert_eq!((it["id"].clone(), it["title"].clone()), (json!(open), json!("open")));
    assert_eq!(it["dcat"]["dct:title"], "open");
    // the owner is not in the feed
    assert!(!snap.to_string().contains("anna"));
    let cursor = snap["cursor"].as_i64().unwrap();
    assert!(cursor > 0);

    // changes after a cursor: nothing, then the sheet changes (at once, no review), then a rename (found by the reconciler)
    let none = feed::changes(&t, tenant, cursor, 50).await.unwrap();
    assert_eq!(none["changes"], json!([]));
    metadata::put(
        &t,
        &anna,
        open,
        json!({ "description": "the open one", "keywords": ["a", "b"] }).as_object().unwrap(),
    )
    .await
    .unwrap();
    let ch = feed::changes(&t, tenant, cursor, 50).await.unwrap();
    assert_eq!(
        (ch["changes"][0]["op"].clone(), ch["changes"][0]["reason"].clone()),
        (json!("upsert"), json!("sheet"))
    );
    assert_eq!(ch["changes"][0]["item"]["dcat"]["dct:description"], "the open one");
    assert_eq!(ch["changes"][0]["item"]["dcat"]["dcat:keyword"], json!(["a", "b"]));
    let cursor = ch["cursor"].as_i64().unwrap();
    crud::update(&t, &anna, NOTES, "notes", open, json!({ "title": "open (renamed)" }).as_object().unwrap())
        .await
        .unwrap();
    assert_eq!(feed::reconcile(&t).await.unwrap(), 1);
    assert_eq!(feed::reconcile(&t).await.unwrap(), 0, "a second pass finds nothing new");
    let ch = feed::changes(&t, tenant, cursor, 50).await.unwrap();
    assert_eq!(ch["changes"][0]["item"]["title"], "open (renamed)");
    let cursor = ch["cursor"].as_i64().unwrap();

    // withdrawn: a tombstone, whatever the number of changes before it
    public_home::unpublish(&t, &anna, open, None).await.unwrap();
    let ch = feed::changes(&t, tenant, 0, 50).await.unwrap();
    assert_eq!(ch["changes"].as_array().unwrap().len(), 1, "one line per item: its last state");
    assert_eq!(
        (ch["changes"][0]["op"].clone(), ch["changes"][0]["reason"].clone()),
        (json!("delete"), json!("unpublish"))
    );
    assert!(ch["changes"][0].get("item").is_none());
    assert_eq!(feed::snapshot(&t, tenant, 0, 50).await.unwrap()["total"], 0);

    // removal of an item that is public (no hook): the reconciler writes the tombstone
    public_home::publish(&t, &anna, closed).await.unwrap();
    let before = feed::changes(&t, tenant, cursor, 50).await.unwrap()["cursor"].as_i64().unwrap();
    crud::delete(&t, &anna, NOTES, "notes", closed).await.unwrap();
    assert_eq!(feed::reconcile(&t).await.unwrap(), 1);
    let ch = feed::changes(&t, tenant, before, 50).await.unwrap();
    assert_eq!(
        (ch["changes"][0]["op"].clone(), ch["changes"][0]["reason"].clone()),
        (json!("delete"), json!("gone"))
    );

    // the webhook: a signed POST per change, the same number of the change for every try
    let (url, got) = receiver(200).await;
    let (_, hooked) = feed::create_key(&t, &mgr, "service", Some(&url)).await.unwrap();
    let key_hash = {
        use sha2::Digest;
        hex::encode(sha2::Sha256::digest(hooked.as_bytes()))
    };
    let third = note(&t, &anna, "third").await;
    public_home::publish(&t, &anna, third).await.unwrap();
    assert_eq!(feed::deliver(&t).await.unwrap(), 1);
    {
        let got = got.lock().unwrap();
        let (head, body) = &got[0];
        let body_json: Value = serde_json::from_str(body).unwrap();
        assert_eq!(
            (body_json["op"].clone(), body_json["id"].clone(), body_json["tenant"].clone()),
            (json!("upsert"), json!(third), json!("alfa"))
        );
        let sig = head
            .lines()
            .find_map(|l| {
                l.strip_prefix("x-mosaikit-signature: ").or_else(|| l.strip_prefix("X-Mosaikit-Signature: "))
            })
            .unwrap();
        use hmac::{Hmac, Mac};
        let mut m = Hmac::<sha2::Sha256>::new_from_slice(key_hash.as_bytes()).unwrap();
        m.update(body.as_bytes());
        assert_eq!(sig.trim(), format!("sha256={}", hex::encode(m.finalize().into_bytes())));
    }
    assert_eq!(feed::deliver(&t).await.unwrap(), 0, "delivered once");

    // a receiver that fails: the delivery stays, with a wait; a revoked key gets nothing more
    let (bad, tries) = receiver(500).await;
    let (binfo, _) = feed::create_key(&t, &mgr, "broken", Some(&bad)).await.unwrap();
    public_home::unpublish(&t, &anna, third, None).await.unwrap();
    assert_eq!(feed::deliver(&t).await.unwrap(), 1, "the good receiver took the tombstone");
    assert_eq!(tries.lock().unwrap().len(), 1, "the broken one was tried once");
    assert_eq!(feed::deliver(&t).await.unwrap(), 0, "the retry waits");
    assert_eq!(tries.lock().unwrap().len(), 1);
    feed::revoke_key(&t, &mgr, binfo.id).await.unwrap();
    assert!(feed::list_keys(&t, &mgr).await.unwrap().iter().any(|k| k.id == binfo.id && k.revoked));
}

#[tokio::test]
async fn a_folder_is_published_with_its_subfolders_or_for_its_own_level_only() {
    use mosaikit_kernel::files;
    use mosaikit_kernel::public_home::Scope;
    let t = start_with(|c| c.allow_private_fetch = true).await;
    t.install("files").await;
    let g = t.tenant("alfa").await;
    let anna = t.member(&g, "anna").await;
    let (mgr, anna) = (t.home(&g).await, t.home(&anna).await);
    let mut s = mgr.tenant.settings.clone();
    s.public_access_enabled = true;
    set_settings(&t, &mgr, &s).await.unwrap();
    let anna = t.caller(&anna.user, "alfa").await;
    let tenant = mgr.tenant.tenant_id;
    const FILES: &str = "com.mosaikit.files";

    let top = files::mkdir(&t, &anna, FILES, None, "Top").await.unwrap();
    let sub = files::mkdir(&t, &anna, FILES, Some(top.id), "Sub").await.unwrap();
    let a = files::upload(&t, &anna, FILES, Some(top.id), "a.txt", b"a", false).await.unwrap();
    let b = files::upload(&t, &anna, FILES, Some(sub.id), "b.txt", b"b", false).await.unwrap();

    async fn ids(t: &TestKernel, tenant: Uuid) -> Vec<Uuid> {
        let snap = feed::snapshot(t, tenant, 0, 100).await.unwrap();
        snap["items"].as_array().unwrap().iter().map(|i| i["id"].as_str().unwrap().parse().unwrap()).collect()
    }

    // the whole tree
    public_home::publish_scoped(&t, &anna, top.id, Scope::Tree).await.unwrap();
    let all = ids(&t, tenant).await;
    for id in [top.id, sub.id, a.id, b.id] {
        assert!(all.contains(&id), "tree covers {id}");
    }
    public_home::unpublish(&t, &anna, top.id, None).await.unwrap();
    assert!(ids(&t, tenant).await.is_empty());

    // this level only: the files and folders directly in it, not what is in the subfolder
    public_home::publish_scoped(&t, &anna, top.id, Scope::Level).await.unwrap();
    let lvl = ids(&t, tenant).await;
    for id in [top.id, sub.id, a.id] {
        assert!(lvl.contains(&id), "level covers {id}");
    }
    assert!(!lvl.contains(&b.id), "level does not cover the content of the subfolder");
    assert_eq!(public_home::scope_of(&t, top.id).await.unwrap(), Some(Scope::Level));
    // a file added later at that level is covered, one in the subfolder is not
    let c = files::upload(&t, &anna, FILES, Some(top.id), "c.txt", b"c", false).await.unwrap();
    let d = files::upload(&t, &anna, FILES, Some(sub.id), "d.txt", b"d", false).await.unwrap();
    let lvl = ids(&t, tenant).await;
    assert!(lvl.contains(&c.id) && !lvl.contains(&d.id));

    // widening to the tree
    public_home::publish_scoped(&t, &anna, top.id, Scope::Tree).await.unwrap();
    let all = ids(&t, tenant).await;
    assert!(all.contains(&b.id) && all.contains(&d.id));

    // a folder with an index.html is a site, not a collection; one without it is not
    let site = files::mkdir(&t, &anna, FILES, None, "Site").await.unwrap();
    let index =
        files::upload(&t, &anna, FILES, Some(site.id), "Index.HTML", b"<h1>x</h1>", false).await.unwrap();
    files::upload(&t, &anna, FILES, Some(site.id), "style.css", b"h1{}", false).await.unwrap();
    public_home::publish_scoped(&t, &anna, site.id, Scope::Tree).await.unwrap();
    let visitor = mosaikit_kernel::tenancy::anonymous(&t, "alfa").await.unwrap();
    let item = feed::item(&t, &visitor, site.id).await.unwrap().unwrap();
    assert_eq!(item["site"]["index"], serde_json::json!(index.id));
    let item = feed::item(&t, &visitor, top.id).await.unwrap().unwrap();
    assert!(item["site"].is_null(), "a collection has no index page");
}
