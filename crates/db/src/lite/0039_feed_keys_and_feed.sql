-- Service keys, change log of the public items and deliveries of the events (see migrations/0041 for PostgreSQL).
create table core_feed_keys (
    id           text primary key,
    tenant_id    text not null references core_tenants(id) on delete cascade,
    name         text not null,
    prefix       text not null,
    key_hash     text not null unique,
    webhook_url  text,
    created_by   text references core_users(id) on delete set null,
    created_at   text not null default (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    last_used_at text,
    revoked_at   text
);
create index core_feed_keys_tenant on core_feed_keys (tenant_id);

create table core_public_changes (
    seq         integer primary key autoincrement,
    tenant_id   text not null references core_tenants(id) on delete cascade,
    resource_id text not null,
    plugin_id   text,
    op          text not null check (op in ('upsert', 'delete')),
    reason      text not null default '',
    at          text not null default (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
create index core_public_changes_tenant on core_public_changes (tenant_id, seq);

create table core_event_deliveries (
    id            integer primary key autoincrement,
    key_id        text not null references core_feed_keys(id) on delete cascade,
    change_seq    integer not null,
    payload       text not null,
    attempts      integer not null default 0,
    next_at       text not null default (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    delivered_at  text,
    last_error    text
);
create index core_event_deliveries_due on core_event_deliveries (next_at) where delivered_at is null;

create table core_public_state (
    resource_id text primary key,
    tenant_id   text not null references core_tenants(id) on delete cascade,
    fingerprint text not null
);
create index core_public_state_tenant on core_public_state (tenant_id);
