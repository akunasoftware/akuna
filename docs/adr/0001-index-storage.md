# Embedded index storage and lexical search

Use bundled SQLite through rusqlite for canonical extracted content, metadata,
properties and revisions, with Tantivy as a rebuildable lexical index.
Near-term stemming and fuzzy-search requirements justify a dedicated lexical
engine rather than application-owned FTS query expansion.
With an embedding checkpoint configured, statically linked sqlite-vec computes
exact cosine distances over retained chunk vectors in the same database.
Without a checkpoint, keep a single keyword-only span per file. An empty
vector blob records absence. Before similarity retrieval, regenerate missing
or outdated vectors from retained text using the configured Burn model.
All execution remains embedded; no external runtime or service is required.

Successful indexing requires durable synchronized stores and refreshed search
visibility at the same completed content revision.
Queries may block during publication/rebuilding and remain unavailable after a
partial failure until repair restores consistency.
This accepts downtime instead of maintaining old readable generations or a
cross-engine transaction protocol.
SQLite remains authoritative, so Tantivy can be rebuilt from retained content.

The storage choice is accepted, subject to packaging and recovery proof.
One configured Index owns one SQLite database and one Tantivy index shared by
all its Spaces.
Core selects the database under the same root `publication.lock` used for
publication and repair. New stores use sibling `sqlite/` and `lexical/`
directories. A legacy root `content.sqlite3` stays in place with its sidecars.
Never choose between two databases, open an orphaned sidecar as a new store
or initialize over a nonempty lexical index whose database is missing.

Initially each searchable entry represents one source file and retains extracted
content and available structure/provenance.
Model token windows define chunk boundaries. A file hit identifies its best
evaluated chunk. Hybrid retrieval reranks the union of keyword and vector candidates.
Missing, incompatible or stale Tantivy storage is automatically rebuilt from
SQLite on open, with tracing and searches blocked until repair succeeds.
Compatibility includes collection identity, revision, schema and analysis.
Preserve incompatible managed directories as `lexical.recovery-N`. Refuse
unrecognized nonempty directories and symlinks. Repair failure returns an error.
Source identity is Space + relative file path.
Initial search filtering is case-insensitive glob matching against Space-relative paths.
Broader typed property filtering is deferred.
Plain-text search includes partial-term and conservative automatic typo matches,
favoring stronger exact matches.
Globs match the whole relative path with `/` separators, component-local `*`
and recursive `**`.
Ordinary text search covers filenames and extracted body content.
Ranking composition remains open.
See [committee research](../../.agents/todo/index-storage-research.md).
