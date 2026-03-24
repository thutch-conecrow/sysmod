# sysmod — Design Document

## Project Goals

A catalog-first architecture description tool that lets you define a deployed system as a structured, taxonomy-enforced model in a human-readable format, and then derive multiple representations from that model (diagrams, documentation, audit artifacts, etc.).

### What this is

- **Git-native** — the catalog lives in flat files on disk, diffable and versionable
- **Taxonomy-enforced** — the schema defines what kinds of things exist and what attributes they require
- **Environment-aware** — a base model with environment-specific overlays (similar to kustomize)
- **Extensible** — primitive types can be extended with domain-specific concrete types (e.g. AWS, GCP stencil packs)
- **Generator-friendly** — the model is cleanly separated from rendering; multiple generators consume it

### What this is not

- Not a provisioning tool (not Terraform, not Pulumi)
- Not a threat modeling tool (though the model could feed one)
- Not a diagramming tool per se — diagrams are derived outputs, not the primary artifact
- Not a runtime discovery tool — the catalog is authored, not scraped

## Core Taxonomy

The primitives the schema needs to express:

| Primitive | Description |
|-----------|-------------|
| **Zone** | A boundary or grouping (network zone, trust boundary, deployment boundary). Zones can nest. |
| **Resource** | A deployable or logical resource within a zone (service, database, queue, load balancer, CDN, etc.) |
| **Actor** | A persona or external system that interacts with the system but is not part of it (human user, external API, automated agent) |
| **Connection** | A directed relationship between nodes or actors, annotated with protocol, port, encryption, and direction |
| **Protocol** | A reusable definition of a communication protocol (HTTPS/443, gRPC/50051, etc.) |

The taxonomy is extensible: concrete types like `aws-alb`, `aws-rds`, `aws-lambda` are definable as extensions of the primitive `resource` type, carrying provider-specific attributes.

## Environment and Overlay Model

The base catalog defines the default environment — typically whichever environment has the most representative set of resources. This is not necessarily prod; in enterprise systems with heavy dev tooling (simulators, test harnesses), the dev environment may be the base and prod may be the overlay that removes them.

Environment overlays are separate TOML files (e.g. `augur.local.toml`) that express three operations:

- **Add** (`[entity.add]`) — new entities that only exist in this environment
- **Patch** (`[entity.patch.id]`) — override fields on existing entities. For `meta`, patching performs a key-level merge (only specified keys are updated, unspecified keys are preserved).
- **Remove** (`[entity.remove]`) — entities that exist in the base but not in this environment (`id = true`)

**Cross-environment references** use `@env` syntax: `supabase-db@prod` references the `supabase-db` resource as it exists in the prod environment's resolved catalog. This supports modeling cross-environment connections (e.g. local database syncing from prod) without conflating the two environments.

## Perspectives / Views (Generator Outputs)

From a single catalog + overlay, generators should be able to produce:

- Deployment/infrastructure diagrams (LTA-style)
- Subsystem interaction diagrams
- Sequence diagrams for specific flows
- Documentation artifacts

This is intentionally similar to Ilograph's "perspectives" concept but driven from a richer semantic model.

## Reference Projects

- **Urd** — a Rust CLI/TUI tool for config management by the same author. Same philosophy: flat files on disk, CLI/TUI to manipulate, generators to materialize outputs. Reference for code style, project structure, and tooling.
- **Ilograph** — a model-first diagram tool; reference for schema structure and where it falls short (no semantic taxonomy, no environment concept, proprietary SaaS).
- **ArchiMate** — reference for relationship taxonomy and viewpoint concepts, even if the standard itself is too heavy.

## Persistence Format

**Decision: TOML.**

TOML is a strong fit for a flat, relational model: explicit typing (no implicit coercion of `no` to `false`), clean diffs, `#` comments, and familiarity from `Cargo.toml` / `pyproject.toml`. The `[[array-of-tables]]` syntax maps naturally to top-level entity collections. YAML's main advantage (deep nesting readability) is irrelevant given the flat model shape.

## Model Shape

**Decision: Flat, relational model — not a nested hierarchy.**

The catalog is structured like a set of database tables, not a nested document tree. Every entity type is a top-level collection. Relationships between entities (connections, zone membership, zone nesting) are expressed as fields or their own top-level sections — never as structural nesting in the file.

```toml
# Entities are flat, top-level keyed tables

[zones]
dmz = { description = "Public-facing network boundary" }
internal = { description = "Private internal network" }

[resources.api-gateway]
type = "aws-alb"
zone = "dmz"

[resources.payments-service]
type = "aws-ecs-service"
zone = "internal"

# Relationships are top-level too, not nested inside entities

[connections.gateway-to-payments]
from = "api-gateway"
to = "payments-service"
protocol = "https-443"
```

**Why this shape:**

- **Surgical diffs** — adding/removing an entity is a localized change to one list, not an insertion into a nested tree
- **Overlay-friendly** — patching by entity type + ID is flat and predictable, no deep path navigation
- **Position-independent identity** — entities don't derive meaning from their structural position; reorganizing files doesn't change IDs
- **Generator-friendly** — querying is flat filters and joins, not tree traversal

**Known tradeoff:** When a change spans multiple entity types (e.g. adding a new subsystem with zones, resources, and connections), the diff is scattered across sections rather than localized in one nested block. With a single-file catalog, this tradeoff stands — but sections are predictable (all resources together, all connections together), so navigation is straightforward.

## Trait Import and Standard Library

**Trait packs are imported via local file paths:**

```toml
[imports]
traits = ["./traits/supabase.toml", "./traits/cicd.toml"]
```

The tool loads referenced trait files before validating the catalog. Traits are just TOML files with the same `[traits.name]` structure. No package manager, no registry — files on disk, versionable in git.

**Standard library:** The tool ships with a built-in stdlib, always available without explicit import. The stdlib is intentionally small and unopinionated:

- **Common protocols** — `https-443`, `postgres-5432`, `grpc-50051`, etc.
- **Generic resource traits** — `database`, `object-storage`, `load-balancer`, `message-queue` — common shapes with sensible fields, not provider-specific

Provider-specific traits (AWS, Supabase, GCP, etc.) are user-defined or community trait packs, not part of the stdlib. Users define their own patterns and import them — the tool provides the mechanism, not the opinions.

**Future directions (deferred):**
- Named packs with a search path (`~/.config/sysmod/packs/`)
- Git-based remote references for cross-project sharing
- Composites/templates — higher-level patterns that expand into multiple entities and connections (e.g. "add a supabase instance" → three resources with standard connections)

## Schema Design

Entity types and their fields, as refined through catalog exercises:

| Field | Zone | Resource | Actor | Connection | Protocol |
|-------|------|----------|-------|------------|----------|
| _(key)_ | ID | ID | ID | ID | ID |
| `description` | opt | opt | opt | opt | opt |
| `meta` | opt | opt | opt | opt | opt |
| `parent` | opt | — | — | — | — |
| `zone` | — | opt | opt | — | — |
| `type` | — | opt | opt | — | — |
| `from` | — | — | — | **req** | — |
| `to` | — | — | — | **req** | — |
| `protocol` | — | — | — | opt | — |
| `name` | — | — | — | — | opt |
| `port` | — | — | — | — | opt |
| `encryption` | — | — | — | — | opt |

All entities support `meta` as an inline table of freeform key-value pairs. Meta is opaque within the catalog — carried but not validated, not referenceable by other entities. Generators may access meta at render time.

## Catalog Structure

**Single TOML file per catalog.** Recommended section ordering:

```
[imports]          — trait pack references (optional)
[protocols]        — protocol definitions (optional if using stdlib)
[zones]            — zone definitions
[actors]           — actor definitions
[resources.*]      — resource definitions
[connections.*]    — connection definitions
```

Simple entities (zones, protocols, actors) use inline table syntax on one line. Resources and connections with more fields expand to `[resources.id]` or `[connections.id]` sub-table form. This mirrors `Cargo.toml` conventions for simple vs. complex dependencies.

**Overlays** are separate files (e.g. `catalog.local.toml`) using `add`/`patch`/`remove` sub-tables.

**Environments** are named by the overlay file: `catalog.toml` (base), `catalog.local.toml`, `catalog.staging.toml`, etc.

## CLI Design

The CLI provides full CRUD over all catalog entities. Each entity type has a consistent subcommand surface:

```
sysmod init                          # create a new catalog file
sysmod validate                      # validate catalog (+ traits if imported)

sysmod zone add <id> [--description] [--parent] [--meta key=value]...
sysmod zone edit <id> [--description] [--parent] [--meta key=value]...
sysmod zone remove <id>
sysmod zone list [--parent <id>]

sysmod resource add <id> [--zone] [--type] [--description] [--meta key=value]...
sysmod resource edit <id> [--zone] [--type] [--description] [--meta key=value]...
sysmod resource remove <id>
sysmod resource list [--zone <id>] [--type <type>]

sysmod actor add <id> [--zone] [--description] [--meta key=value]...
sysmod actor edit <id> [--zone] [--description] [--meta key=value]...
sysmod actor remove <id>
sysmod actor list [--zone <id>]

sysmod connection add <id> --from <id> --to <id> [--protocol] [--description] [--meta key=value]...
sysmod connection edit <id> [--from] [--to] [--protocol] [--description] [--meta key=value]...
sysmod connection remove <id>
sysmod connection list [--from <id>] [--to <id>] [--protocol <id>]

sysmod protocol add <id> [--name] [--port] [--encryption] [--meta key=value]...
sysmod protocol edit <id> [--name] [--port] [--encryption] [--meta key=value]...
sysmod protocol remove <id>
sysmod protocol list
```

**Meta from CLI:** Repeatable `--meta key=value` flags. Multiple flags add multiple key-value pairs.

**List/query:** All `list` commands support filtering by relevant fields. Full list, filtering, and querying capabilities.

**Deferred:**
- Interactive mode (multi-step prompts for add/edit, similar to Urd's interactive flow)
- TUI (ratatui-based, similar to Urd)

## Generator Architecture

_To be determined. The model is cleanly separated from rendering — generators consume the resolved catalog (base + overlay) and produce outputs. Generator interface design is deferred until the model is stable._

## Open Questions

### 1. Identity and references — how do things point at each other? ✅ Resolved

**Decision: Namespaced IDs with `::` separator.**

- **Namespaces are purely organizational** — no required metadata or semantic meaning imposed by the tool. Users may map them to teams, bounded contexts, physical boundaries, etc. at their discretion.
- **Separator is `::`** — e.g. `platform::networking::api-gateway`. Chosen over `.` (conflicts with property access) and `/` (conflicts with file paths).
- **Hierarchical nesting is allowed** — `a::b::c::thing` is valid.
- **Optional** — unqualified IDs live in an implicit root namespace. Small catalogs need no namespace ceremony.
- **Fully-qualified IDs are globally unique** — `api-gateway` and `platform::api-gateway` are distinct entities.

**Reference resolution (two-pass):**

1. Look in the current namespace (siblings)
2. Look in the root/implicit namespace

If not found in either, it's an error. References to entities in a *different* non-root namespace must use the fully-qualified ID. There is no relative path traversal syntax (no `..::` or climbing) — cross-namespace references are simply spelled out, which keeps them self-documenting.

### 2. Where do connections live? ✅ Resolved

**Decision: Top-level section, as a consequence of the flat relational model.**

Connections (renamed from "edges") are a top-level `[connections.*]` collection, peers to `[resources.*]`, `[zones]`, and `[actors]`. This isn't a standalone design choice — it follows directly from the flat model shape: *all* entity types and relationship types are top-level sections. Connections are not owned by or nested inside either endpoint.

### 3. Zone nesting and entity field definitions ✅ Resolved

**Decision: No trait system for core primitives. Each entity type declares its own fields. Zone nesting is arbitrary depth via a `parent` field. All zone fields are optional.**

Zone-related fields per entity type:

- **Zone** — optional `parent` field referencing another zone. Arbitrary nesting depth, no limit imposed.
- **Resource** — optional `zone` field. Zone-less resources are valid, supporting simple catalogs with no zones defined at all.
- **Actor** — optional `zone` field. Actors can be placed in zones to express trust boundaries (e.g. a user in a public/untrusted zone vs. a VPN zone), but zone-less actors are valid.
- **Connection** — no zone; endpoints are referenced by ID, zone context is derived from the connected entities.

### 4. Extension/taxonomy mechanism — inheritance vs composition? ✅ Resolved

**Decision: Traits — named field sets, single type per entity, external definitions.**

- A **trait** is a named set of fields, each with type, required/optional, and defaults.
- A trait can **extend another trait**, inheriting its fields and adding or overriding them. This forms a linear chain, not multiple inheritance.
- Traits are **not bound to a specific primitive** — a trait doesn't declare "I'm for resources" or "I'm for zones." It's just a field set. Any entity can declare `type: some-trait`.
- An entity declares a **single `type`** field, which activates one trait (plus its full `extends` chain).
- Trait definitions are **external** — shipped as extension packs (e.g. `aws`, `gcp`, `generic-cloud`). Packaging, distribution, and import mechanisms are deferred.

```toml
# Extension pack example (e.g. ./traits/aws.toml)

[traits.load-balancer.fields.scheme]
type = "string"
values = ["internet-facing", "internal"]

[traits.load-balancer.fields.health_check_path]
type = "string"

[traits.aws-alb]
extends = "load-balancer"

[traits.aws-alb.fields.target_groups]
type = "list"
required = true

[traits.aws-alb.fields.waf_enabled]
type = "bool"
default = false
```

```toml
# Catalog usage — imports the trait pack, then uses it

[imports]
traits = ["./traits/aws.toml"]

[resources.api-gateway]
type = "aws-alb"
zone = "dmz"
scheme = "internet-facing"
health_check_path = "/health"
target_groups = ["api-tg"]
waf_enabled = true
```

**Deferred:** Multi-trait support (an entity implementing multiple traits) and trait-field disambiguation syntax. Not needed while entities have a single `type`.

### 5. Protocols — first-class entity vs connection attribute? ✅ Resolved

**Decision: Protocols are first-class entities, but optional. Connections degrade gracefully without them.**

- Protocols are a top-level `[protocols]` collection with defined fields (name, port, encryption, etc.).
- Connections can reference a defined protocol by ID via a `protocol` field. When present, the tool validates the reference.
- When no protocol entity is defined, connection authors can use freeform `meta` key-value pairs instead. No validation occurs — this is the "quick sketch" path.

```toml
# Formal — protocol defined as a top-level entity

[protocols]
https-443 = { name = "HTTPS", port = 443, encryption = "tls" }

[connections.gateway-to-payments]
from = "api-gateway"
to = "payments-service"
protocol = "https-443"
```

```toml
# Informal — no protocols section, ad-hoc metadata

[connections.gateway-to-payments]
from = "api-gateway"
to = "payments-service"
meta = { protocol = "HTTPS", port = 443 }
```

**`meta` is a universal concept:** All entities (zones, resources, actors, connections, protocols) support an optional `meta` field — a freeform key-value map using inline table syntax (`meta = { key = "value" }`). Within the catalog, metadata is opaque: the tool carries it but does not validate, reference-resolve, or overlay-patch it. Generators and templates may access metadata at render time, but it is not referenceable by other entities within the catalog itself.

**Convention:** Always use inline tables for `meta`, not TOML sub-table syntax (`[entity.meta]`). This keeps metadata visually bound to its parent entry and avoids ordering-dependent scoping confusion.

### 6. Catalog file organization ✅ Resolved

**Decision: Single file.**

The catalog is one file. Simplicity wins — no file-discovery logic, no cross-file reference resolution, no ambiguity about where an entity lives. Large files are an acceptable tradeoff; the flat relational model keeps sections internally organized and searchable.
