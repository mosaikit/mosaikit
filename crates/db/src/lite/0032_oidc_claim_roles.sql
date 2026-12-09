-- A claim of its own for the roles of the identity provider (see migrations/0034_oidc_claim_roles.sql for PostgreSQL).

alter table core_tenant_oidc add column claim_roles text not null default '';
