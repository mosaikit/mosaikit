//! `wizard`: the questions that make a `plugin.model.toml`.
//!
//! The wizard only asks and builds a [`Model`]; making the folder is `generate::new_from_model`, the same call `new --model`
//! makes. It reads from any reader, so a script can answer it (`mosaikit-plugin wizard < answers.txt`) and the tests do.

use std::io::{BufRead, Write};

use anyhow::{bail, Result};

use crate::model::{humanize, Entity, Field, Model, KINDS, VIEWS};

/// What the wizard learned.
#[derive(Debug)]
pub struct Answers {
    pub name: String,
    pub id: Option<String>,
    pub model: Model,
}

struct Io<'a> {
    input: &'a mut dyn BufRead,
    out: &'a mut dyn Write,
}

impl Io<'_> {
    /// One answer; an empty one is the default. The end of the input is an error: a script that is too short must fail, not guess.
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

/// Asks everything. `name` skips the first question.
pub fn run(input: &mut dyn BufRead, out: &mut dyn Write, name: Option<&str>) -> Result<Answers> {
    let mut io = Io { input, out };
    io.say("Mosaikit plugin wizard: a plugin with its entities, relations, views and KPIs. Empty answer = the default in brackets.\n")?;
    let name = loop {
        let n = match name {
            Some(n) => n.to_string(),
            None => io.ask("Name of the plugin (lower case, digits, '-')", "")?,
        };
        if !n.is_empty() && mosaikit_mskp::is_identifier(&n.replace('-', "_")) && !n.contains('_') {
            break n;
        }
        if name.is_some() {
            bail!("invalid name '{n}': lower case, digits and '-' (e.g. road-registry)");
        }
        io.say("  not a valid name: lower case letters, digits and '-', starting with a letter")?;
    };
    let id = io.ask("Id of the plugin", &format!("com.example.{name}"))?;
    let langs =
        io.ask("Languages besides English (codes of the language plugins, separated by commas)", "it")?;
    io.say("
Logic: Rust code (WASM) that trims the texts and applies rules of the fields (default, min, max, a guard on delete).")?;
    let logic = loop {
        let a = io.ask("Generate the logic? (yes/no)", "no")?;
        match a.to_lowercase().as_str() {
            "yes" | "y" | "si" | "sì" => break true,
            "no" | "n" => break false,
            _ => io.say("  yes or no")?,
        }
    };
    let mut model = Model { languages: list(&langs), logic, entities: Vec::new() };

    io.say("\nThe entities: what the plugin keeps (a project, a task, a contact...). Every item can be shared, found and put in the trash.")?;
    loop {
        let ask = if model.entities.is_empty() {
            "Name of the first entity (lower case, '_')"
        } else {
            "Name of another entity (empty to finish)"
        };
        let n = io.ask(ask, "")?;
        if n.is_empty() {
            if model.entities.is_empty() {
                io.say("  at least one entity")?;
                continue;
            }
            break;
        }
        if !mosaikit_mskp::is_identifier(&n) {
            io.say("  not a valid name: lower case letters, digits and '_', starting with a letter")?;
            continue;
        }
        if model.entity(&n).is_some() {
            io.say("  that entity exists")?;
            continue;
        }
        let mut e = Entity::new(&n, Vec::new());
        let label = io.ask("  Label shown to people", &humanize(&n))?;
        if label != humanize(&n) {
            e.label = Some(label);
        }
        io.say(&format!(
            "  Fields, one per line as key:kind[:arg] (kinds {}; `!` after the kind = required).",
            KINDS.join(", ")
        ))?;
        io.say("  e.g.  title:text!   status:choice:todo|doing|done   due:date   project:ref:project   (empty line to finish)")?;
        if logic {
            io.say("  Rules after `;`:  qty:number;min=0;max=100   status:choice:a|b;default=a   project:ref:project;on_delete=restrict")?;
        }
        loop {
            let spec = io.ask("  Field", "")?;
            if spec.is_empty() {
                if e.fields.iter().any(|f| f.kind == "text") {
                    break;
                }
                io.say("  at least one text field, it names the items")?;
                continue;
            }
            let f = match Field::parse(&spec) {
                Ok(f) => f,
                Err(err) => {
                    io.say(&format!("  {err}"))?;
                    continue;
                }
            };
            if !logic && (f.default.is_some() || f.min.is_some() || f.max.is_some() || f.on_delete.is_some())
            {
                io.say(
                    "  rules need the logic: answer yes to `Generate the logic?` (or leave the rule out)",
                )?;
                continue;
            }
            if !mosaikit_mskp::is_identifier(&f.key) || e.field(&f.key).is_some() {
                io.say("  the key is lower case letters, digits and '_', and not used by another field")?;
                continue;
            }
            if f.kind == "ref" {
                let to = f.to.clone().unwrap_or_default();
                if to != n && model.entity(&to).is_none() {
                    io.say(&format!(
                        "  '{to}' is not defined yet: define that entity first (or point at this one)"
                    ))?;
                    continue;
                }
            }
            e.fields.push(f);
        }
        let views = io.ask(&format!("  Views of the items ({})", VIEWS.join(", ")), "list")?;
        let views = list(&views);
        let has_choice = e.fields.iter().any(|f| f.kind == "choice");
        let has_date = e.fields.iter().any(|f| f.kind == "date");
        e.views = views
            .into_iter()
            .filter(|v| {
                VIEWS.contains(&v.as_str()) && (v != "board" || has_choice) && (v != "calendar" || has_date)
            })
            .collect();
        if e.views.is_empty() {
            e.views.push("list".into());
        }
        if e.views.iter().any(|v| v == "board") {
            let first = e.board_key().unwrap_or_default().to_string();
            let b = io.ask("  Choice field of the board columns", &first)?;
            if e.field(&b).is_some_and(|f| f.kind == "choice") && b != first {
                e.board_field = Some(b);
            }
        }
        let dates: Vec<String> =
            e.fields.iter().filter(|f| f.kind == "date").map(|f| f.key.clone()).collect();
        if e.views.iter().any(|v| v == "calendar") && dates.len() > 1 {
            let first = e.calendar_key().unwrap_or_default().to_string();
            let d = io.ask(&format!("  Date field of the calendar ({})", dates.join(", ")), &first)?;
            if dates.contains(&d) && d != first {
                e.calendar_field = Some(d);
            }
        }
        model.entities.push(e);
    }
    model.validate()?;
    io.say(&format!(
        "\n{} entit{}: {}",
        model.entities.len(),
        if model.entities.len() == 1 { "y" } else { "ies" },
        model.entities.iter().map(|e| e.name.as_str()).collect::<Vec<_>>().join(", ")
    ))?;
    let default_id = format!("com.example.{name}");
    Ok(Answers { name, id: (id != default_id).then_some(id), model })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(script: &str) -> Result<Answers> {
        let mut out = Vec::new();
        run(&mut script.as_bytes(), &mut out, None)
    }

    #[test]
    fn a_script_of_answers_makes_a_model() {
        let a = answer(
            "road-registry\n\nit, es\n\nproject\nProjects\nname:text!\nstatus:choice:draft|active\n\nlist,board\n\ntask\n\ntitle:text!\nproject:ref:project\ndue:date\n\ncards\n\n",
        )
        .unwrap();
        assert_eq!(a.name, "road-registry");
        assert_eq!(a.id, None, "the default id is not stored");
        assert_eq!(a.model.languages, ["it", "es"]);
        let p = a.model.entity("project").unwrap();
        assert_eq!(
            (p.label.as_deref(), p.views.as_slice(), p.board_key()),
            (Some("Projects"), &["list".to_string(), "board".to_string()][..], Some("status"))
        );
        let t = a.model.entity("task").unwrap();
        assert_eq!(t.fields.len(), 3);
        assert_eq!(t.fields[1].to.as_deref(), Some("project"));
        assert_eq!(t.views, ["cards"]);
    }

    #[test]
    fn a_wrong_answer_is_asked_again() {
        // bad name, then good; a field that is not valid, a relation to nothing, no text field yet, then good
        let a = answer("Bad Name\ngood\n\n\n\nitem\n\nnope\nx:ref:ghost\n\ntitle:text\n\n\n\n").unwrap();
        assert_eq!(a.name, "good");
        assert_eq!(a.model.entities[0].fields.len(), 1);
    }

    #[test]
    fn a_board_needs_a_choice_and_a_short_script_fails() {
        let a = answer("x\n\n\n\nitem\n\ntitle:text\n\nboard\n\n\n").unwrap();
        assert_eq!(a.model.entities[0].views, ["list"], "no choice field, no board");
        let err = answer("x\n\n\n\nitem\n\ntitle:text\n").unwrap_err().to_string();
        assert!(err.contains("answers ended"), "{err}");
    }

    #[test]
    fn a_name_given_on_the_command_line_is_checked_not_asked() {
        let mut out = Vec::new();
        assert!(run(&mut "".as_bytes(), &mut out, Some("Bad_Name")).is_err());
    }
}
