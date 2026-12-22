# memory-search Specification

## Purpose

Gives memorija semantic recall: a local embedding index over the memory files,
refreshed from the files and their version records, so a query finds files by
meaning on every surface.

## Requirements

### Requirement: Search returns files ranked by semantic similarity

The system SHALL accept a natural-language query and return the memory files
whose content is most similar in meaning, ranked by similarity, each result
naming the file's path and the best-matching excerpt. When a scope path is
given, only files under that scope SHALL be considered.

#### Scenario: A query matches by meaning, not by name

- **WHEN** a query describes a topic that a memory file covers without naming the file
- **THEN** that file is returned among the results, ranked by how closely its content matches the query

#### Scenario: Each result carries an excerpt

- **WHEN** a file is returned for a query
- **THEN** the result includes the part of the file that best matches the query and its line range

#### Scenario: Scope narrows the search

- **WHEN** a query is given with a scope path
- **THEN** only files at or under that path are returned

#### Scenario: No match is an empty result, not an error

- **WHEN** a query matches no file above the reporting threshold
- **THEN** the result is an empty list with no error

### Requirement: The index is derived and rebuildable

The system SHALL store embeddings in a derived index beside the memory root,
never inside the memory tree, and SHALL be able to reconstruct the whole index
from the memory files and version records alone. Deleting the index SHALL NOT
lose any memory file or version record.

#### Scenario: The index sits outside the memory tree

- **WHEN** the index is written
- **THEN** no file appears inside the memory root as a result, and directory listings are unchanged

#### Scenario: Deleting the index and rebuilding reproduces results

- **WHEN** the index is deleted and a query is served again
- **THEN** the index is rebuilt from the files and version records and the same files are returned

#### Scenario: A hand-edited file is picked up

- **WHEN** a memory file is changed outside the memory tool and a query is served
- **THEN** the file's current content is reflected in the results

### Requirement: Index refresh is lazy and incremental

The system SHALL refresh the index from the current files and version records
before serving a query, SHALL re-embed only files whose content changed since
they were indexed, and SHALL NOT make a memory mutation wait on embedding.

#### Scenario: A changed file is re-embedded on the next query

- **WHEN** a memory file changes after it was indexed and a query is then served
- **THEN** the file's new content is embedded before the query is answered

#### Scenario: An unchanged corpus is not re-embedded

- **WHEN** a query is served and no memory file has changed since the last refresh
- **THEN** no embedding work is done for the existing files

#### Scenario: Writing a memory does not embed

- **WHEN** a memory file is created or edited through the memory tool
- **THEN** the operation completes without loading the embedding model

### Requirement: Embedding runs locally with a cached model

The system SHALL embed text locally using a bundled embedding model, SHALL cache
the downloaded model weights under the user's `~/.memorija` directory, and SHALL
make no network request other than the one-time model download. Once the model
is present, search SHALL work with no network access.

#### Scenario: First use downloads the model once

- **WHEN** search runs for the first time and the model is not cached
- **THEN** the weights are downloaded to the cache under `~/.memorija` and used

#### Scenario: Offline search after download

- **WHEN** the model is already cached and the machine has no network access
- **THEN** search runs and returns results

#### Scenario: The model is not re-downloaded

- **WHEN** search runs again with the model cached
- **THEN** no download is performed

### Requirement: Long files are chunked for embedding

The system SHALL split a memory file longer than the model's input limit (including a single line exceeding the chunk character limit) into chunks and index each chunk, and a search result SHALL identify the file, not an individual chunk.

#### Scenario: A long file is indexed in chunks

- **WHEN** a memory file is longer than the model's input limit
- **THEN** the file is split into multiple chunks and every chunk is indexed

#### Scenario: An oversized single line is split into bounded chunks

- **WHEN** a memory file contains a single line longer than the chunk character limit
- **THEN** that line is split into multiple chunks each within the character limit so the tail of the line remains searchable

#### Scenario: A short file is one chunk

- **WHEN** a memory file fits within the model's input limit
- **THEN** it is indexed as a single chunk

#### Scenario: Results are deduped to the file

- **WHEN** several chunks of one file match a query
- **THEN** that file appears once in the results, carrying its best-matching chunk

### Requirement: The index records what produced it

The index SHALL record the identity of the model and the chunking parameters
that produced it, and the system SHALL rebuild the index when either changes, so
results are never served from an embedding scheme the current code does not use.

#### Scenario: A model change triggers a rebuild

- **WHEN** the configured model differs from the one the index records
- **THEN** the index is rebuilt before the next query is answered

#### Scenario: A chunking change triggers a rebuild

- **WHEN** the chunking parameters differ from those the index records
- **THEN** the index is rebuilt before the next query is answered

### Requirement: Concurrent access to the index is safe

The system SHALL replace the index atomically so a reader never observes a
partially written index, and SHALL tolerate two processes refreshing it at once
without corrupting it.

#### Scenario: A reader during a refresh sees a complete index

- **WHEN** one process is refreshing the index while another reads it
- **THEN** the reader sees either the previous complete index or the new complete index, never a partial one

#### Scenario: Two processes refresh at once

- **WHEN** two processes refresh the same index concurrently
- **THEN** the index remains readable and a subsequent query returns correct results

### Requirement: Unchanged index is not rewritten

The system SHALL skip rewriting the derived index file when an index refresh finds no added, removed, or modified memory files.

#### Scenario: Repeated search with no file changes

- **WHEN** `search` runs after an initial index build and no memory files or version sequences have changed
- **THEN** the derived index file is not rewritten

### Requirement: Ranking reads chunks only for returned hits

The system SHALL sort and truncate ranked results to the result limit before reading matching chunk text from disk.

#### Scenario: Many files match above the score floor

- **WHEN** more files than the result limit match above the minimum score threshold
- **THEN** only the top-ranked files up to the limit have their chunk text read from disk
