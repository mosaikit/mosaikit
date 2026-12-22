-- A published folder covers its items by `scope`: `tree` (the folders below it too) or `level` (only what is directly in it).
alter table core_public_items add column scope text not null default 'tree' check (scope in ('tree', 'level'));
alter table core_publication_requests add column scope text not null default 'tree' check (scope in ('tree', 'level'));
