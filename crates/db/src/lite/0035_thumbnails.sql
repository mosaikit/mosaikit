-- The small picture of an item for the cards of the Home (the `thumbnail` field of a resource, a `data:` image).
create table core_resource_thumbs (
    resource_id  uuid primary key references core_resources(id) on delete cascade,
    data         text not null
);
