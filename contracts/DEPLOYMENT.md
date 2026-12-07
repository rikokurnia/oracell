# Pudge verifier deployment

Network is Nervos CKB Testnet (Pudge). Both transactions were confirmed via the Pudge RPC on 8 December 2026 using the `bitcoin-core/secp256k1` (`v0.6.0`) verifier build.

- Code cell deployment transaction: `0x2338a717a72854b472fd0c8e625693c1a2ee028448bbab23d7d08895a965b9aa`
- Deployment block: 23,312,786
- Deployment block hash: `0x65280c5eaee928cde6445525ac02f097bcc493622162cf2771e11b43bdc02515`
- Output index: `0x0`
- Code hash: `0x45638beb14efdfec260412f5d8f2daed92a4c63dbe833827694ddc59d562d3ca`
- Hash type: `data2`
- Cell dependency type: `code`
- Binary: 104,968 bytes of RISC-V ELF
- Occupied code cell capacity: 105,029 testnet CKB

## Confirmed consuming transaction

- Transaction: [0xb030d1de…e8f5](https://pudge.explorer.nervos.org/transaction/0xb030d1def96138a63a6a55d6f46299dbcfd1561a97ffa46eafffa22e596be8f5)
- Confirmation block: 23,312,793
- Confirmation block hash: `0xcfa95adeb369c797d46cd341f0b7cd58a43c5dc3749689bd526099f4c682c6dd`
- Quote: CKB/USDT at 0.00163563 USDT (`priceScaled = 163563`, 8 decimals)
- Signed anchor and reference tip at submission: 23,312,789
- Signed anchor hash: `0xad4ca86c847f11e1faefe7883a8e85ee7e1052b27b1bf4c3f144940e01d888d9`
- Publisher public key: `0x2b8dd40f7963d35f87d978a00ee6f62b185280dd79e95d49ca636083c3ae63dd`
- Consumer output index: `0x0`, using the code cell above as a code dependency.
- RPC estimate for the signed transaction: **2,805,767 cycles** (down from 5,530,230 cycles with `k256`, saving 2,724,463 cycles / −49.3%). This includes the funding lock script and is separate from the verifier-only emulator benchmark.

The SDK fetched the quote from `https://oracell.vercel.app`, verified BIP-340 against the pinned publisher key, and inserted a 184-byte proof in `WitnessArgs.output_type` before the funding lock signed the transaction. The network included it four blocks after the signed anchor. The two-block verifier rule is relative to supplied dependencies, so this inclusion is consistent with the documented behavior.

[Deployment transaction on Pudge](https://pudge.explorer.nervos.org/transaction/0x2338a717a72854b472fd0c8e625693c1a2ee028448bbab23d7d08895a965b9aa)

## Cycle comparison (`k256` vs `bitcoin-core/secp256k1`)

| Build | ELF Size | Emulator Verifier Cycles | Pudge Signed Tx RPC Cycles (Lock + Verifier) | Consuming Proof Tx |
| --- | --- | --- | --- | --- |
| Previous (`k256`, 21 Nov 2026) | 102,616 B | 3,886,926 | 5,530,230 | [0x14beb0d8…ee90](https://pudge.explorer.nervos.org/transaction/0x14beb0d8c0bc0b2a2f1c4aa788c3171284b4c5443074a28059e234cc5bf0ee90) |
| Current (`bitcoin-core/secp256k1`, 8 Dec 2026) | 104,968 B | 1,136,575 (**3.42× lower**) | 2,805,767 (**−49.3%**) | [0xb030d1de…e8f5](https://pudge.explorer.nervos.org/transaction/0xb030d1def96138a63a6a55d6f46299dbcfd1561a97ffa46eafffa22e596be8f5) |

## Reproduce with a funded Pudge wallet

```sh
npm --prefix packages/sdk ci
bash contracts/scripts/build.sh
export ORACELL_PUDGE_WALLET_KEY_FILE=/path/to/private/testnet-wallet-key
export ORACELL_PUBLISHER_PUBKEY=0x2b8dd40f7963d35f87d978a00ee6f62b185280dd79e95d49ca636083c3ae63dd
npm --prefix packages/sdk exec -- tsx packages/sdk/examples/pudge-proof.ts prove 0x2338a717a72854b472fd0c8e625693c1a2ee028448bbab23d7d08895a965b9aa
```

Run from the repository root. The runner also supports `balance`, `deploy <binary>` and `confirm <tx-hash>`. Deployment locks 105,029 testnet CKB in the current binary's code cell, plus transaction fees. Reusing the existing code cell only requires the proof transaction's own inputs and fees.

## Freshness and publisher scope

The verifier checks the signed anchor against the transaction header dependencies and allows up to two blocks of lag from the highest supplied header. This comparison cannot establish freshness against the independent network tip. The proof runner verifies the signature against a pinned public key, compares the quote with the public RPC tip and canonical header, and adds the RPC tip as a reference dependency before signing. Those client-side checks provide submission-time evidence, subject to tip movement before inclusion. For an on-chain co-signer freshness pattern, see `examples/cellscript-consumer/`.

Phase 1 uses a single BIP-340 publisher. Distributed key generation and threshold signing are Phase 3 work.

## Reproduce the local measurements

Run `bash contracts/scripts/build.sh` and then
`cargo test --manifest-path contracts/Cargo.toml --locked --workspace -- --nocapture`.
The `ORACELL_BENCHMARK` line reproduces the numbers in `contracts/benchmark.json`. The result measures emulator validation and a modeled shared-input admission rule.
