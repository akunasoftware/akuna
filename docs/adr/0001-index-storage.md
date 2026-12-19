# Embedded index storage and lexical search

Use bundled SQLite through rusqlite for canonical extracted content, metadata,
properties and revisions, with Tantivy as a rebuildable lexical index.
Near-term stemming and fuzzy-search requirements justify a dedicated lexical
engine rather than application-owned FTS query expansion.
When vectors are implemented, use statically embedded sqlite-vec for filtered
exact retrieval in the same SQLite database, subject to integration verification.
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
Initially each searchable entry represents one source file and retains extracted
content and available structure/provenance.
Chunking is deferred for a separate decision before embeddings.
Missing, incompatible or stale Tantivy storage is automatically rebuilt from
SQLite on open, with tracing and searches blocked until repair succeeds.
Repair failure returns an error.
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
