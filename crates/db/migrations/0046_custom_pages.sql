-- The Home is no longer composed by the tenant: it stays the one of the product. A tenant adds pages of its own
-- (`x-<name>`), each reachable from a pill on the Home. What a tenant had composed for the Home becomes the page
-- `x-welcome` (without the place of the catalog, which belongs to the Home only).
alter table core.tenant_pages drop constraint tenant_pages_page_check;

create function core.pages_without_slot(p jsonb, title text) returns jsonb language sql immutable as $$
    select case when p is null then null else jsonb_set(
        jsonb_set(p, '{blocks}', coalesce((select jsonb_agg(b) from jsonb_array_elements(coalesce(p->'blocks', '[]'::jsonb)) b where b->>'type' <> 'slot'), '[]'::jsonb)),
        '{options}', coalesce(p->'options', '{}'::jsonb) || jsonb_build_object('title', title), true) end
$$;

update core.tenant_pages h
   set page = 'x-welcome', draft = core.pages_without_slot(draft, 'Welcome'), published = core.pages_without_slot(published, 'Welcome')
 where page = 'home';

drop function core.pages_without_slot(jsonb, text);

alter table core.tenant_pages add constraint tenant_pages_page_check check (page in ('login', 'home') or page ~ '^x-[a-z0-9-]{1,40}$');
