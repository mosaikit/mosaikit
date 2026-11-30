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
views = ["list", "board", "calendar"]  # list (default: the plain table), cards, board, calendar
board_field = "status"             # the choice field whose options are the board columns
calendar_field = "due"             # the date field that places an item on a day (default: due_field, else the first date field)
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

The column is text, but the manifest says `references = "<entity>"` ([manifest](manifest.md)): the kernel refuses an id that is not
an item of that entity the person can read (made up, of another tenant, in the trash), on every write, from the UI or from logic.
A relation that did not change is not checked again, so an item in the trash keeps what points at it and gets it back on restore.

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
`project:ref:project`, `due:date`. Rules follow after `;` (they need `logic = true`, see below):
`points:number;min=1;max=13`, `status:choice:a|b;default=a`, `project:ref:project;on_delete=restrict`.

### What `gen` owns and what it never touches

| File | `gen` |
|---|---|
| the block of `plugin.toml` between the two `# >>>` / `# <<<` lines: `[[resources]]`, `[[assistant_tools]]`, `[[nav]]`, `[[kpi]]` and their translations | rewrites it every time |
| `ui/src/generated/entities.ts` | rewrites it every time |
| `migrations/NNN_<entity>_kpi.sql` | adds a migration for a KPI view no migration creates yet; **never edits one** (a migration that was applied stays as it is) |
| the rest of `plugin.toml` (permissions, `[requires]`, `[i18n.<lang>]` descriptions) | never touches it |
| `ui/src/main.ts`, `ui/src/custom.ts` | writes them when missing; they are yours |
| `ui/src/generated/entities.test.ts` | written when missing; add your own tests next to it |
| with `logic = true`: `src/generated.rs` | rewrites it every time |
| with `logic = true`: the `hooks = [...]` line of `[permissions]` | sets it to every entity (the host runs the logic only for the resources listed there) |
| `src/lib.rs`, `src/custom.rs` | written when missing; they are yours |

Change how a generated page looks in `ui/src/custom.ts`: it gives `Partial<CrudOptions>` per entity (columns, `cell`,
`editor`, `detail`, `reader`, `bar`, `empty`...) and wins over the generated options.

`add` never removes or changes a field: a column that is in a database stays. To retire a field, write a migration by
hand. A change that makes an invalid model or manifest is refused and the model is put back as it was.

### What you get

- the resources of the manifest, with the title, due and done fields;
- one KPI view for each entity (the total) and one by its choice field, with translations;
- navigation, one page per entity (only when there is more than one);
- the tools of the AI assistant, three for each entity (see below);
- the pages: the table, cards, a calendar (a month, an item on the day of its date, arrows and Today to move, the items with no date under the month), a board with a column per option (and one for the rows with no value, unless the field is
  required), the relation chooser and the relation titles;
- texts in every language of the model (English where the model does not translate: `gen` says how many);
- unit tests of the generated data, and a plugin that passes `mosaikit-plugin validate --strict`.

### The AI assistant

`gen` also makes the plugin usable by the [AI assistant](../guide/user.md) and by outside AI clients (the MCP server), with no code.
For each entity it writes three `[[assistant_tools]]` blocks in the generated block of `plugin.toml`, next to `[[resources]]`:

| Tool | `action` | What it does |
|---|---|---|
| `list_<entity>` | `list` | lists or searches the items the person can see (the model passes `q` to look for words) |
| `create_<entity>` | `create` | creates an item from the values the person gave |
| `update_<entity>` | `update` | changes an item; the id comes from a `list_<entity>` call |

A tool names a `resource` and an `action` instead of a `command`: the kernel runs the generic create, read and update of the
resource, and takes the schema offered to the model from the fields of the entity, so the plugin has no command to write and no
code in the sandbox. The tools run with the rights of the person who asks, so an item the person cannot see is never listed. `create` and `update`
always count as writes: the assistant only proposes them and the person confirms in the platform dialog; an outside client with
a read-only token cannot run them. The descriptions are for the model:
they are written in English and are not translated. Change one by hand in the manifest only if you stop using `gen` for that
block: the next `gen` rewrites it. The manifest side is in [manifest.md](manifest.md).

### Logic (`logic = true`)

Set `logic = true` at the top of the model and the plugin is an app: Rust code that runs in the sandbox (WASM) on every write.
`gen` writes the rules the model states and the tests of them (`mosaikit-plugin test`):

| Model | Rule |
|---|---|
| every `text` field | trimmed |
| `default = "x"` | a new item with no value gets it (not on update: a cleared field stays cleared) |
| `min`, `max` on a `number` | a value outside the range is refused, with a message |
| `on_delete = "restrict"` on a `ref` | the item that is pointed at cannot be deleted while an item the person can see points at it |

Your rules go in `src/custom.rs`: `before_save` runs after the generated ones, `after_delete` after the guards. Your own commands
(`msk.call`) go in the list of `src/lib.rs`. The guard counts the items the person can see: it is not a lock on the database.
Turning `logic` off later leaves `src/generated.rs` behind; remove it by hand.

### Not generated yet

Map views: write them as a `custom` view in `custom.ts` (see `crud-view.ts` in the plugin API). Rules that need
other tables (unique across the tenant, totals), and commands: write them in `custom.rs` and `lib.rs`.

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
| the official apps to keep, by group of the sidebar: Information, Work, Social, People (`--apps`, `all`) | `[plugins] include`, and a `[[nav_groups]]` per group that has at least one of them |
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
