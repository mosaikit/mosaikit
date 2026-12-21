-- The small picture of an item for the cards of the Home: the `thumbnail` field of a resource (a `data:` image),
-- kept apart from core.resources so that the lists do not carry it.
create table core.resource_thumbs (
    resource_id  uuid primary key references core.resources(id) on delete cascade,
    data         text not null
);
