# CellScript Oracell Consumer Example

Minimal CellScript (`oracell_consumer.cell`) DeFi consumer Type Script that consumes an Oracell `184`-byte `ORCL` witness alongside an **on-chain co-signer freshness check** to address CKB-VM's stateless `header_deps` global-tip boundary.

## Script Args Layout (48 bytes)
- `args[0..32]`: `co_signer_lock_hash` (32 bytes) — input cell lock hash that must authorize the transaction on-chain.
- `args[32..40]`: `min_price_scaled` (`u64` LE, `10^8` fixed point) — minimum acceptable oracle price.
- `args[40..48]`: `min_block_number` (`u64` LE) — co-signed minimum oracle block height floor.

## Build & Test
Compiled with `cell -t riscv -O` (`cell-labs/cell-script`) to `build/oracell_consumer.out` and verified inside CKB-VM (`ckb-testtool`) paired with `contracts/oracell-verifier`:

```sh
cargo test --manifest-path contracts/Cargo.toml --locked --workspace -- --nocapture
```
