# Indexing

Indexing preserves source content for retrieval without repeatedly processing the sources.

## Language

**Index**:
A persisted collection of extracted content from its Spaces, available for keyword search.

**Space**:
A typed source of content belonging to an Index.
A Local Space covers one directory and its descendants.
Each Space has a unique name within its Index.

**Local Space**:
A Space rooted at a directory on the local filesystem.

**Entry**:
The searchable representation of one source file, belonging to a Space within an Index.
Its source identity is its Space and relative file path, not its content hash.

**Refresh**:
Reconciliation of indexed entries with their current sources within one file,
directory subtree or entire Space.

**Rebuild**:
Recreation of a derived search index from retained canonical content,
without repeating source extraction.

**Keyword search**:
Retrieval based on terms in extracted content.
_Avoid_: Lexical search (use Keyword search when describing this capability).
