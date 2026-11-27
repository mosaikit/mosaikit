//! `wizard`: the questions of a new product.
//!
//! It only asks and builds a name and a [`Spec`]; the folder is made by `scaffold::new_product_with`, the same call `new`
//! makes with its flags. It reads from any reader, so a script can answer it (`mosaikit-product wizard < answers.txt`).

use std::io::{BufRead, Write};

use anyhow::{bail, Result};

use crate::catalog;
use crate::scaffold::Spec;

/// What the wizard learned.
#[derive(Debug)]
pub struct Answers {
    pub name: String,
    pub spec: Spec,
}

struct Io<'a> {
    input: &'a mut dyn BufRead,
    out: &'a mut dyn Write,
}

impl Io<'_> {
    /// One answer; an empty one is the default. The end of the input is an error, so a short script fails instead of guessing.
    fn ask(&mut self, question: &str, default: &str) -> Result<String> {
        if default.is_empty() {
            write!(self.out, "{question}: ")?;
        } else {
            write!(self.out, "{question} [{default}]: ")?;
        }
        self.out.flush()?;
        let mut line = String::new();
        if self.input.read_line(&mut line)? == 0 {
            bail!("the answers ended before the wizard did (at: {question})");
        }
        let a = line.trim();
        Ok(if a.is_empty() { default.to_string() } else { a.to_string() })
    }

    fn say(&mut self, text: &str) -> Result<()> {
        writeln!(self.out, "{text}")?;
        Ok(())
    }
}

fn list(s: &str) -> Vec<String> {
    s.split([',', ' ']).map(str::trim).filter(|w| !w.is_empty()).map(str::to_string).collect()
}

/// "none" and an empty text are an empty list.
fn list_or_none(s: &str) -> Vec<String> {
    if s.eq_ignore_ascii_case("none") {
        Vec::new()
    } else {
        list(s)
    }
}

/// Asks everything. `name` skips the first question.
pub fn run(input: &mut dyn BufRead, out: &mut dyn Write, name: Option<&str>) -> Result<Answers> {
    let mut io = Io { input, out };
    io.say("Mosaikit product wizard: the apps, languages, database and first tenant of a product. Empty answer = the default in brackets.\n")?;
    let name = loop {
        let n = match name {
            Some(n) => n.to_string(),
            None => io.ask("Id of the product (lower case, digits, '-')", "")?,
        };
        if !n.is_empty() && n.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
            break n;
        }
        if name.is_some() {
            bail!("invalid name '{n}': lower case letters, digits and '-' (it is the id: file names and Docker image)");
        }
        io.say("  not a valid id: lower case letters, digits and '-'")?;
    };
    let title = crate::scaffold::title_of(&name);
    let mut spec = Spec::default();
    let shown = io.ask("Name shown to people", &title)?;
    if shown != title {
        spec.product_name = Some(shown.clone());
    }
    let d = io.ask("One line that says what it is", &format!("{shown}, built on Mosaikit"))?;
    if d != format!("{shown}, built on Mosaikit") {
        spec.description = Some(d);
    }

    io.say("\nThe official apps, by group of the sidebar. `all`, `none`, or the names you keep.")?;
    let mut kept: Vec<String> = Vec::new();
    for g in catalog::GROUPS {
        loop {
            let a = io.ask(&format!("  {} ({})", g.label, g.apps.join(", ")), "all")?;
            let chosen = if a.eq_ignore_ascii_case("all") {
                g.apps.iter().map(|s| s.to_string()).collect()
            } else {
                list_or_none(&a)
            };
            match chosen.iter().find(|c| !g.apps.contains(&c.as_str())) {
                Some(bad) => {
                    io.say(&format!("  '{bad}' is not in this group; one of: {}", g.apps.join(", ")))?
                }
                None => {
                    kept.extend(chosen);
                    break;
                }
            }
        }
    }
    spec.apps = Some(kept);

    io.say(&format!(
        "\nLanguages: {} are built in, {} come as language plugins (added for you).",
        catalog::BUILT_IN_LANGUAGES.join(", "),
        catalog::LANGUAGE_PACKS.join(", ")
    ))?;
    loop {
        let l = io.ask("  Languages besides English (separated by commas, or none)", "it")?;
        let langs = list_or_none(&l);
        match langs.iter().find(|c| !catalog::is_language(c)) {
            Some(bad) => io.say(&format!("  '{bad}' is not a language of Mosaikit"))?,
            None => {
                spec.languages = langs.into_iter().filter(|c| c != "en").collect();
                break;
            }
        }
    }
    if !spec.languages.is_empty() {
        loop {
            let d = io.ask("  Default language", "en")?;
            if d == "en" || spec.languages.contains(&d) {
                spec.default_language = (d != "en").then_some(d);
                break;
            }
            io.say(&format!("  one of: en, {}", spec.languages.join(", ")))?;
        }
    }

    io.say("\nThe database of the desktop version (the Docker release always has PostgreSQL).")?;
    loop {
        let db = io.ask("  sqlite or postgres", "sqlite")?;
        match db.as_str() {
            "sqlite" => break,
            "postgres" => {
                spec.postgres = true;
                let e =
                    io.ask("  PostgreSQL extensions the product needs (e.g. postgis, or none)", "none")?;
                spec.extensions = list_or_none(&e);
                break;
            }
            _ => io.say("  sqlite or postgres")?,
        }
    }

    let t = io.ask("\nName of the first tenant, created at the first start (empty: none)", "")?;
    if !t.is_empty() {
        spec.tenant_name = Some(t);
        let trial = io.ask("  Trial days (empty: no trial)", "")?;
        spec.trial_days = trial.parse().ok();
        let mail = io.ask("  Email of the first Administrator (empty: asked at the first start)", "")?;
        spec.admin_email = (!mail.is_empty()).then_some(mail);
    }
    spec.validate()?;
    Ok(Answers { name, spec })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(script: &str) -> Result<Answers> {
        let mut out = Vec::new();
        run(&mut script.as_bytes(), &mut out, None)
    }

    #[test]
    fn a_script_of_answers_makes_a_spec() {
        // id, shown name, description, four groups, languages, default, database, extensions, tenant, trial, email
        let a = answer("acme-maps\nAcme Maps\nMaps for Acme\nnotes files\nall\nnone\ncontacts\nit, fr\nfr\npostgres\npostgis\nAcme Corp\n30\nops@acme.example\n").unwrap();
        assert_eq!(a.name, "acme-maps");
        let s = a.spec;
        assert_eq!(s.product_name, None, "the derived name is not stored");
        assert_eq!(s.description.as_deref(), Some("Maps for Acme"));
        assert_eq!(
            s.apps.unwrap(),
            [
                "notes",
                "files",
                "tasks",
                "projects",
                "calendar",
                "dashboard",
                "maps",
                "ai-assistant",
                "contacts"
            ]
        );
        assert_eq!(
            (s.languages.as_slice(), s.default_language.as_deref()),
            (&["it".to_string(), "fr".to_string()][..], Some("fr"))
        );
        assert!(s.postgres && s.extensions == ["postgis"]);
        assert_eq!(
            (s.tenant_name.as_deref(), s.trial_days, s.admin_email.as_deref()),
            (Some("Acme Corp"), Some(30), Some("ops@acme.example"))
        );
    }

    #[test]
    fn the_defaults_make_the_plain_product_with_every_app() {
        let a = answer("plain\n\n\n\n\n\n\n\n\n\n\n").unwrap();
        let s = a.spec;
        assert_eq!(s.apps.as_ref().map(Vec::len), Some(catalog::all_apps().len()));
        assert_eq!(s.languages, ["it"]);
        assert!(!s.postgres && s.tenant_name.is_none());
    }

    #[test]
    fn a_wrong_answer_is_asked_again() {
        // a bad id; an app that is not in the group; a language that does not exist; a default outside the enabled ones;
        // a database that is not one
        let a = answer(
            "Bad Id\nok\n\n\n\
            nope\nnotes\nall\nall\nall\n\
            klingon\nfr\nde\nfr\n\
            oracle\nsqlite\n\n",
        )
        .unwrap();
        assert_eq!(a.name, "ok");
        assert_eq!(a.spec.languages, ["fr"]);
        assert_eq!(a.spec.apps.as_ref().unwrap()[0], "notes");
        assert!(!a.spec.postgres);
    }

    #[test]
    fn a_short_script_fails_and_a_name_on_the_command_line_is_checked() {
        let err = answer("x\n\n").unwrap_err().to_string();
        assert!(err.contains("answers ended"), "{err}");
        let mut out = Vec::new();
        assert!(run(&mut "".as_bytes(), &mut out, Some("Bad Name")).is_err());
    }
}
