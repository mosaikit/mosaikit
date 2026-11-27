# Generators: a plugin or a product from a few answers

Two tools make a working folder from a description instead of from an empty template. Both write what you would
write by hand, and both leave what you write alone when they run again.

| Tool | Command | You describe | You get |
|---|---|---|---|
| `mosaikit-plugin` | `wizard`, `new --model`, `gen`, `add` | entities, fields, relations, views, languages | a plugin whose data, pages, KPIs and translations are ready |
| `mosaikit-product` | `wizard`, `new --apps ...` | apps, languages, database, first tenant | a product folder with its `distribution.toml` filled in |

## A plugin from a model

### The model

`plugin.model.toml` is the one place where the entities of a plugin are described.

```toml
languages = ["it"]                 # texts besides English (codes of language plugins)

[[entity]]
name = "project"                   # the resource and table name: lower case, digits, _
label = "Projects"
views = ["list", "board"]          # list (default: the plain table), cards, board
board_field = "status"             # the choice field whose options are the board columns
[entity.i18n.it]                   # translations; what is missing falls back to English
label = "Progetti"
fields = { name = "Nome", status = "Stato" }
options.status = { draft = "bozza", active = "attivo" }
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
due_field = "due"                  # the Home of a person lists what is due soon
done_field = "done"
[[entity.field]]
key = "title"
kind = "text"
[[entity.field]]
key = "project"
kind = "ref"                       # a relation: many tasks to one project
to = "project"
[[entity.field]]
key = "due"
kind = "date"
[[entity.field]]
key = "done"
kind = "bool"
```

Field kinds are the ones of the manifest (`text`, `number`, `bool`, `date`, `choice`) and `ref`. A relation is stored as
the id of the row it points at; the generated page shows the **title** of that row on each item (a chip) and draws a chooser of the rows of the tenant in
the form. An entity with a relation draws its items (a list, cards or a board), not the plain table: the table cannot show a
field that holds an id. Many-to-many is an entity of its own with two `ref` fields.

Every entity is a kernel resource: its rows have an owner, can be **shared** (with the public link when the manager
turned them on), searched and put in the trash. Nothing of that is generated: the kernel does it for any resource.

### Make, change, regenerate

```
mosaikit-plugin wizard                       # the questions, then the folder
mosaikit-plugin new tracker --model m.toml   # the same from a model you wrote
cd tracker
mosaikit-plugin add field task state:choice:open|closed
mosaikit-plugin add entity note --field title:text! --field task:ref:task
mosaikit-plugin gen                          # after editing plugin.model.toml by hand
mosaikit-plugin dev                          # the usual loop, with live reload
```

A field is written `key:kind[:arg]`: `title:text!` (`!` required, `+` a text area), `status:choice:a|b|c`,
`project:ref:project`, `due:date`.

### What `gen` owns and what it never touches

| File | `gen` |
|---|---|
| the block of `plugin.toml` between the two `# >>>` / `# <<<` lines: `[[resources]]`, `[[nav]]`, `[[kpi]]` and their translations | rewrites it every time |
| `ui/src/generated/entities.ts` | rewrites it every time |
| `migrations/NNN_<entity>_kpi.sql` | adds a migration for a KPI view no migration creates yet; **never edits one** (a migration that was applied stays as it is) |
| the rest of `plugin.toml` (permissions, `[requires]`, `[i18n.<lang>]` descriptions) | never touches it |
| `ui/src/main.ts`, `ui/src/custom.ts` | writes them when missing; they are yours |
| `ui/src/generated/entities.test.ts` | written when missing; add your own tests next to it |

Change how a generated page looks in `ui/src/custom.ts`: it gives `Partial<CrudOptions>` per entity (columns, `cell`,
`editor`, `detail`, `reader`, `bar`, `empty`...) and wins over the generated options.

`add` never removes or changes a field: a column that is in a database stays. To retire a field, write a migration by
hand. A change that makes an invalid model or manifest is refused and the model is put back as it was.

### What you get

- the resources of the manifest, with the title, due and done fields;
- one KPI view for each entity (the total) and one by its choice field, with translations;
- navigation, one page per entity (only when there is more than one);
- the pages: the table, cards, a board with a column per option (and one for the rows with no value, unless the field is
  required), the relation chooser and the relation titles;
- texts in every language of the model (English where the model does not translate: `gen` says how many);
- unit tests of the generated data, and a plugin that passes `mosaikit-plugin validate --strict`.

### Not generated yet

Logic (WASM): a generated plugin has none, so `[permissions] hooks` is empty. Add it with `mosaikit-plugin new` of an
`app`, or by hand, and name the hooks. A calendar and a map view: write them as a `custom` view in `custom.ts`
(see `crud-view.ts` in the plugin API). A relation is checked by the form, not by the database.

## A product from a few answers

`mosaikit-product wizard` asks, and `mosaikit-product new` takes the same choices as flags. Both write the
`distribution.toml` of [Building an application](building-an-application.md); there is no generated code in a product,
so a new version of the base never has anything to regenerate.

```
mosaikit-product wizard
mosaikit-product new acme-maps --apps notes,files,tasks --languages it,fr --default-language fr \
    --postgres --extensions postgis --tenant "Acme Corp" --trial-days 30 --admin-email ops@acme.example
```

| Question (flag) | Written to |
|---|---|
| id, name shown, one line (the wizard only) | `[product]` |
| the official apps to keep, by group of the sidebar: Information, Work, Com, People (`--apps`, `all`) | `[plugins] include`, and a `[[nav_groups]]` per group that has at least one of them |
| languages besides English, and the default (`--languages`, `--default-language`) | `[languages]`, and `com.mosaikit.lang-<code>` in `include` for the languages that come as plugins (Italian is built in) |
| the database of the desktop version, and the extensions (`--postgres`, `--extensions`) | `[desktop] database`, `[database] extensions`, and a PostGIS image for Docker when `postgis` is asked |
| the first tenant, a trial, the first Administrator (`--tenant`, `--trial-days`, `--admin-email`) | `[bootstrap]` |

Your own plugins need no question: they are in `plugins/` and `include = ["*"]` keeps them. Make them with
`mosaikit-plugin wizard --into plugins`. There is no question about the target: a product always builds for every target
of Mosaikit (`build desktop`, `build docker`, `build k8s`). Only the database of the desktop version is a choice, and only
a product that needs extensions has to make it.

The wizard checks every answer, asks again when one is wrong, and writes nothing if the answers end early. A flag that
cannot work (an extension on SQLite, a default language that is not enabled, an app that does not exist) stops `new`
before any folder is made. The names of the apps and their groups are the ones of the default sidebar of the platform; a
plugin that is not in the catalog is named by its full id in `--apps`.
