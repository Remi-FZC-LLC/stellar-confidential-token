# Third-Party Licenses

This repository's own code is MIT-licensed (see `LICENSE`, © 2026 PravicaInc /
Remi). It depends on and redistributes the following third-party MIT-licensed
software. Each project's copyright notice and license text is reproduced below,
as required by the MIT License.

---

## OpenZeppelin Stellar Contracts

- Crates: `stellar-tokens`, `stellar-access`, `stellar-macros` (and transitive
  `stellar-*` crates)
- Source: https://github.com/OpenZeppelin/stellar-contracts
- Pinned: branch `feat/confidential-verifier-ultrahonk`, commit
  `539968f158e0d779f584de2821090f715a3b25e1`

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

- Crate: `ultrahonk_soroban_verifier`
- Source: https://github.com/NethermindEth/rs-soroban-ultrahonk
- Pinned: commit `661db07200f890b1bd9a7349ed787c70a706dd12` (resolved
  transitively through OpenZeppelin/stellar-contracts)

```
MIT License

Copyright (c) 2025 Changmin Cho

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

## Circuit artifacts (`circuits/`)

The compiled Noir/UltraHonk circuit bytecode, the pinned on-chain verification
keys, and the off-chain selective-disclosure artifacts are compiled outputs of
the OpenZeppelin confidential-token circuits (MIT, © 2024 OpenZeppelin) and are
redistributed unmodified. See `circuits/ATTRIBUTION.md`.

---

## Deploy tooling

The deploy tooling in `scripts/` has **no third-party runtime dependencies**.
`scripts/gen-auditor-key.mjs` implements the Grumpkin field/curve arithmetic it
needs with plain BigInt and Node's built-in `crypto`, so no npm packages are
fetched or vendored.
