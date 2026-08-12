#!/usr/bin/env node
/**
 * Generate a fresh Grumpkin auditor keypair for the confidential-token suite.
 *
 *   secret  a   — a random F_r scalar (this is the AUDITOR SECRET; whoever holds
 *                 it can decrypt every transfer's auditor ciphertext).
 *   public  K   — K_aud = a · H, a Grumpkin curve point.
 *
 * H is the Pedersen generator at index 1 of Barretenberg's
 * derive_generators("DEFAULT_DOMAIN_SEPARATOR"), the same generator the Noir
 * circuits use. These curve parameters are public mathematical constants shared
 * with the circuits (see circuits/ATTRIBUTION.md), not application code — this
 * script implements the tiny bit of finite-field / EC arithmetic it needs with
 * plain BigInt, so it has ZERO npm dependencies and needs only `node`.
 *
 * On-chain encoding of a point is BytesN<64> = be(x) || be(y) (128 hex chars).
 *
 * Usage:
 *   node gen-auditor-key.mjs            # prints the 128-hex public key on stdout
 *   node gen-auditor-key.mjs --out FILE # also writes {secretHex, x, y, ...} to FILE
 *
 * The public key (stdout) is what deploy.sh registers on-chain. The SECRET is
 * only written to --out (a gitignored keyfile) — never printed, never committed.
 */

import { randomFillSync } from "node:crypto";
import { writeFileSync } from "node:fs";

// --- Grumpkin parameters (y^2 = x^3 - 17 over F_r; scalar field F_p) ----------
const FR = 0x30644e72e131a029b85045b68181585d2833e84879b9709143e1f593f0000001n; // coord field
const FP = 0x30644e72e131a029b85045b68181585d97816a916871ca8d3c208c16d87cfd47n; // scalar field
const B = mod(-17n, FR);
// Pedersen generator H (index 1).
const H = {
  x: 0x054aa86a73cb8a34525e5bbed6e43ba1198e860f5f3950268f71df4591bde402n,
  y: 0x209dcfbf2cfb57f9f6046f44d71ac6faf87254afc7407c04eb621a6287cac126n,
};

function mod(a, m) {
  const r = a % m;
  return r < 0n ? r + m : r;
}
// Modular inverse via Fermat's little theorem (FR is prime).
function inv(a) {
  return modpow(mod(a, FR), FR - 2n, FR);
}
function modpow(base, exp, m) {
  let result = 1n;
  base = mod(base, m);
  while (exp > 0n) {
    if (exp & 1n) result = mod(result * base, m);
    base = mod(base * base, m);
    exp >>= 1n;
  }
  return result;
}

// Affine EC ops over F_r, identity represented as null.
function isOnCurve(P) {
  if (P === null) return true;
  return mod(P.y * P.y, FR) === mod(P.x * P.x * P.x + B, FR);
}
function add(P, Q) {
  if (P === null) return Q;
  if (Q === null) return P;
  if (P.x === Q.x && mod(P.y + Q.y, FR) === 0n) return null; // P + (-P)
  let lam;
  if (P.x === Q.x && P.y === Q.y) {
    // doubling: lambda = 3x^2 / 2y   (a = 0)
    lam = mod(3n * P.x * P.x * inv(2n * P.y), FR);
  } else {
    lam = mod((Q.y - P.y) * inv(Q.x - P.x), FR);
  }
  const x3 = mod(lam * lam - P.x - Q.x, FR);
  const y3 = mod(lam * (P.x - x3) - P.y, FR);
  return { x: x3, y: y3 };
}
function scalarMul(k, P) {
  k = mod(k, FP);
  let result = null;
  let addend = P;
  while (k > 0n) {
    if (k & 1n) result = add(result, addend);
    addend = add(addend, addend);
    k >>= 1n;
  }
  return result;
}

// Cryptographically-random nonzero scalar in [1, FR) (every F_r value is a valid
// Grumpkin scalar since FR < FP).
function randomScalar() {
  for (;;) {
    const buf = new Uint8Array(32);
    randomFillSync(buf);
    buf[0] = 0; // bias-reduce the top byte; rejection loop guarantees < FR
    let v = 0n;
    for (const b of buf) v = (v << 8n) | BigInt(b);
    if (v !== 0n && v < FR) return v;
  }
}

function toHex32(x) {
  return x.toString(16).padStart(64, "0");
}

// --- sanity: H must be on the curve -------------------------------------------
if (!isOnCurve(H)) {
  console.error("FATAL: hardcoded generator H is not on the Grumpkin curve");
  process.exit(1);
}

const secret = randomScalar();
const K = scalarMul(secret, H);
if (K === null || !isOnCurve(K)) {
  console.error("FATAL: derived auditor key is invalid");
  process.exit(1);
}

const xHex = toHex32(K.x);
const yHex = toHex32(K.y);
const pointHex = xHex + yHex; // 128 hex chars = BytesN<64> be(x)||be(y)

// stdout: ONLY the public key hex (consumed by deploy.sh).
process.stdout.write(pointHex + "\n");

// Optional keyfile: includes the SECRET. Write to a path the caller controls.
const outIdx = process.argv.indexOf("--out");
if (outIdx !== -1 && process.argv[outIdx + 1]) {
  const file = process.argv[outIdx + 1];
  const record = {
    curve: "grumpkin",
    auditorId: 0,
    secretHex: "0x" + toHex32(secret),
    publicKeyHex: pointHex,
    xHex: "0x" + xHex,
    yHex: "0x" + yHex,
    note: "SECRET — keep offline, never commit. Whoever holds secretHex can decrypt all auditor ciphertexts.",
  };
  writeFileSync(file, JSON.stringify(record, null, 2) + "\n", { mode: 0o600 });
  console.error(`wrote auditor keyfile (with secret) to ${file}`);
}
