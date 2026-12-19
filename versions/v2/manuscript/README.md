# A sharp comparison extending thatnealpatel's proofs of Adamson's prime criteria

Haobo Ma and Wenlin Zhang, 16 December 2026. [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

Build the note with Tectonic 0.17.0: `tectonic note.tex`. Alternatively run `pdflatex note.tex` twice with a current TeX Live distribution. The bibliography is included in the source.

Theorem 1 proves the two prime criteria and a sharp comparison of A156834 and A156833. Lemma 2 gives a quantitative padding inequality for primitive weakly increasing tuples. Corollary 3 proves the comparison for divisor sums of real weights h(d) >= h(1) > 0, and Corollary 4 specializes it to every positive integral power of the index. Corollary 5 gives the two unweighted prime criteria and the divisor-transform direction. Corollary 6 covers the related matrix rows and the diagonal primitive count. Corollary 7 derives the lattice-path and binomial-transform statements. Corollary 8 gives an explicit error bound for the recorded A343553 asymptotic. Section 3 also derives the matrix, generating-function and gcd-sum identities.

In the [pinned Lean source](https://github.com/the-omega-institute/trureturing/blob/b2b6c1913b78ef70fb72582e1f312c0c1fa7010d/D5/S3/Arith/Divisors/AdamsonA156834PrimeEquality.lean), `D5.S3.Arith.Divisors.AdamsonA156834PrimeEquality.result` proves the prime criterion for A156834 for n > 1. Its private lemma `composite_strict` proves n < A156834(n) at composite indices. The broader comparison and corollaries have written proofs in the note.

Reproduce the finite checks with a Rust compiler supporting the 2021 edition:

```sh
rustc --edition=2021 -C overflow-checks=yes check.rs -o check
./check > check-output.txt
```

The program uses exact integer arithmetic with overflow checks. For 1 <= n <= 2048 it checks the two matrix products, the sharp gap, equality cases, power weights s=1,2,3, two further families of positive weights, and the A156838 divisor transform and prime criterion. It compares all 51 displayed terms of each primary sequence. Direct enumeration checks primitive tuples for 1 <= d,r <= 10. The A343553 error bound and A332470 diagonal are checked for 2 <= n <= 40; A156839 row criteria through 256 and the A157019 binomial prefix through index 11 are also checked. The proofs in the note establish the unrestricted statements.

Expected SHA-256 of `check-output.txt`: 3f819fd0168c2b60852adba82173fdbc43ac9e5d0e410dbdacec43887938d52f.

The posing statements are in Comments line 6 of [A156834 revision 20](https://github.com/oeis/oeisdata/blob/4061f521d552fb414d05d1b7d3d77ef55902cbfb/seq/A156/A156834.seq#L6) and [A156833 revision 11](https://github.com/oeis/oeisdata/blob/4061f521d552fb414d05d1b7d3d77ef55902cbfb/seq/A156/A156833.seq#L6). The transform comparison uses A157019 revision 33, A156837 revision 7 and A156838 revision 11. The gcd identities and asymptotic are recorded in A343516 revision 25 and A343553 revision 21.

Both prime criteria have earlier proofs in [thatnealpatel’s A156834 source](https://github.com/thatnealpatel/proofs/blob/e0c9810910fd2faa896326257d0a7b95216756cc/Proofs/NumberComplexity/A156834SumPhiPrime.lean) and [A156833 source](https://github.com/thatnealpatel/proofs/blob/e0c9810910fd2faa896326257d0a7b95216756cc/Proofs/NumberComplexity/A156833AdamsonSumAction.lean), publicly pushed on 23 October 2026. In each file `a_eq_self_iff_prime` proves the exact criterion for n > 1 and `lt_a_of_not_prime` proves strict composite excess. The second file’s `a` is the note’s b. The fixed-length multiset formulas are due to Shonhiwa (1999) and Tóth (2010), cited precisely in the note. The comparison and arbitrary-weight extension are proved in the note.
