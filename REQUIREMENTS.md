# Requirements: test-kit

## IO lane

Declared per the io-lanes contract (2026-12-13). Lanes: `native-only`,
`io_uring`, `both` (IO behind a trait), `wasm` (pure logic, stdio, clock, fs).

| Crate | Lane | Reason |
|-------|------|--------|
| test-kit | wasm | Test probes and poll assertions; no OS interfaces (verified in the wasm estate matrix). |
