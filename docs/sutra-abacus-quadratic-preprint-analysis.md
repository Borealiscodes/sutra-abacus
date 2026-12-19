# Preprint Analysis: Quadratic Structure in Sutra Abacus

**Date:** December 19, 2026
**Session Scope:** Zero-prior analysis built only from items supplied in this thread.

## 1. Provenance and Thread Inputs

No external memory, web lookup, or extra repository files were consulted. Only two supplied artifacts and three user prompts frame this note:

- **Artifact A (repository snapshot):** A captured README page for `sutra-abacus` by Borealis S. Hedling describing a zero-float Rust and HTML/JS prototype under 50 KB (`FP_OPS = 0`, MIT license, 14 commits).
- **Artifact B (PDF manuscript):** A 30-page December 2026 preprint by Flyxion (*Quadratic Invariants*) covering trigonometry, inner products, set metrics, Minkowski intervals, and mathematical communication.
- **Prompt 1:** Request for an explanation of the repository snapshot.
- **Prompt 2:** Request to interpret that repository through Flyxion's paper.
- **Prompt 3:** Request for this standalone Markdown preprint analysis adding three formal comparisons and explicit session provenance.

## 2. Four Quadratic Operations

Flyxion groups formulas from plane geometry to relativity under four distinct operations rather than treating every formula as one metric:

1. **Coordinate change:** Switching between polar angles and Cartesian pairs preserves Euclidean distance. The repository stores fixed unit-circle points using integer pairs scaled by `65536` alongside spoken angles (`0°`, `45°`, `90°`, and multiples of `45°`) and renders identical state as text or JSON traces.
2. **Figure change:** Replacing squares on triangle legs with semicircles or arbitrary similar shapes leaves quadratic area scaling intact. Drawing a nine-petal lotus on canvas instead of a bare circle alters visual dress without changing the vector math.
3. **Normalization change:** Dividing squared separation by a configuration-dependent total alters the metric itself, as in Jaccard distance (`2D / (M + D)`). Here, the engine refuses scalar collapse onto `[-1, 1]` and clips radial growth across four concentric rings (`0.25`, `0.50`, `0.75`, and `1.00`).
4. **Signature change:** Reversing signs in the quadratic form shifts Euclidean `x^2 + y^2` into indefinite Lorentzian `c^2 t^2 - x^2`. The repository never flips signature and stays inside the Euclidean unit disk.

## 3. Q16.16 Lattice Vectors vs. Exact Circle Identities

In Flyxion's paper, unit-circle points satisfy `x = cos(theta)`, `y = sin(theta)`, and `x^2 + y^2 = 1`, while polar distance obeys `r1^2 + r2^2 - 2 r1 r2 cos(theta1 - theta2)`. Note one convention choice in the repository: `0°` sits at the north pole `(0, 65536)` and angles advance clockwise (`45°` at `(46341, 46341)`, `90°` at `(65536, 0)`), swapping sine and cosine relative to standard counterclockwise axes where `0°` is `(1, 0)`. That swap is a pure reflection across `y = x`, which is an orthogonal isometry preserving all pairwise distances and inner products.

Quantization introduces a tiny, bounded rounding error on diagonal spokes:

- **Cardinal spokes (`0°`, `90°`, `180°`, `270°`):** One entry is `0` and the other is `±65536`. Squaring and dividing by `65536^2` yields `4294967296 / 4294967296 = 1` exactly.
- **Diagonal spokes (`45°`, `135°`, `225°`, `315°`):** Exact `sqrt(2) / 2` scaled by `65536` is `46340.95001...`, rounded to `46341`. Each diagonal squared norm is `2 * 46341^2 = 4294976562`, exceeding `65536^2` by `9266` (`+2.16e-6`, or radius `1.00000108`).
- **Orthogonality check:** Adjacent cardinal and diagonal dot products equal `±65536 * 46341`, giving cosine `46341 / sqrt(2 * 46341^2) = 1 / sqrt(2)` identically, while opposite spokes satisfy `u · v = -||u||^2`.

Because integer rounding is fixed across CPUs, it trades `2.16` parts per million of radial exactness for bit-exact determinism with zero floating-point drift.

## 4. Observational Equivalence and the Nine-Axis Lattice

Flyxion defines observational equivalence `x ~_pi y` whenever a projection `pi` maps distinct states to the same reading, such as `sin(t) = sin(pi - t)` losing horizontal sign. Collapsing multi-faceted language into a single sentiment number `s` in `[-1, 1]` induces massive equivalence classes: calm neutrality, balanced ambivalence, and simultaneous grief plus anger can all average to `s = 0`.

Replacing that 1D line with an origin (`AXIS_0`, `(0, 0)`) plus eight radial spokes (`AXIS_1` through `AXIS_8`) and a dual-tension flag (`H^1 != 0`) refines those equivalence classes in three ways:

- **Directional separation:** Distinct affective categories occupy distinct `45°` rays instead of colliding on one signed axis.
- **Magnitude separation:** Four ring radii distinguish mild perturbation (`0.25`) from hard-clamped intensity (`1.00`) along the same ray.
- **Co-activation preservation:** Lighting two opposing petals together with `H^1 != 0` avoids vector cancellation at the origin, though any projection onto discrete spokes still collapses phrasing differences that share the same axis, ring, and seed.

## 5. Informational Levels Mapped onto `--xray` Inspection

Flyxion orders three levels of state retention, `t |-> (cos t, sin t) |-> sin t`, where each step discards structure kept by the step before it:

1. **Scalar projection (`sin t`):** Keeps only one summary coordinate and cannot tell which quadrant or turn produced it. In user-facing output, this matches reading only the short aphorism or single tone pitch without inspecting state metadata.
2. **Instantaneous circle state (`(cos t, sin t)`):** Recovers full orientation on the unit circle while still identifying states separated by full turns. In `--xray` (or `--json`) output, the Q16.16 `(x, y)` pair and active ring (`0.25` to `1.00`) fix the instantaneous location on the disk.
3. **Augmented parameter (`t` on helix `(t, cos t, sin t)`):** Retains path identity that cyclic coordinates merge. In `--xray` output, the deterministic FNV-1a / SplitMix64 seed, verbatim `[Anchor: 'word']` tokens, epistemic gate tag (`UNESTABLISHED`), and `H^1` tension flag play this disambiguating role so distinct inputs landing on the same petal remain traceable.

## 6. Novelty Profile and Anti-Illusionist Restraint

Using Flyxion's three-way split—representational, operational, and structural novelty—the repository delivers representational framing (lotus geometry, Sanskrit labels, sub-680 Hz pure ratios) plus operational clarity (zero-float portability and transparent trace fields), without inventing a new metric geometry. Both texts also critique manufactured astonishment from opposite sides: Flyxion cautions against presenting a plotted helix as a hidden third dimension of trigonometry, while the repository uses blunt mechanical tokens to block readers from projecting human feeling onto integer state transitions.
