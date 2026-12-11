# Start here

These notes are an original study guide for MacWilliams and Sloane’s 1977 first edition. For exact pagination use the [printed contents, pp. xiii–xx](https://api.pageplace.de/preview/DT0400.9780080954233_A23544044/preview-9780080954233_A23544044.pdf#page=14). The available preview is the 1981 third printing, not a different edition. Historical bounds and bibliographic comments describe what the book reports, not a claim that those records are best today.

**If you want a decoder first:** skim [linear codes](chapters/01.md) for syndromes, then [fields](chapters/04.md) for arithmetic and [Reed–Solomon codes](chapters/10.md) for recovery from evaluations. **If you want to reason about what is possible:** start with [duality](chapters/05.md), then [size bounds](chapters/17.md) and [association schemes](chapters/21.md).

![A rank and roots study map](diagrams/claims.svg)

## How to read a code claim

For a linear code, `[n,k,d]_q` means n transmitted field symbols, k free input symbols, and minimum Hamming distance d. For a nonlinear code, use `(n,M,d)_q`, with M codewords. Do not compare bit-error counts and symbol-error counts without accounting for the field basis and the mapper. With minimum distance d, the unique-decoding guarantee is `2e + s < d` for e unknown wrong symbols and s known erasures. This is a sufficient worst-case guarantee, not a description of what each decoder implements.

A design can succeed in three different senses: a theorem guarantees a distance, a decoder achieves a correction radius, or a channel experiment reports an error rate. State which one you're claiming. The book moves between all three.

## MacWilliams transform lab

[Python](examples/python/code_duality.py) · [Rust](examples/rust/code_duality.rs) · [Tests](tests/test_code_duality.py)

A code given by independent binary rows defines both a primal space and its orthogonal complement. For each primal word of weight w, the signed coefficient of z^j in `(1+z)^(n−w)(1−z)^w` counts the parity imbalance of all weight-j vectors. Summing over the code and dividing by its size filters out exactly the vectors not orthogonal to the basis. The implementation grows the polynomial using integer coefficient updates rather than a precomputed transform matrix. A separate parity oracle enumerates all ambient vectors for 2,547 rank-two row pairs in dimensions 1–6. This is a teaching implementation, limited to 12 bits; the transform from an already known weight histogram does not require listing the primal words again.

**Try:** replace basis rows `0011,1100` by `0011,1111`. The space and its dual distribution do not change. Replace the second row by `0011`; this time the supplied basis is invalid.

## Reed–Solomon erasure lab

[Python](examples/python/rs_erasures.py) · [Rust](examples/rust/rs_erasures.rs) · [Tests](tests/test_rs_erasures.py)

Encode a degree-at-most-two polynomial at the six distinct elements 0–5 of F₇. Two different polynomials cannot agree at three points, so the six-symbol code has distance four: the bound follows from polynomial roots, and a quadratic vanishing at precisely two sites attains it. Interpolate from any three surviving values and check every additional observation. Both ports check all 343 messages against all 64 erasure masks, including 14,406 success cases and 7,546 insufficient-input cases.

**Try:** change one of exactly three surviving symbols. There is no fourth sample to reject the plausible new polynomial. This is not a general Reed–Solomon error decoder, authenticated storage, a byte-field library, or a performance comparison.

## Self-check

**Can an MDS property rescue an incorrect erasure map?** Not by itself. The recovery algorithm depends on its observation model. A faster interpolator cannot create missing information.

**Why keep an independent oracle?** A pair of ports that both reproduce the same mistake is not evidence of correctness. Check a property another way: parity tests for the transform, original transmitted words and minimum nonzero weight for the erasure lab.
