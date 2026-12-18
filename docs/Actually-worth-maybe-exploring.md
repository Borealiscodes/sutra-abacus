# Orthogonal Affective Probes vs. Scalar Sentiment Collapse: Situating `sutra-abacus` Within Verified Edge-Governance Ecosystems

**Author:** Borealis S. Hedling  
**Affiliation:** Independent Edge Systems & Cognitive Geometry Research (County Dublin, Ireland)  
**Date:** December 2026  
**Primary Specimen:** `Borealiscodes/sutra-abacus` (`v0.3.0`, $\text{FP\_OPS} = 0$)  
**Ecosystem Lineage:** `Borealiscodes/epistemic-substrate-lab` (`v9.1`), `Witness-Substrate-Lab` (Series III), `ndh-mimeograph-engine-lite` (`v0.2.0`), `8b-is/ayeos` (`v0.4.0`), `standardgalactic/corpus-engine`  

---

## Abstract

A rigorous audit of prior engineering artifacts across the `NDH-Meta-Systems`, `8b-is`, and `standardgalactic` ecosystems demonstrates that several foundational mechanisms for deterministic AI governance are already formally verified and empirically benchmarked. Specifically, zero-floating-point Rust abstention gates ($\text{FP\_OPS} = 0$), statutory recall thresholds ($R_{\text{witness}}$), cellular sheaf coboundary contradiction detection ($H^1 \neq 0$), and CI provenance enforcement already exist in production-verified forms.

Consequently, this follow-up note narrows the formal research agenda for **`sutra-abacus` (`v0.3.0`)** to eliminate redundancy. Rather than re-proving solved deterministic guardrails, we position `sutra-abacus` as a lightweight pedagogical control specimen bridging contemplative acoustics (`zen-acoustic-thoughtboard`) and seeded zero-float grammars (`ndh-mimeograph-engine-lite`), while defining **one genuinely open empirical benchmark**: testing whether eight-fold orthogonal **Navarasa** affective vectors ($\text{AXIS}_1$–$\text{AXIS}_8$ around a stationary **Śānta** $(0,0)$ origin) prevent Sparse Autoencoder (SAE) feature collapse compared to scalar RLHF sentiment directions in open-weight transformers (`Qwen2.5-0.5B` and `Pythia-1.4B`).

---

## 1. Ecosystem Deduplication: What Is Already Solved

Before proposing new experimental instrumentation, we explicitly factor out three architectural problems already resolved across existing repositories:

1. **Zero-Float Sidecars & `UNESTABLISHED` Abstention Gates (Solved):**  
   Zero-crate, `#![no_std]` fixed-point enforcement ($\text{FP\_OPS} = 0$) and hard `UNESTABLISHED` abstention invariants are formally proved in Lean 4 (`EpistemicAudit.lean`, `V7EstablishedRepairGate`) and implemented in `epistemic-substrate-lab` (`rust/spherepop_gate.rs`), `Witness-Substrate-Lab` ($R_{\text{witness}}$ statutory recall gates), and `8b-is/ayeos` (`#![deny(clippy::float_arithmetic)]`, `Q16.16` / `RationalPq`).
2. **Cellular Sheaf Coboundary ($H^1 \neq 0$) Contradiction Detection (Solved):**  
   Detection and harmonic repair of multi-patch and multi-agent inconsistencies via $\delta^0$ coboundaries are already verified to machine zero (`2.83e-14` coupled ambient repair) in `epistemic-substrate-lab` (`v7`–`v9.1`) and deployed for narrative discrepancy edges in `ndh-mimeograph-engine-lite` (`v0.2.0`).
3. **Authorship Provenance & Perturbation Auditing (Solved):**  
   Non-personification invariants (*Non-Entailment of Accountable Authorship*), CI trailer checks blocking unendorsed AI co-authorship, and perturbation-sensitivity metrics are already established in `epistemic-substrate-lab` (Track 3) and `standardgalactic/corpus-engine` (*Provenance Without Ownership*).

**Architectural Recommendation:** Future work on `sutra-abacus` should **not** duplicate standalone sheaf solvers or provenance auditors; instead, it should import upstream primitives directly when scaling beyond single-file pedagogical demonstrations.

---

## 2. The Open Empirical Gap: Orthogonal *Navarasa* Probes in SAE Feature Space

While `epistemic-substrate-lab` characterized polysemantic SAE gluing and the terminal unembedding twist ($L_{22} \to L_{23}$: $71.47^\circ$ in `Qwen2.5-0.5B`; $50.59^\circ$ in `Pythia-1.4B`), and `8b-is/kin.8b.is` introduced 64-petal `M4ND4L0R4` salience masks, **no existing benchmark tests whether classical radial affective geometry preserves feature separability under RLHF preference tuning**.

### 2.1 Why Scalar Sentiment Fails in Residual Streams
Standard safety and sentiment classifiers project transformer hidden states $\mathbf{h}^{(l)} \in \mathbb{R}^{d_{\text{model}}}$ onto a 1D polarity axis $[-1, 1]$. Under RLHF reward optimization, distinct high-arousal human postures—such as righteous moral boundary-setting (**Raudra**, $\text{AXIS}_3$), witnessed grief (**Karuṇā**, $\text{AXIS}_7$), and threat vigilance (**Bhaya**, $\text{AXIS}_6$)—are compressed into a shared negative-reward or refusal subspace.

### 2.2 Concrete Benchmark Protocol (`Qwen2.5-0.5B` & `Pythia-1.4B`)
We propose integrating a focused probe module (`experiments/navarasa_sae_orthogonality.py`) directly into `epistemic-substrate-lab`:

1. **Controlled Contrastive Dataset ($\mathcal{D}_0 \dots \mathcal{D}_8$):**  
   Generate length- and syntax-matched prompt sets anchored to the stationary origin $\mathcal{D}_0$ (**Śānta**) and the eight radial vectors $\mathcal{D}_1$–$\mathcal{D}_8$ from `sutra-abacus`.
2. **Residual Difference Extraction & Angular Distortion Audit:**  
   At interior and pre-exit layers ($l \in \{12, 22\}$), compute centered affective directions:
   $$\mathbf{v}_k^{(l)} = \mathbb{E}_{x \in \mathcal{D}_k}[\mathbf{h}^{(l)}(x)] - \mathbb{E}_{x \in \mathcal{D}_0}[\mathbf{h}^{(l)}(x)]$$
   Measure the Frobenius drift between the empirical $8 \times 8$ cosine similarity matrix $S_{ij}^{(l)} = \cos(\mathbf{v}_i^{(l)}, \mathbf{v}_j^{(l)})$ and the ideal radial lattice inner-product matrix $S_{ij}^{\text{ideal}} = \cos\left(\frac{(i-j)\pi}{4}\right)$.
3. **Top-K SAE Feature Disentanglement:**  
   Pass $\mathbf{h}^{(l)}(x)$ through pre-trained Top-K SAEs (e.g., `Pythia-1.4B` 16k SAE) and measure **feature overlap (Jaccard index)** between active latent indices for $\text{AXIS}_3$ (*Raudra*) and $\text{AXIS}_7$ (*Karuṇā*) versus a 1D scalar negative-sentiment baseline.

* **Primary Hypothesis ($H_{\text{ortho}}$):** Pre-RLHF base checkpoints preserve significantly lower cross-axis SAE feature overlap between *Raudra* and *Karuṇā* than preference-tuned checkpoints, confirming that scalar RLHF induces geometric collapse across distinct affective vectors.
* **Falsification Criterion:** $H_{\text{ortho}}$ is falsified if base and RLHF-tuned models exhibit statistically indistinguishable pairwise cosine distortion ($\Delta \|S^{(l)} - S^{\text{ideal}}\|_F < 0.05$) and identical SAE latent overlap.

---

## 3. Concrete Ecosystem Recommendations

1. **Maintain `sutra-abacus` as a < 50 KB Pedagogical & Contemplative Control:**  
   Keep `sutra-abacus` free of heavy dependencies so it serves as an accessible teaching instrument linking **Sprint 1** (`zen-acoustic-thoughtboard` sub-680 Hz `RationalPq` synthesis) and **Sprint 4** (`ndh-mimeograph-engine-lite` zero-float Tracery grammars).
2. **Execute the SAE Orthogonality Probe Inside `epistemic-substrate-lab`:**  
   Reuse the existing `Aitchison clr` ($z - \bar{z}$) and `Pythia-1.4B` 16k SAE harness in `epistemic-substrate-lab` rather than building a duplicate inference pipeline.
3. **Cross-Link Interoperable Primitives:**  
   Standardize the Q16.16 `RasaAxis` lookup table (`65536`, `46341`) and sub-680 Hz Just Intonation ratios across `sutra-abacus` and `zen-acoustic-thoughtboard` so both interfaces share identical deterministic coordinates.

---

## References

1. Hedling, B. S. (2026). *Epistemic Substrate Lab (v1 – v9.1): Zero-Sorry Lean 4 Proofs, Julia Riemannian Geometry, and Cellular Sheaf Repair*. GitHub: `Borealiscodes/epistemic-substrate-lab`.
2. Hedling, B. S. (2026). *sutra-abacus (v0.3.0): Deterministic Qualia-Zero Mock LLM & Meru–Navarasa Lotus Lattice*. GitHub: `Borealiscodes/sutra-abacus`.
3. 8b-is Sovereign AI Lab. (2026). *ayeOS (v0.4.0) & kin.8b.is (v0.9.0): Zero-Float Bare-Metal Rust & Ternary Inference Spine*. GitHub: `8b-is/ayeos`, `8b-is/kin.8b.is`.
4. Flyxion / Standard Galactic. (2026). *Corpus Engine: Representational Sufficiency & Provenance Without Ownership*. GitHub: `standardgalactic/corpus-engine`.
5. Abhinavagupta. *Abhinavabhāratī* (Commentary on Bharata Muni's *Nāṭyaśāstra*).
