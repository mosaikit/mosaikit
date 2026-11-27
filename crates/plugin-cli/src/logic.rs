//! `gen`, the logic side: `src/generated.rs`, the Rust (WASM) code of the rules a model states.
//!
//! The rules are the ones that need no more than the values of one item (and, for the guard on delete, a count):
//! - every text is trimmed;
//! - `default`: a new item gets the value when it has none;
//! - `min`, `max`: a number outside the range is refused;
//! - `on_delete = "restrict"` on a relation: an item that an item the person can see points at is not deleted.
//!
//! `generated.rs` is rewritten every time. `lib.rs` and `custom.rs` are written once and are the developer's: `custom.rs`
//! has two points that run after the generated rules, and the list of commands in `lib.rs` takes their own.

use crate::model::{Entity, Field, Model};

pub const LIB_RS: &str = include_str!("../templates/model/src/lib.rs");
pub const CUSTOM_RS: &str = include_str!("../templates/model/src/custom.rs");

/// A Rust string literal.
fn lit(s: &str) -> String {
    format!("{s:?}")
}

/// A number as a Rust `f64` literal.
fn num(x: f64) -> String {
    format!("{x:?}")
}

fn texts(e: &Entity) -> impl Iterator<Item = &Field> {
    e.fields.iter().filter(|f| f.kind == "text")
}

fn defaults(e: &Entity) -> impl Iterator<Item = (&Field, &String)> {
    e.fields.iter().filter_map(|f| f.default.as_ref().map(|d| (f, d)))
}

fn ranges(e: &Entity) -> impl Iterator<Item = &Field> {
    e.fields.iter().filter(|f| f.min.is_some() || f.max.is_some())
}

/// The relations that restrict the deletion of `target`: (entity, field) pairs.
fn guards<'a>(m: &'a Model, target: &str) -> Vec<(&'a Entity, &'a Field)> {
    m.entities
        .iter()
        .flat_map(|e| e.fields.iter().map(move |f| (e, f)))
        .filter(|(_, f)| {
            f.kind == "ref" && f.on_delete.as_deref() == Some("restrict") && f.to.as_deref() == Some(target)
        })
        .collect()
}

fn hook_fn(m: &Model, e: &Entity) -> String {
    let t = &e.name;
    let mut s = String::new();
    s.push_str(&format!("/// The hooks of `{t}`: the rules of the model, then the ones of `custom.rs`.\n"));
    s.push_str(&format!("pub fn {t}_hook(ctx: &Ctx, hook: &Hook) -> Result<Option<Values>> {{\n"));
    s.push_str("    if hook.hook == \"after_delete\" {\n");
    for (from, f) in guards(m, t) {
        s.push_str(&format!(
            "        let used = ctx\n            .db()\n            .query_one(\"select count(*)::int as n from {} where {} = $1\", &[json!(hook.id.clone().unwrap_or_default())])?\n            .and_then(|r| r[\"n\"].as_i64())\n            .unwrap_or(0);\n        if used > 0 {{\n            return Err(Error::msg({}));\n        }}\n",
            from.name,
            f.key,
            lit(&format!("{} is used by {}: delete them or point them elsewhere first", e.label(), from.label())),
        ));
    }
    s.push_str("        custom::after_delete(ctx, hook)?;\n        return Ok(None);\n    }\n");
    s.push_str("    let mut v = hook.values.clone();\n");
    for f in texts(e) {
        s.push_str(&format!(
            "    if v.get({k}).is_some() {{\n        let t = v.str({k}).trim().to_string();\n        v.set({k}, t);\n    }}\n",
            k = lit(&f.key)
        ));
    }
    for (f, d) in defaults(e) {
        let k = lit(&f.key);
        let (cond, value) = match f.kind.as_str() {
            "number" => (format!("v.f64({k}).is_none()"), num(d.trim().parse::<f64>().unwrap_or_default())),
            "bool" => (format!("v.get({k}).is_none()"), d.clone()),
            _ => (format!("v.str({k}).is_empty()"), lit(d)),
        };
        s.push_str(&format!(
            "    if hook.hook == \"before_create\" && {cond} {{\n        v.set({k}, {value});\n    }}\n"
        ));
    }
    for f in ranges(e) {
        let k = lit(&f.key);
        s.push_str(&format!("    if let Some(x) = v.f64({k}) {{\n"));
        if let Some(a) = f.min {
            s.push_str(&format!(
                "        if x < {} {{\n            return Err(Error::msg({}));\n        }}\n",
                num(a),
                lit(&format!("{}: at least {a}", f.label()))
            ));
        }
        if let Some(b) = f.max {
            s.push_str(&format!(
                "        if x > {} {{\n            return Err(Error::msg({}));\n        }}\n",
                num(b),
                lit(&format!("{}: at most {b}", f.label()))
            ));
        }
        s.push_str("    }\n");
    }
    s.push_str("    Ok(Some(custom::before_save(ctx, hook, v)?))\n}\n");
    s
}

fn tests(m: &Model) -> String {
    let mut s = String::from(
        "#[cfg(test)]\nmod tests {\n    use super::*;\n    use mosaikit_plugin_sdk::testing::MockHost;\n\n    fn run(host: &MockHost, hook: &str, resource: &str, values: Value) -> std::result::Result<Option<Values>, String> {\n        host.hook(&crate::__msk_registry(), hook, resource, values)\n    }\n",
    );
    for e in &m.entities {
        let t = &e.name;
        if let Some(f) = texts(e).next() {
            s.push_str(&format!(
                "\n    #[test]\n    fn {t}_trims_its_texts() {{\n        let v = run(&MockHost::new(), \"before_create\", {t:?}, json!({{ {k}: \"  x  \" }})).unwrap().unwrap();\n        assert_eq!(v.str({k}), \"x\");\n    }}\n",
                k = lit(&f.key)
            ));
        }
        let ds: Vec<_> = defaults(e).collect();
        if !ds.is_empty() {
            s.push_str(&format!(
                "\n    #[test]\n    fn {t}_gets_its_defaults_on_create_only() {{\n        let host = MockHost::new();\n        let v = run(&host, \"before_create\", {t:?}, json!({{}})).unwrap().unwrap();\n"
            ));
            for (f, d) in &ds {
                let k = lit(&f.key);
                match f.kind.as_str() {
                    "number" => s.push_str(&format!(
                        "        assert_eq!(v.f64({k}), Some({}));\n",
                        num(d.trim().parse::<f64>().unwrap_or_default())
                    )),
                    "bool" if d.as_str() == "true" => s.push_str(&format!("        assert!(v.bool({k}));\n")),
                    "bool" => {
                        s.push_str(&format!("        assert!(v.get({k}).is_some() && !v.bool({k}));\n"))
                    }
                    _ => s.push_str(&format!("        assert_eq!(v.str({k}), {});\n", lit(d))),
                }
            }
            s.push_str(&format!(
                "        let v = run(&host, \"before_update\", {t:?}, json!({{}})).unwrap().unwrap();\n"
            ));
            for (f, _) in &ds {
                let k = lit(&f.key);
                match f.kind.as_str() {
                    "number" => s.push_str(&format!("        assert_eq!(v.f64({k}), None);\n")),
                    "bool" => s.push_str(&format!("        assert!(v.get({k}).is_none());\n")),
                    _ => s.push_str(&format!("        assert!(v.str({k}).is_empty());\n")),
                }
            }
            s.push_str("    }\n");
        }
        for f in ranges(e) {
            let k = lit(&f.key);
            s.push_str(&format!(
                "\n    #[test]\n    fn {t}_{}_stays_in_its_range() {{\n        let host = MockHost::new();\n        assert!(run(&host, \"before_create\", {t:?}, json!({{ {k}: {} }})).is_ok());\n",
                f.key,
                num(match (f.min, f.max) {
                    (Some(a), Some(b)) => (a + b) / 2.0,
                    (Some(a), None) => a,
                    (None, Some(b)) => b,
                    (None, None) => 0.0,
                })
            ));
            if let Some(a) = f.min {
                s.push_str(&format!(
                    "        assert!(run(&host, \"before_create\", {t:?}, json!({{ {k}: {} }})).is_err());\n",
                    num(a - 1.0)
                ));
            }
            if let Some(b) = f.max {
                s.push_str(&format!(
                    "        assert!(run(&host, \"before_update\", {t:?}, json!({{ {k}: {} }})).is_err());\n",
                    num(b + 1.0)
                ));
            }
            s.push_str(&format!(
                "        assert!(run(&host, \"before_create\", {t:?}, json!({{}})).is_ok(), \"no value: nothing to check\");\n    }}\n"
            ));
        }
        if !guards(m, t).is_empty() {
            s.push_str(&format!(
                "\n    #[test]\n    fn {t}_is_not_deleted_while_it_is_used() {{\n        let used = MockHost::new().on(\"db.query\", |_| Ok(json!([{{ \"n\": 2 }}])));\n        assert!(run(&used, \"after_delete\", {t:?}, json!({{}})).is_err());\n        let free = MockHost::new().on(\"db.query\", |_| Ok(json!([{{ \"n\": 0 }}])));\n        assert!(run(&free, \"after_delete\", {t:?}, json!({{}})).is_ok());\n    }}\n"
            ));
        }
    }
    s.push_str("}\n");
    s
}

/// The text of `src/generated.rs`.
pub fn generated_rs(m: &Model) -> String {
    let mut s = String::from(
        "// GENERATED by `mosaikit-plugin gen` from plugin.model.toml. Do not edit: change the model and run `gen` again.\n// Your rules go in custom.rs; your commands in the list of lib.rs.\n\nuse mosaikit_plugin_sdk::prelude::*;\n\nuse crate::custom;\n\n",
    );
    for e in &m.entities {
        s.push_str(&hook_fn(m, e));
        s.push('\n');
    }
    s.push_str("/// Registers the hooks of the model, and the commands of lib.rs next to them.\nmacro_rules! plugin_with {\n    ($( commands: { $( $ck:literal => $cf:path ),* $(,)? } )? $(,)?) => {\n        mosaikit_plugin_sdk::plugin! {\n            hooks: {\n");
    for e in &m.entities {
        for h in ["before_create", "before_update", "after_delete"] {
            s.push_str(&format!("                \"{t}.{h}\" => crate::generated::{t}_hook,\n", t = e.name));
        }
    }
    s.push_str("            },\n            commands: { $( $( $ck => $cf ),* )? },\n        }\n    };\n}\npub(crate) use plugin_with;\n\n");
    s.push_str(&tests(m));
    s
}

/// `plugin.toml` with `[permissions] hooks` naming every entity (the host runs the logic only for the resources listed
/// there). The line is the only thing of the manifest outside the generated block that `gen` writes.
pub fn set_hooks(manifest: &str, names: &[String]) -> String {
    let list = format!("hooks = [{}]", names.iter().map(|n| lit(n)).collect::<Vec<_>>().join(", "));
    let mut out = Vec::new();
    let (mut in_permissions, mut done, mut skipping) = (false, false, false);
    for line in manifest.lines() {
        if skipping {
            // the rest of a list written over several lines
            if line.contains(']') {
                skipping = false;
            }
            continue;
        }
        let t = line.trim_start();
        if t.starts_with('[') {
            if in_permissions && !done {
                out.push(list.clone());
                done = true;
            }
            in_permissions = t.trim_end().starts_with("[permissions]");
            out.push(line.to_string());
            continue;
        }
        if in_permissions && !done && t.starts_with("hooks") && t[5..].trim_start().starts_with('=') {
            out.push(list.clone());
            done = true;
            skipping = !line.contains(']');
            continue;
        }
        out.push(line.to_string());
    }
    if !done {
        if in_permissions {
            out.push(list);
        } else {
            out.push(String::new());
            out.push("[permissions]".into());
            out.push(list);
        }
    }
    out.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> Model {
        Model::parse(
            r#"
logic = true
[[entity]]
name = "project"
[[entity.field]]
key = "name"
kind = "text"
[[entity.field]]
key = "status"
kind = "choice"
options = ["draft", "active"]
default = "draft"

[[entity]]
name = "task"
[[entity.field]]
key = "title"
kind = "text"
[[entity.field]]
key = "project"
kind = "ref"
to = "project"
on_delete = "restrict"
[[entity.field]]
key = "points"
kind = "number"
min = 1
max = 13
default = "3"
[[entity.field]]
key = "urgent"
kind = "bool"
default = "false"
"#,
        )
        .unwrap()
    }

    #[test]
    fn every_entity_gets_its_hooks_and_the_rules_the_model_states() {
        let g = generated_rs(&model());
        for h in ["project.before_create", "project.after_delete", "task.before_update"] {
            assert!(g.contains(&format!("\"{h}\" => crate::generated::")), "{h}");
        }
        assert!(g.contains("v.set(\"status\", \"draft\")") && g.contains("v.set(\"points\", 3.0)"));
        assert!(g.contains("x < 1.0") && g.contains("x > 13.0"));
        // the guard sits in the hook of the target, and counts the items that point at it
        let project = &g[g.find("pub fn project_hook").unwrap()..g.find("pub fn task_hook").unwrap()];
        assert!(project.contains("from task where project = $1"), "{project}");
        assert!(!g[g.find("pub fn task_hook").unwrap()..]
            .split("macro_rules!")
            .next()
            .unwrap()
            .contains("count(*)"));
        assert!(
            g.contains("fn project_is_not_deleted_while_it_is_used") && !g.contains("fn task_is_not_deleted")
        );
    }

    #[test]
    fn the_hooks_line_is_set_in_every_shape_of_manifest() {
        let names = ["a".to_string(), "b".to_string()];
        let want = "hooks = [\"a\", \"b\"]";
        let one = set_hooks("name = \"x\"\n[permissions]\nhooks = [\"x\"]\nfiles = false\n", &names);
        assert!(one.contains(want) && !one.contains("[\"x\"]") && one.contains("files = false"), "{one}");
        let many = set_hooks("[permissions]\nhooks = [\n  \"x\",\n  \"y\",\n]\nfiles = false\n", &names);
        assert!(many.contains(want) && !many.contains("\"y\"") && many.contains("files = false"), "{many}");
        let none = set_hooks("[permissions]\nfiles = false\n[[kpi]]\nview = \"v\"\n", &names);
        assert!(none.find(want).unwrap() < none.find("[[kpi]]").unwrap(), "{none}");
        let at_end = set_hooks("[permissions]\nfiles = false\n", &names);
        assert!(at_end.contains(want));
        let no_table = set_hooks("name = \"x\"\n", &names);
        assert!(no_table.contains("[permissions]\nhooks = [\"a\", \"b\"]"), "{no_table}");
        assert_eq!(set_hooks(&one, &names), one, "stable");
    }
}
