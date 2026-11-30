//! `plugin.model.toml`: the entities of a plugin, described once.
//!
//! The model is the source of the data side of a plugin made with `mosaikit-plugin new --model` or `wizard`: `gen`
//! turns it into the `[[resources]]`, KPIs, navigation and translations of `plugin.toml`, the KPI migrations and the
//! generated part of the UI. Everything the model cannot say is written by hand next to it and never touched by `gen`.

use std::collections::BTreeMap;

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

pub const FILE: &str = "plugin.model.toml";

/// Kinds a field may have: the ones of the manifest, and `ref` (a many-to-one relation to another entity).
pub const KINDS: [&str; 6] = ["text", "number", "bool", "date", "choice", "ref"];
/// Views of the items the generated page can offer.
pub const VIEWS: [&str; 4] = ["list", "cards", "board", "calendar"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Model {
    /// languages of the texts besides English (codes of language plugins: `it`, `es`...)
    #[serde(default = "default_languages")]
    pub languages: Vec<String>,
    /// the rules of the fields (`default`, `min`, `max`, `on_delete`) run in Rust logic (WASM) that `gen` writes
    #[serde(default, skip_serializing_if = "is_false")]
    pub logic: bool,
    #[serde(default, rename = "entity")]
    pub entities: Vec<Entity>,
}

fn default_languages() -> Vec<String> {
    vec!["it".into()]
}

impl Default for Model {
    fn default() -> Model {
        Model { languages: default_languages(), logic: false, entities: Vec::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entity {
    /// the resource (and table) name: lower case, digits, `_`
    pub name: String,
    /// name in lists and in the navigation (default: the name with capitals)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// icon of the page in the navigation (only with more than one entity)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// text field that names an item (default: the first text field)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_field: Option<String>,
    /// `date` field the Home of a person lists as due soon
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_field: Option<String>,
    /// `bool` field that says the item is done (it stops being listed as due)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done_field: Option<String>,
    /// how the items can be shown: `list`, `cards`, `board`, `calendar` (default: `list`)
    #[serde(default = "default_views")]
    pub views: Vec<String>,
    /// `choice` field whose options are the columns of the board (default: the first `choice` field)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub board_field: Option<String>,
    /// `date` field whose day places an item in the calendar (default: `due_field`, else the first `date` field)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar_field: Option<String>,
    #[serde(default, rename = "field")]
    pub fields: Vec<Field>,
    /// translations of the texts above, by language
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub i18n: BTreeMap<String, EntityText>,
}

fn default_views() -> Vec<String> {
    vec!["list".into()]
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntityText {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// field key to label
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, String>,
    /// field key to option to label
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub options: BTreeMap<String, BTreeMap<String, String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// `text`, `number`, `bool`, `date`, `choice` or `ref`
    pub kind: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub required: bool,
    /// `text` only: a text area
    #[serde(default, skip_serializing_if = "is_false")]
    pub multiline: bool,
    /// `choice` only
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    /// `ref` only: the entity the field points at (many items to one)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// value of a new item when none is given (text and choice: the text; number; bool: `true` or `false`); needs `logic`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    /// `number` only: the smallest and the largest value; needs `logic`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    /// `ref` only: `restrict` refuses to delete an item while an item the person can see points at it; needs `logic`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_delete: Option<String>,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// `snake_case` to `Snake case`.
pub fn humanize(s: &str) -> String {
    let mut c = s.replace('_', " ");
    if let Some(first) = c.chars().next() {
        c = first.to_uppercase().collect::<String>() + &c[first.len_utf8()..];
    }
    c
}

impl Field {
    pub fn label(&self) -> String {
        self.label.clone().unwrap_or_else(|| humanize(&self.key))
    }

    /// `key:kind[:arg]`, the form of the command line and of the wizard: `title:text!` (`!` required, `+` text area),
    /// `status:choice:draft|active|closed`, `project:ref:project`, `due:date`.
    ///
    /// Rules follow after `;` as `name=value` (they need `logic = true`): `qty:number;min=0;max=100`,
    /// `status:choice:open|closed;default=open`, `project:ref:project;on_delete=restrict`.
    pub fn parse(spec: &str) -> Result<Field> {
        let (spec, rules) = match spec.split_once(';') {
            Some((s, r)) => (s, Some(r)),
            None => (spec, None),
        };
        let mut f = Field::parse_plain(spec)?;
        for rule in rules.into_iter().flat_map(|r| r.split(';')).map(str::trim).filter(|r| !r.is_empty()) {
            let (name, value) = rule
                .split_once('=')
                .with_context(|| format!("field '{spec}': the rule '{rule}' is written name=value"))?;
            let value = value.trim();
            let number = || {
                value
                    .parse::<f64>()
                    .with_context(|| format!("field '{spec}': {name} is a number, not '{value}'"))
            };
            match name.trim() {
                "default" => f.default = Some(value.to_string()),
                "min" => f.min = Some(number()?),
                "max" => f.max = Some(number()?),
                "on_delete" => f.on_delete = Some(value.to_string()),
                other => bail!("field '{spec}': unknown rule '{other}' (default, min, max, on_delete)"),
            }
        }
        Ok(f)
    }

    fn parse_plain(spec: &str) -> Result<Field> {
        let mut parts = spec.splitn(3, ':');
        let key = parts.next().unwrap_or_default().trim();
        let kind_raw = parts
            .next()
            .with_context(|| format!("field '{spec}': write key:kind (kinds: {})", KINDS.join(", ")))?;
        let arg = parts.next().map(str::trim).filter(|a| !a.is_empty());
        let (mut kind, mut required, mut multiline) = (kind_raw.trim(), false, false);
        while let Some(k) = kind.strip_suffix(['!', '+']) {
            if kind.ends_with('!') {
                required = true;
            } else {
                multiline = true;
            }
            kind = k;
        }
        let mut f = Field {
            key: key.to_string(),
            label: None,
            kind: kind.to_string(),
            required,
            multiline,
            options: Vec::new(),
            to: None,
            default: None,
            min: None,
            max: None,
            on_delete: None,
        };
        match (kind, arg) {
            ("choice", Some(a)) => f.options = a.split('|').map(|o| o.trim().to_string()).collect(),
            ("ref", Some(a)) => f.to = Some(a.to_string()),
            ("choice", None) => bail!("field '{spec}': a choice needs its options, key:choice:one|two|three"),
            ("ref", None) => bail!("field '{spec}': a relation needs its entity, key:ref:entity"),
            (_, Some(_)) => bail!("field '{spec}': only choice and ref take a third part"),
            _ => {}
        }
        Ok(f)
    }
}

impl Entity {
    pub fn new(name: &str, fields: Vec<Field>) -> Entity {
        Entity {
            name: name.to_string(),
            label: None,
            icon: None,
            title_field: None,
            due_field: None,
            done_field: None,
            views: default_views(),
            board_field: None,
            calendar_field: None,
            fields,
            i18n: BTreeMap::new(),
        }
    }

    pub fn label(&self) -> String {
        self.label.clone().unwrap_or_else(|| humanize(&self.name))
    }

    pub fn field(&self, key: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.key == key)
    }

    /// The field that names an item: the declared one, else the first text field.
    pub fn title_key(&self) -> Option<&str> {
        self.title_field
            .as_deref()
            .or_else(|| self.fields.iter().find(|f| f.kind == "text").map(|f| f.key.as_str()))
    }

    /// The choice field of the board: the declared one, else the first choice field.
    pub fn board_key(&self) -> Option<&str> {
        self.board_field
            .as_deref()
            .or_else(|| self.fields.iter().find(|f| f.kind == "choice").map(|f| f.key.as_str()))
    }

    /// The date field of the calendar: the declared one, else the due date, else the first date field.
    pub fn calendar_key(&self) -> Option<&str> {
        self.calendar_field
            .as_deref()
            .or(self.due_field.as_deref())
            .or_else(|| self.fields.iter().find(|f| f.kind == "date").map(|f| f.key.as_str()))
    }

    /// The choice field a KPI counts by: the one of the board, else the first.
    pub fn kpi_key(&self) -> Option<&str> {
        self.board_key()
    }
}

impl Model {
    pub fn parse(text: &str) -> Result<Model> {
        let m: Model = toml::from_str(text).context("plugin.model.toml")?;
        m.validate()?;
        Ok(m)
    }

    pub fn load(dir: &std::path::Path) -> Result<Model> {
        let p = dir.join(FILE);
        let text = std::fs::read_to_string(&p).with_context(|| {
            format!("{} (a plugin made with `new --model` or `wizard` has it)", p.display())
        })?;
        Model::parse(&text).with_context(|| p.display().to_string())
    }

    pub fn to_toml(&self) -> Result<String> {
        Ok(format!(
            "# The entities of this plugin. `mosaikit-plugin gen` turns them into the manifest, the KPI migrations and the\n# generated part of the UI (never edit what `gen` writes). `add entity` and `add field` edit this file; so can you.\n\n{}",
            toml::to_string(self)?
        ))
    }

    pub fn entity(&self, name: &str) -> Option<&Entity> {
        self.entities.iter().find(|e| e.name == name)
    }

    /// Languages with a table of translations: the ones of the model, without English and without repeats.
    pub fn langs(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for l in &self.languages {
            if l != "en" && !v.contains(l) {
                v.push(l.clone());
            }
        }
        v
    }

    pub fn validate(&self) -> Result<()> {
        if self.entities.is_empty() {
            bail!(
                "the model has no entity: add one with `[[entity]]` or `mosaikit-plugin add entity <name>`"
            );
        }
        for l in &self.languages {
            if !(2..=3).contains(&l.len()) || !l.bytes().all(|b| b.is_ascii_lowercase()) {
                bail!(
                    "language '{l}': two or three lower case letters (a language plugin code: it, es, fr...)"
                );
            }
        }
        let mut seen: Vec<&str> = Vec::new();
        for e in &self.entities {
            let n = e.name.as_str();
            if !mosaikit_mskp::is_identifier(n) {
                bail!("entity '{n}': lower case letters, digits and '_', starting with a letter, 48 characters at most");
            }
            if seen.contains(&n) {
                bail!("entity '{n}' is declared twice");
            }
            seen.push(n);
            self.validate_entity(e).with_context(|| format!("entity '{n}'"))?;
        }
        Ok(())
    }

    fn validate_entity(&self, e: &Entity) -> Result<()> {
        if e.fields.is_empty() {
            bail!("it has no field");
        }
        let mut keys: Vec<&str> = Vec::new();
        for f in &e.fields {
            let k = f.key.as_str();
            if !mosaikit_mskp::is_identifier(k) {
                bail!("field '{k}': lower case letters, digits and '_', starting with a letter");
            }
            if matches!(
                k,
                "id" | "resource_id" | "tenant_id" | "owner_id" | "parent_id" | "created_at" | "updated_at"
            ) {
                bail!("field '{k}': the name is used by the platform");
            }
            if keys.contains(&k) {
                bail!("field '{k}' is declared twice");
            }
            keys.push(k);
            if !KINDS.contains(&f.kind.as_str()) {
                bail!("field '{k}': unknown kind '{}' (one of {})", f.kind, KINDS.join(", "));
            }
            if f.kind == "choice" {
                if f.options.is_empty() || f.options.iter().any(|o| o.is_empty()) {
                    bail!("field '{k}': a choice needs options, none of them empty");
                }
                let mut o = f.options.clone();
                o.sort();
                o.dedup();
                if o.len() != f.options.len() {
                    bail!("field '{k}': an option is repeated");
                }
            } else if !f.options.is_empty() {
                bail!("field '{k}': only a choice has options");
            }
            if f.kind == "ref" {
                match f.to.as_deref() {
                    Some(t) if self.entity(t).is_some() => {}
                    Some(t) => bail!("field '{k}': the entity '{t}' it points at is not in the model"),
                    None => bail!("field '{k}': a relation needs `to`, the entity it points at"),
                }
            } else if f.to.is_some() {
                bail!("field '{k}': only a relation has `to`");
            }
            if f.multiline && f.kind != "text" {
                bail!("field '{k}': only a text can be multiline");
            }
            self.validate_rules(f)?;
        }
        if e.title_key().is_none() {
            bail!("it has no text field to name an item (add one, or set title_field)");
        }
        let typed = |key: &Option<String>, kind: &str, what: &str| -> Result<()> {
            if let Some(k) = key {
                match e.field(k) {
                    Some(f) if f.kind == kind => {}
                    Some(_) => bail!("{what} '{k}' must be a {kind} field"),
                    None => bail!("{what} '{k}' is not a field of the entity"),
                }
            }
            Ok(())
        };
        typed(&e.title_field, "text", "title_field")?;
        typed(&e.due_field, "date", "due_field")?;
        typed(&e.done_field, "bool", "done_field")?;
        typed(&e.board_field, "choice", "board_field")?;
        typed(&e.calendar_field, "date", "calendar_field")?;
        if e.views.is_empty() {
            bail!("views is empty: at least `list`");
        }
        for v in &e.views {
            if !VIEWS.contains(&v.as_str()) {
                bail!("unknown view '{v}' (one of {})", VIEWS.join(", "));
            }
        }
        if e.views.iter().any(|v| v == "board") && e.board_key().is_none() {
            bail!("the board needs a choice field for its columns");
        }
        if e.views.iter().any(|v| v == "calendar") && e.calendar_key().is_none() {
            bail!("the calendar needs a date field to place the items on their day");
        }
        for (lang, t) in &e.i18n {
            if !self.langs().contains(lang) {
                bail!("translations in '{lang}', a language the model does not list in `languages`");
            }
            for k in t.fields.keys() {
                if e.field(k).is_none() {
                    bail!("translation '{lang}': '{k}' is not a field");
                }
            }
            for (k, opts) in &t.options {
                let Some(f) = e.field(k).filter(|f| f.kind == "choice") else {
                    bail!("translation '{lang}': '{k}' is not a choice field");
                };
                for o in opts.keys() {
                    if !f.options.contains(o) {
                        bail!("translation '{lang}': '{o}' is not an option of '{k}'");
                    }
                }
            }
        }
        Ok(())
    }

    /// The rules of a field (they need `logic = true`).
    fn validate_rules(&self, f: &Field) -> Result<()> {
        let k = f.key.as_str();
        if (f.default.is_some() || f.min.is_some() || f.max.is_some() || f.on_delete.is_some()) && !self.logic
        {
            bail!("field '{k}': `default`, `min`, `max` and `on_delete` are rules of the logic: set `logic = true` in the model");
        }
        if let Some(d) = &f.default {
            match f.kind.as_str() {
                "text" => {}
                "choice" if f.options.contains(d) => {}
                "choice" => bail!("field '{k}': the default '{d}' is not one of the options"),
                "number" if d.trim().parse::<f64>().is_ok_and(f64::is_finite) => {}
                "number" => bail!("field '{k}': the default '{d}' is not a number"),
                "bool" if d == "true" || d == "false" => {}
                "bool" => bail!("field '{k}': the default of a bool is `true` or `false`"),
                _ => bail!("field '{k}': a {} has no default", f.kind),
            }
        }
        if f.min.is_some() || f.max.is_some() {
            if f.kind != "number" {
                bail!("field '{k}': only a number has `min` and `max`");
            }
            if f.min.is_some_and(|m| !m.is_finite()) || f.max.is_some_and(|m| !m.is_finite()) {
                bail!("field '{k}': `min` and `max` are finite numbers");
            }
            if let (Some(a), Some(b)) = (f.min, f.max) {
                if a > b {
                    bail!("field '{k}': `min` is above `max`");
                }
            }
        }
        match f.on_delete.as_deref() {
            None => {}
            Some("restrict") if f.kind == "ref" => {}
            Some("restrict") => bail!("field '{k}': only a relation has `on_delete`"),
            Some(o) => bail!("field '{k}': `on_delete` is `restrict` (not '{o}')"),
        }
        Ok(())
    }

    /// `add entity`: a new entity with its fields.
    pub fn add_entity(&mut self, name: &str, specs: &[String]) -> Result<()> {
        if self.entity(name).is_some() {
            bail!("the entity '{name}' already exists");
        }
        let fields = specs.iter().map(|s| Field::parse(s)).collect::<Result<Vec<_>>>()?;
        let mut next = self.clone();
        next.entities.push(Entity::new(name, fields));
        next.validate()?;
        *self = next;
        Ok(())
    }

    /// `add field`: one more field of an entity. Never removes or changes one: a column already in a database stays.
    pub fn add_field(&mut self, entity: &str, spec: &str) -> Result<()> {
        let f = Field::parse(spec)?;
        let mut next = self.clone();
        let e = next
            .entities
            .iter_mut()
            .find(|e| e.name == entity)
            .with_context(|| format!("no entity '{entity}' in the model"))?;
        if e.field(&f.key).is_some() {
            bail!("the entity '{entity}' already has a field '{}'", f.key);
        }
        e.fields.push(f);
        next.validate()?;
        *self = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> Model {
        Model::parse(
            r#"
languages = ["it"]
[[entity]]
name = "project"
views = ["list", "board"]
[[entity.field]]
key = "name"
kind = "text"
required = true
[[entity.field]]
key = "status"
kind = "choice"
options = ["draft", "active"]

[[entity]]
name = "task"
[[entity.field]]
key = "title"
kind = "text"
[[entity.field]]
key = "project"
kind = "ref"
to = "project"
"#,
        )
        .unwrap()
    }

    #[test]
    fn field_specs_read_the_command_line_form() {
        let f = Field::parse("title:text!").unwrap();
        assert!(f.required && f.kind == "text" && !f.multiline);
        let f = Field::parse("notes:text+").unwrap();
        assert!(f.multiline && !f.required);
        let f = Field::parse("status:choice:draft| active |closed").unwrap();
        assert_eq!(f.options, ["draft", "active", "closed"]);
        assert_eq!(Field::parse("p:ref:project").unwrap().to.as_deref(), Some("project"));
        assert!(Field::parse("status:choice").is_err());
        assert!(Field::parse("p:ref").is_err());
        assert!(Field::parse("n:number:3").is_err());
        assert!(Field::parse("justakey").is_err());
    }

    #[test]
    fn defaults_come_from_the_fields() {
        let m = model();
        let p = m.entity("project").unwrap();
        assert_eq!(p.title_key(), Some("name"));
        assert_eq!(p.board_key(), Some("status"));
        assert_eq!(p.label(), "Project");
        assert_eq!(Field::parse("due_date:date").unwrap().label(), "Due date");
    }

    #[test]
    fn a_wrong_model_says_what_is_wrong() {
        let bad = |t: &str| {
            Model::parse(t).unwrap_err().to_string() + &format!("{:#}", Model::parse(t).unwrap_err())
        };
        let one = |extra: &str, field: &str| {
            format!(
                "[[entity]]\nname = \"a\"\n{extra}\n[[entity.field]]\nkey = \"t\"\nkind = \"text\"\n{field}"
            )
        };
        assert!(bad("").contains("no entity"));
        assert!(bad(&one("", "[[entity.field]]\nkey = \"t\"\nkind = \"text\"")).contains("declared twice"));
        assert!(bad(&one("", "[[entity.field]]\nkey = \"r\"\nkind = \"ref\"\nto = \"nope\""))
            .contains("not in the model"));
        assert!(bad(&one("", "[[entity.field]]\nkey = \"c\"\nkind = \"choice\"")).contains("needs options"));
        assert!(bad(&one("views = [\"board\"]", "")).contains("board needs a choice"));
        assert!(bad(&one("views = [\"map\"]", "")).contains("unknown view"));
        assert!(bad(&one("views = [\"calendar\"]", "")).contains("calendar needs a date"));
        assert!(bad(&one("calendar_field = \"t\"", "")).contains("must be a date"));
        assert!(bad(&one("due_field = \"t\"", "")).contains("must be a date"));
        assert!(bad(&one("", "[[entity.field]]\nkey = \"tenant_id\"\nkind = \"text\""))
            .contains("used by the platform"));
        assert!(bad("[[entity]]\nname = \"Bad-Name\"\n[[entity.field]]\nkey=\"t\"\nkind=\"text\"")
            .contains("lower case"));
        assert!(bad(
            "languages = [\"italian\"]\n[[entity]]\nname=\"a\"\n[[entity.field]]\nkey=\"t\"\nkind=\"text\""
        )
        .contains("language"));
        assert!(bad("[[entity]]\nname=\"a\"\n[[entity.field]]\nkey=\"n\"\nkind=\"number\"")
            .contains("no text field"));
        assert!(bad(&one("", "").replace("[[entity]]", "unknown = 1\n[[entity]]")).contains("unknown"));
    }

    #[test]
    fn add_never_removes_and_checks_the_result() {
        let mut m = model();
        m.add_field("task", "due:date").unwrap();
        assert!(m.add_field("task", "due:date").is_err(), "no second field with the same key");
        assert!(m.add_field("nope", "x:text").is_err());
        assert!(m.add_field("task", "other:ref:ghost").is_err());
        assert_eq!(m.entity("task").unwrap().fields.len(), 3, "a failed add leaves the model as it was");
        m.add_entity("note", &["title:text!".to_string(), "task:ref:task".to_string()]).unwrap();
        assert!(m.add_entity("note", &[]).is_err());
        let again = Model::parse(&m.to_toml().unwrap()).unwrap();
        assert_eq!(again, m, "the model survives a trip through its own file");
    }
}
