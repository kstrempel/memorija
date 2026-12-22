# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
