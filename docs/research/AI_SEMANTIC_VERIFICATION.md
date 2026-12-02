# AI semantic verification: research scope

Status: research notes only. No AI component exists, none is planned for the current verifier core, and nothing here is a product claim. All statements about usefulness are hypotheses.

## Boundary

Preserving meaning between a source and its transformation is different from establishing that the source is true. A summary can preserve a false source faithfully. MeaningProof's question is whether a stated relationship between two artifacts holds, not whether either artifact describes the real world. Any future AI-related work keeps this limit explicit.

The current engine is deterministic, rule-based and offline. A language-model judge would be neither deterministic nor reproducible in the same sense. If such components are ever explored, they must not be mixed into the deterministic core: their outputs would be evidence supplied to a rule, labelled as probabilistic, and never able to turn FAIL or INDETERMINATE into PASS on their own.

## Candidate problems (hypotheses to examine)

| Problem | Question | Notes |
|---|---|---|
| Source-to-summary meaning preservation | Does a summary keep the conditions, quantities and qualifiers that matter? | Needs a definition of "critical" per domain, declared in advance |
| Claim-to-evidence mapping | Is every claim in an output linked to a passage in an identified source? | Verification of a mapping is easier than discovering it |
| Unsupported claim detection | Which claims have no supporting evidence in the provided sources? | Absence of evidence in the provided sources is not falsity |
| Critical omission detection | Which declared-critical items from the source are missing from the output? | Requires an explicit checklist or structured source |
| Contradiction detection | Does the output state something the source contradicts? | Natural-language inference is error-prone |
| Evidence provenance | Where did each evidence item come from, and was it altered? | Overlaps with existing provenance standards; see below |

## Research questions

1. Which parts can be reduced to deterministic checks on structured data (for example required fields, numeric values and units cited in a summary), and which cannot?
2. What is the minimal structured declaration (a contract) a domain expert would write to make a summary checkable?
3. How should probabilistic evidence be represented so a verifier can report INDETERMINATE honestly?
4. What can be validated with human-labelled evaluation sets, and how are annotation disagreement and bias handled?
5. Which existing work already covers this (evaluation frameworks, entailment datasets, provenance standards such as W3C PROV, signed-statement standards such as in-toto and SCITT)? Overlap must be documented before any new mechanism is proposed.

## How to contribute

Open a protocol or research proposal issue. Useful contributions: literature reviews with sources, small hand-labelled evaluation sets built from public documents (no confidential data), critiques of the boundary above, and examples where rule-based checks suffice. Do not submit model-generated text as evidence of correctness.

## Out of scope

Implementing a model, calling hosted AI services from the core, claiming hallucination detection, or measuring factual accuracy.
