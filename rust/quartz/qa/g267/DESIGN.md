# G267-RUST — fourth observation family (.dlw)

Status: DESIGN / HOLD. G266 native CI and Pages passed on 00ece8c (runs 46894665785 and 46894663701). No G267 execution claimed.

Canonical proposal: domain QUARTZ/G267/IDENTIFIED-INTERRUPTION followed by NUL; constitution, identity pin, prior inventory commitment, candidate commitment, observed SHA-256, challenge (six 32-byte fields), prior bytes, observed bytes, candidate prefix bytes (three u64 big endian), disposition (u8 0..6), then Ed25519 signature (64 bytes). Body 217 bytes excluding domain, envelope 281 bytes. Sign only an actual successful G266 read-only inspection; strict verification against configured observer and externally pinned expected context. Never trust a caller-supplied disposition alone. Reject unknown codes, zero challenge, mismatched identity, stale inventory, duplicate challenge and invalid lengths. Re-observe where possible. Store evidence in separate custody, never in the interrupted archive.

For payload length E, frame widths are E+442 and E+474. Enumerate all prefix lengths 0 through width inclusive for each actual authenticated fixture. Classify absent, partial header (1..88), partial receipt (89..receipt end-1), partial evidence, partial signature, complete observed, or conflicting. Add mutation, cross-identity, replay and role-reuse controls. Exhaustive prefix testing is not exhaustive process termination or power-loss testing.

No automatic repairs, overwrites, retries or promotions. External custody remains HOLD.
