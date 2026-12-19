# A sharp comparison extending thatnealpatel's proofs of Adamson's prime criteria

**Authors:** Haobo Ma, Wenlin Zhang

Extending thatnealpatel’s proofs released on 23 October 2026, we give a gcd-tuple proof of Adamson’s conjectures in the Comments of OEIS A156834 (rev. 20) and A156833 (rev. 11): for n > 1, each sequence equals n exactly at primes. Their difference is at least A157019(n) - tau(n), where tau counts divisors, with equality exactly when n has at most two prime factors counted with multiplicity. At composites, n < A156834(n) < A156833(n). The comparison extends to divisor sums of weights h(d) >= h(1) > 0 and to all positive integral powers of the index.

- PDF: [frozen public file](paper.pdf)
- DOI: [https://doi.org/10.5281/zenodo.25255919](https://doi.org/10.5281/zenodo.25255919)
- Concept DOI: [https://doi.org/10.5281/zenodo.25255918](https://doi.org/10.5281/zenodo.25255918)
- License: CC-BY-4.0
- Version: 2
- Mathesis record: [adamson-a156834](https://mathesis-omega-research.apps.chrono-ai.fun/papers/adamson-a156834?version=2)

## How to cite

Haobo Ma, Wenlin Zhang (2026). A sharp comparison extending thatnealpatel's proofs of Adamson's prime criteria. Mathesis, version 2. https://doi.org/10.5281/zenodo.25255919

## Statement progress

| Statement | Formalization status | Source | Verification basis |
|---|---|---|---|
| Theorem (s1) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/b2b6c1913b78ef70fb72582e1f312c0c1fa7010d/D5/S3/Arith/Divisors/AdamsonA156834PrimeEquality.lean) | No public receipt |
| Lemma (s2) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/b2b6c1913b78ef70fb72582e1f312c0c1fa7010d/D5/S3/Arith/Divisors/AdamsonA156834PrimeEquality.lean) | No public receipt |
| Corollary (s3) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/b2b6c1913b78ef70fb72582e1f312c0c1fa7010d/D5/S3/Arith/Divisors/AdamsonA156834PrimeEquality.lean) | No public receipt |
| Corollary (s4) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/b2b6c1913b78ef70fb72582e1f312c0c1fa7010d/D5/S3/Arith/Divisors/AdamsonA156834PrimeEquality.lean) | No public receipt |
| Corollary (s5) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/b2b6c1913b78ef70fb72582e1f312c0c1fa7010d/D5/S3/Arith/Divisors/AdamsonA156834PrimeEquality.lean) | No public receipt |
| Corollary (s6) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/b2b6c1913b78ef70fb72582e1f312c0c1fa7010d/D5/S3/Arith/Divisors/AdamsonA156834PrimeEquality.lean) | No public receipt |
| Corollary (s7) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/b2b6c1913b78ef70fb72582e1f312c0c1fa7010d/D5/S3/Arith/Divisors/AdamsonA156834PrimeEquality.lean) | No public receipt |
| Corollary (s8) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/b2b6c1913b78ef70fb72582e1f312c0c1fa7010d/D5/S3/Arith/Divisors/AdamsonA156834PrimeEquality.lean) | No public receipt |

## Prove a result from this paper

For a ready paper-owned target, read its statement, mathematical value and source in `lean/targets.json`, then the exact proposition in `lean/targets/TARGET_ID/Target.lean`. In GitHub's browser editor, edit `lean/proofs/TARGET_ID/Solution.lean` and optional helpers under `lean/proofs/TARGET_ID/Modules/`, then open one target per pull request. Read the **Mathesis paper proof** check on that revision. This route needs no local Rust or Lean build, NyxID API token or shared-request registration. See [CONTRIBUTING.md](CONTRIBUTING.md) for the proof declaration, optional local setup and other contribution routes.

Mathesis aggregates paper targets and existing shared requests in one task pool and leaderboard, preserving original proof evidence and existing credit eligibility. Original paper authors and proof contributors remain separate; `formalization/nodes.json` retains the projected statement evidence and attribution. If this repository has no ready paper-owned target, follow the target's linked action in the Mathesis task pool.
