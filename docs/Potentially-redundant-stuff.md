# Deterministic Sidecars, Explicit Abstention Gates, and Orthogonal Affective Coordinates: Empirical Research Directions Beyond Black-Box Language Models

**Author:** Borealis S. Hedling  
**Affiliation:** Independent Edge Systems & Cognitive Geometry Research (County Dublin, Ireland)  
**Date:** December 2026  
**Repository Specimen:** `Borealiscodes/sutra-abacus` (`v0.3.0`, $\text{FP\_OPS} = 0$)  
**Canonical Lineage:** *Epistemic Coevolution, Statutory Friction, and Sovereign Edge Governance* (`DOI: 10.5281/zenodo.24149283`)  

---

## Abstract

Contemporary large language models (LLMs) exhibit high surface fluency paired with structural opacity, floating-point non-determinism across hardware backends, and systematic over-confidence when confronted with missing or contradictory evidence. Conversely, purely symbolic or rule-based automata (`sutra-abacus v0.3.0`) achieve bit-for-bit determinism ($\text{FP\_OPS} = 0$), sub-$50\text{ KB}$ edge footprints, and explicit `UNESTABLISHED` abstention boundaries, but lack open-domain semantic generalization.

Rather than treating deterministic clockwork and neural representation learning as mutually exclusive paradigms, this paper outlines a formal research agenda for **hybrid neuro-symbolic sidecar architectures**. Using `sutra-abacus` as a zero-float control specimen, we define four concrete, falsifiable engineering directions: (1) wrapping open-weight transformers with Q16.16 deterministic abstention and provenance gates; (2) benchmarking multi-axis orthogonal affective coordinates (*Navarasa* radial geometry) against scalar sentiment probes in sparse autoencoder (SAE) feature disentanglement; (3) formalizing cellular sheaf coboundary checks ($H^1 \neq 0$) to detect multi-source retrieval contradictions without LLM-as-a-Judge circularity; and (4) establishing transparent methodological standards for human-directed, AI-assisted exploratory software engineering.

---

## 1. Introduction: The Control-Specimen Methodology

In experimental systems engineering, a **control specimen** isolates structural invariants by stripping away confounding complexity. `sutra-abacus` (`v0.3.0`) was constructed as a deliberately constrained, *Qualia-Zero* state machine: it executes exclusively in signed Q16.16 fixed-point arithmetic ($\text{FP\_OPS} = 0$), requires zero external dependencies, projects utterances onto a nine-fold radial lattice centered on a stationary reference origin (**Śānta**, $(0,0)$), and halts with an `UNESTABLISHED` flag whenever an input presupposes machine consciousness or lacks local grounding.

While a rule-based grammar loom cannot substitute for dense statistical language modeling, its architectural primitives address well-documented failure modes in modern neural pipelines:
1. **Hardware & Kernel Non-Determinism:** Floating-point reductions (`f16`/`bf16`/`f32`) vary across GPU/CPU execution paths, undermining reproducible auditing.
2. **Sycophantic Smoothing & Hallucinated Consensus:** Post-training reward models penalize abstention, inducing models to fabricate smooth continuations over evidentiary gaps.
3. **Scalar Sentiment Collapse:** Compressing multidimensional human context onto a 1D polarity axis $[-1, 1]$ conflates distinct epistemic postures (e.g., grief, moral boundary-setting, and threat vigilance).

Below, we formalize four future research directions that port these deterministic guarantees into open-weight neural systems.

---

## 2. Direction I: Deterministic Q16.16 Governance Sidecars for Open-Weight LLMs

### 2.1 Architectural Decoupling
Rather than relying solely on opaque internal weights to enforce epistemic restraint, an open-weight model $\mathcal{M}_\theta$ (e.g., `Qwen2.5-0.5B` or `Pythia-1.4B`) can be paired with an external, `#![no_std]` fixed-point sidecar $\mathcal{G}_{\text{Q16}}$ operating prior to decoding and post-retrieval:

$$\mathcal{Y} = \mathcal{G}_{\text{Q16}}\Big(\mathcal{M}_\theta(\mathcal{X} \mid \mathcal{C}_{\text{retrieved}}),\; \mathcal{M}_{\text{manifest}}\Big)$$

where $\mathcal{M}_{\text{manifest}}$ is a cryptographically signed (Ed25519 / SHA-256) context ledger.

### 2.2 Formal Abstention Invariant (`UNESTABLISHED` Gate)
Let $R_{\text{witness}}(\mathcal{X}, \mathcal{C}_{\text{retrieved}}) \in \mathbb{Z}_{16.16}$ denote an integer lexical-structural recall score over verified primary documents, and let $\tau_{\min}$ be a hard statutory threshold. We define the deterministic abstention invariant:

$$R_{\text{witness}}(\mathcal{X}, \mathcal{C}_{\text{retrieved}}) < \tau_{\min} \implies \mathcal{Y} \equiv \texttt{UNESTABLISHED}$$

* **Hypothesis 1 ($H_1$):** Enforcing a zero-float pre-generation recall gate reduces unsupported factual extrapolation on out-of-distribution civic and legal queries by $>85\%$ compared to prompt-only abstention instructions, with $< 2\text{ ms}$ latency overhead on constrained ARM64 edge CPUs.
* **Falsification Criterion:** $H_1$ is falsified if deterministic gating produces false-abstain rates exceeding $20\%$ on queries whose answers are entailed via multi-hop synonymy absent from exact token manifests.

---

## 3. Direction II: Orthogonal Affective Probes in Mechanistic Interpretability

### 3.1 Beyond 1D Polarity in Residual Streams
Standard interpretability probes and steering vectors frequently extract a single "sentiment" or "refusal" direction $\mathbf{v}_{\text{scalar}} \in \mathbb{R}^{d_{\text{model}}}$. In `sutra-abacus`, affective states are represented as eight directional basis vectors $\mathbf{u}_k \in \mathbb{Z}_{16.16}^2$ ($k \in \{1, \dots, 8\}$) radiating at $45^\circ$ intervals from the zero-point origin $\mathbf{e}_0 = (0,0)$ (*Śānta*).

### 3.2 Experimental Protocol on Open Weights
To test whether classical radial taxonomies correspond to separable geometric features in transformer residual streams $\mathbf{h}^{(l)} \in \mathbb{R}^{d_{\text{model}}}$ at layer $l$:

1. **Contrastive Activation Extraction:** Construct balanced synthetic datasets $\mathcal{D}_k$ for each axis $\text{AXIS}_k$ ($k=1 \dots 8$) and neutral origin $\mathcal{D}_0$ (*Śānta*), controlling for sentence length and syntactic structure. Compute mean difference vectors:
   $$\mathbf{v}_k^{(l)} = \mathbb{E}_{x \in \mathcal{D}_k}[\mathbf{h}^{(l)}(x)] - \mathbb{E}_{x \in \mathcal{D}_0}[\mathbf{h}^{(l)}(x)]$$
2. **Pairwise Orthogonality & Angular Preservation:** Compute the $8 \times 8$ cosine similarity matrix $S_{ij}^{(l)} = \cos(\mathbf{v}_i^{(l)}, \mathbf{v}_j^{(l)})$ across pre-RLHF base models versus post-RLHF aligned checkpoints.
3. **Sparse Autoencoder (SAE) Feature Disentanglement:** Evaluate whether conditioning SAE feature attribution on $\mathbf{v}_k^{(l)}$ isolates distinct latent features for *Raudra* (righteous confrontation, $\text{AXIS}_3$) versus *Karuṇā* (grief/compassion, $\text{AXIS}_7$) versus *Bhaya* (vigilant caution, $\text{AXIS}_6$), which scalar negative-sentiment probes conflate.

* **Hypothesis 2 ($H_2$):** Base pre-trained transformers exhibit higher pairwise angular separation between $\mathbf{v}_3^{(l)}$ (*Raudra*) and $\mathbf{v}_7^{(l)}$ (*Karuṇā*) than RLHF-tuned checkpoints, where reward optimization collapses high-arousal negative vectors toward a shared refusal subspace.
* **Falsification Criterion:** $H_2$ is falsified if $S_{3,7}^{(l)}$ shows no statistically significant increase ($p > 0.05$) following preference fine-tuning across middle-to-late transformer layers.

---

## 4. Direction III: Cellular Sheaf Cohomology ($H^1 \neq 0$) for Retrieval Contradiction Detection

### 4.1 Replacing Circular "LLM-as-a-Judge" Pipelines
Modern retrieval-augmented systems often employ a secondary neural model to verify whether retrieved passages contradict one another—introducing non-determinism, circular bias, and prohibitive compute cost on edge hardware.

In `sutra-abacus v0.3.0`, co-activation of distinct affective or evidentiary axes triggers a topological tension flag ($H^1 \neq 0$) rather than averaging vectors toward zero. Generalizing this to multi-document retrieval, let $\mathcal{K}$ be a simplicial complex whose vertices $v_i$ represent retrieved primary records and edges $e_{ij}$ represent shared entity-temporal keys. Assigning local attribute stalks $\mathcal{F}(v_i)$ and restriction maps $\rho_{v_i \to e_{ij}}$, the first coboundary operator $\delta^0$ measures local consistency:

$$(\delta^0 s)_{e_{ij}} = \rho_{v_j \to e_{ij}}(s_j) - \rho_{v_i \to e_{ij}}(s_i)$$

When closed cycles of records fail to admit a global consistent section ($\ker \delta^1 / \operatorname{im} \delta^0 = H^1(\mathcal{K}; \mathcal{F}) \neq 0$), the sidecar flags an explicit structural conflict rather than synthesizing a smoothed compromise.

* **Hypothesis 3 ($H_3$):** Integer-valued cellular sheaf coboundary checks over structured metadata stalks detect temporal and attributional contradictions across multi-document corpora with $100\%$ determinism and $< 100\text{ KB}$ memory footprint.
* **Falsification Criterion:** $H_3$ is falsified if schema extraction noise on unstructured text produces coboundary false-positive rates exceeding $15\%$ without manual ontology curation.

---

## 5. Direction IV: Methodological Transparency in Human-Directed AI Co-Creation

A secondary contribution of the `sutra-abacus` experiment concerns **epistemic hygiene in AI-assisted research and creative coding**. Contemporary discourse around generative AI frequently polarizes into uncritical anthropomorphism on one hand and dogmatic exclusion of all AI-assisted workflows on the other.

We propose three verifiable norms for exploratory systems research:
1. **Explicit Tool Attribution Without Personification:** Documenting LLM assistance (e.g., syntax debugging, boilerplate generation, or structural drafting) transparently in repository manifests while maintaining a strict *Qualia-Zero* boundary—assigning authorship, architectural direction, and ethical accountability exclusively to the human maintainer.
2. **Deterministic Verification Gates:** Requiring all AI-assisted code artifacts to pass independent, deterministic verification suites (`cargo test`, symbol-level `FP_OPS = 0` binary audits, static syntax checks) prior to release.
3. **Edge-Accessibility Preservation:** Ensuring that AI-assisted prototyping yields compact, self-contained artifacts runnable offline on modest consumer hardware without ongoing cloud dependencies.

---

## 6. Conclusion

Satirical or minimalist control specimens serve a vital role in systems engineering: by stripping away statistical fluency and anthropomorphic theater, they expose which properties—bit-for-bit determinism, explicit abstention, multi-axis state geometry, and inspectable provenance—actually require rigorous engineering. Combining `#![no_std]` fixed-point sidecars with open-weight neural models offers a practical, testable path toward verifiable, low-power, and human-centered AI systems.

---

## References

1. Bharata Muni. *Nāṭyaśāstra* (Chapters VI–VII: *Rasādhyāya* and *Bhāvādhyāya*).
2. Abhinavagupta. *Abhinavabhāratī* (Commentary on the *Nāṭyaśāstra*).
3. Hansen, J., & Ghrist, R. (2019). *Toward a Spectral Theory of Cellular Sheaves*. Journal of Applied and Computational Topology, 3(4), 315–358.
4. Elhage, N., et al. (2022). *Toy Models of Superposition*. Transformer Circuits Thread.
5. Templeton, A., et al. (2024). *Scaling Monosemanticity: Extracting Interpretable Features from Claude 3 Sonnet*. Anthropic.
6. Hedling, B. S. (2026). *Epistemic Coevolution, Statutory Friction, and Sovereign Edge Governance*. Zenodo. `DOI: 10.5281/zenodo.24149283`.
7. Hedling, B. S. (2026). *sutra-abacus v0.3.0: Deterministic Qualia-Zero Mock LLM & Navarasa Q16.16 Lattice*. GitHub: `https://github.com`.
