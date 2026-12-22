-- Service keys of a tenant (a machine that reads the public feed and receives the events), the change log of what is
-- public (the cursor of the feed, with the tombstones) and the deliveries of the events to the webhooks.
create table core.feed_keys (
    id           uuid primary key,
    tenant_id    uuid not null references core.tenants(id) on delete cascade,
    name         text not null,
    prefix       text not null,
    key_hash     text not null unique,
    webhook_url  text,
    created_by   uuid references core.users(id) on delete set null,
    created_at   timestamptz not null default now(),
    last_used_at timestamptz,
    revoked_at   timestamptz
);
create index on core.feed_keys (tenant_id);

create table core.public_changes (
    seq         bigserial primary key,
    tenant_id   uuid not null references core.tenants(id) on delete cascade,
    resource_id uuid not null,
    plugin_id   text,
    op          text not null check (op in ('upsert', 'delete')),
    reason      text not null default '',
    at          timestamptz not null default now()
);
create index on core.public_changes (tenant_id, seq);

create table core.event_deliveries (
    id            bigserial primary key,
    key_id        uuid not null references core.feed_keys(id) on delete cascade,
    change_seq    bigint not null,
    payload       text not null,
    attempts      integer not null default 0,
    next_at       timestamptz not null default now(),
    delivered_at  timestamptz,
    last_error    text
);
create index on core.event_deliveries (next_at) where delivered_at is null;

-- What the feed last said about each public item (a fingerprint of it): the reconciler of the feed compares it with the
-- truth now, so a removal, a restore, a move or a rename that no hook saw still becomes a change.
create table core.public_state (
    resource_id uuid primary key,
    tenant_id   uuid not null references core.tenants(id) on delete cascade,
    fingerprint text not null
);
create index on core.public_state (tenant_id);
