---
ergo_spec: v0.10-dev
---

Every batch that leaves the bakery is safe to eat.

We check every batch baked today.

## Subjects

### batch

- From `batches`
- Identified by `id`

## Requirements

### nut free

- Subject `batch`

Checks:

- **No nuts**: `allergens does not contain "nuts"`
