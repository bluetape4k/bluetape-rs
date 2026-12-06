# Serialization fixture source

`serialization-fixtures.tsv` is the repository-neutral source for the `0.5.0`
fixture contract. Other format adapters must consume the same `fixture_id`,
metadata, and canonical payload fields before adding rows to the shared CSV
schema.

The file is tab-separated. The final `canonical_payload` column is a compact
key/value grammar: fields are separated by `;`, repeated values by `|`, and
the cache fixture uses the documented `{index:03}` template with
`record_count=128`. The FNV-1a checksum recorded in the manifest is computed
over each canonical payload string as UTF-8 bytes.
