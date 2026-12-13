# Third-Party Licenses

This repository's own files (workspace configuration, scripts, documentation)
are MIT-licensed (see `LICENSE`). The contract sources and verification keys
are copied from OpenZeppelin Stellar Contracts; its copyright notice and
license text are reproduced below, as the MIT License requires. The build also
depends on the software listed after it, which is fetched by Cargo and not
redistributed here.

---

## OpenZeppelin Stellar Contracts

- Source: https://github.com/OpenZeppelin/stellar-contracts
- Pinned: tag `v0.8.0`, commit `ddc327eb92d63709436da3a8455f641c2d5476c5`
- Copied: `examples/confidential/{verifier,auditor,compliant-token,allowlist-policy}`
  into `verifier/`, `auditor/`, `token/`, `allowlist/`, and
  `packages/confidential/circuits/vks/` into `vks/`
- Git dependencies at the same commit: `stellar-confidential`, `stellar-access`,
  `stellar-macros`, `stellar-contract-utils`, `stellar-tokens`

```
MIT License

Copyright (c) 2024 OpenZeppelin

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

---

## Nethermind rs-soroban-ultrahonk

- Crate: `ultrahonk_soroban_verifier` 0.1.0 from crates.io (built from tag
  `ultrahonk_soroban_verifier-v0.1.0`, commit
  `9aae9581eab7bc4c69209c0322e54e119ed3180e`), resolved through
  `stellar-confidential`
- Source: https://github.com/NethermindEth/rs-soroban-ultrahonk
- License: `MIT OR Apache-2.0`. Copyright notices and license texts:
  [`LICENSE-MIT`](https://github.com/NethermindEth/rs-soroban-ultrahonk/blob/ultrahonk_soroban_verifier-v0.1.0/LICENSE-MIT)
  and
  [`LICENSE-APACHE`](https://github.com/NethermindEth/rs-soroban-ultrahonk/blob/ultrahonk_soroban_verifier-v0.1.0/LICENSE-APACHE)
  upstream (also shipped in the crate)
- Not copied: Cargo downloads it at build time, and no compiled wasm is
  committed here, so this repository does not redistribute it

---

## Other build dependencies

`soroban-sdk` and the other crates in `Cargo.lock` are downloaded by Cargo at
build time under their own licenses. They are not redistributed in this
repository, and no compiled wasm is committed here.
