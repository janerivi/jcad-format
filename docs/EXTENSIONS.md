# JCAD Extension Policy

JCAD part `0.1` provides a root `extensions` object for namespaced, non-core data.
The schema permits arbitrary keys and JSON values there. Naming guidance below is a
project policy, not a schema-enforced guarantee.

## Naming

Use a stable namespace controlled by the producer, preferably reverse-DNS style:

```json
{
  "extensions": {
    "com.example.analysis": {
      "version": "1.0",
      "reviewState": "approved"
    }
  }
}
```

Existing `prospercad.*` keys belong to ProsperCad-specific contracts. Third parties
must not mint new keys in that namespace. There is no central public extension
registry yet; publish the extension schema, owner, version, and compatibility policy
at a stable location to avoid collisions.

## Reader Behavior

- Treat extension values as untrusted data.
- Ignore unsupported extensions when core reconstruction remains possible.
- Preserve unknown extensions byte-for-byte or structurally when claiming a
  preserving edit/round trip; otherwise disclose that they will be dropped.
- Reject a document only when an extension explicitly declares itself required and
  the governing extension contract defines that behavior. JCAD 0.1 itself does not
  define a generic required-extension mechanism.
- Never execute extension content as code.

## Promotion Into Core

Moving an extension field into the core schema requires a format-version decision,
fixtures for both representations, conflict and precedence rules, migration guidance,
and updates to both reference helpers. Core schema fields must not be prototyped by
placing unnamespaced keys in closed objects.
