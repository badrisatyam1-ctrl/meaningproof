# Supply chain use case: product data between two systems

Status: written specification of the first validation wedge. Examples are synthetic. No customer data, interviews or pilots exist. Nothing here claims GS1 or UCUM conformance.

## Problem statement (hypothesis, not yet validated)

Product master data moves between systems (for example ERP to Product Information Management, or supplier catalog to retailer catalog). Mappings change units, field names and types. Defects that keep the data well-formed, such as a weight left in kilograms in a gram field, a GTIN that lost its leading zero, or a case quantity changed, may pass structural validation. The use case tests whether a declared, per-attribute contract can detect such defects, with explanations, without writing code or SQL for each attribute.

## Scope of the checks

Field-level semantic preservation under an explicit contract. Not in scope:

- GTIN structure or check-digit validation, GS1 code lists, GPC classification validity. A GTIN that is invalid in both systems and identical passes. (Tested: `preserved_but_invalid_gtin_is_not_detected_by_design`.)
- UCUM or any unit registry. Conversion factors are stated in the contract; the engine does not know that kg and g are related.
- Currency conversion, relationships between attributes (reserved, always INDETERMINATE).
- Record matching. The CLI compares one source document with one target document; matching products across systems and batch execution are outside the current tool.
- Input formats other than JSON.

## Public research scope: implemented versus proposed

| Topic | Status |
|---|---|
| Product identity (SKU, other identifiers) as exact, type-preserving strings | Implemented (identity rule) |
| GTIN field preservation (including leading zeros) | Implemented as preservation only |
| GTIN structure, check digit, GS1 prefix validity | Not supported; no GS1 conformance is claimed |
| Net and gross weight, product dimensions, with declared exact factors | Implemented (quantity rule) |
| Unit labels carried in data and checked against the contract | Implemented |
| UCUM or other unit registry, dimensional analysis | Not supported; proposed research |
| Pack size and case quantity as exact integers | Implemented (identity rule) |
| Relationships between attributes (for example net weight not above gross weight, case contains N units) | Reserved rule kind; INDETERMINATE |
| Classification codes preserved exactly | Implemented as preservation only; GPC validity not checked |
| Attribute renaming and mapping | Implemented through source and target pointers |
| Batch comparison, record matching across systems | Not supported |
| Input formats other than JSON (CSV, XML, GS1 messages) | Not supported |
| Real-world incidents, practitioner validation | None yet; open for contribution via the testing program and interviews |

## Attributes and rules in the example contract

`examples/supply-chain/contract.json` (ERP source, PIM target):

| Rule id | Kind | Source to target | Declared meaning |
|---|---|---|---|
| sku-preserved | identity | `/sku` to `/product_id` | Exact string equality. Case, whitespace and Unicode form matter. |
| gtin-preserved | identity | `/gtin` to `/gtin` | Exact equality including type. A JSON integer does not equal a string, so a lost leading zero fails. |
| net-weight | quantity | `/net_weight` (kg) to `/net_weight_g` (g) | target = source x 1000 exactly; unit labels in the data must be kg and g. |
| gross-weight | quantity | `/gross_weight` (kg) to `/gross_weight_g` (g) | Same as net weight. |
| width | quantity | `/width` (mm) to `/width_cm` (cm) | target = source x 0.1 exactly. |
| units-per-case | identity | `/units_per_case` to `/case_quantity` | Exact equality including JSON type. |
| category-code | identity | `/category_code` to `/category_code` | Exact string equality. |

All rules are required and non-nullable. A missing or null target value is a FAIL. No tolerance is applied. Rounding is explicit per rule and is `none` in this contract.

## Expected outcomes

The expectations were written from the rules above before the corresponding tests ran. Source: `examples/supply-chain/source.json`.

| Target file | Origin | Expected headline | Rule outcomes other than PASS |
|---|---|---|---|
| pass | synthetic | PASS | none |
| pass-equivalent-formatting | synthetic | PASS | none (`2500.0`, `2750.00`, `12.0` equal the converted values) |
| fail-sku-changed | synthetic seeded | FAIL | sku-preserved FAIL |
| fail-sku-case-changed | synthetic seeded | FAIL | sku-preserved FAIL |
| fail-gtin-leading-zero-lost | synthetic seeded | FAIL | gtin-preserved FAIL (integer typing) |
| fail-gtin-digits-transposed | synthetic seeded | FAIL | gtin-preserved FAIL |
| fail-net-weight-unconverted | synthetic seeded | FAIL | net-weight FAIL (`2.5` in a gram field) |
| fail-net-weight-unit-label | synthetic seeded | FAIL | net-weight FAIL, reason UNIT_MISMATCH |
| fail-gross-weight-1000x | synthetic seeded | FAIL | gross-weight FAIL |
| fail-net-weight-drift | synthetic seeded | FAIL | net-weight FAIL (`2499.99`) |
| fail-pack-size-wrong | synthetic seeded | FAIL | units-per-case FAIL |
| fail-pack-size-as-string | synthetic seeded | FAIL | units-per-case FAIL (type change is a defect under this contract) |
| fail-width-unconverted | synthetic seeded | FAIL | width FAIL |
| fail-category-changed | synthetic seeded | FAIL | category-code FAIL |
| fail-missing-net-weight | synthetic seeded | FAIL | net-weight FAIL, TARGET_VALUE_ABSENT |
| fail-null-gross-weight | synthetic seeded | FAIL | gross-weight FAIL, NULL_MISMATCH |
| fail-multiple-defects | synthetic seeded | FAIL | sku-preserved and net-weight FAIL |
| error-weight-decimal-comma | synthetic seeded | ERROR | net-weight ERROR (`2,500` is not a valid decimal) |
| mixed-fail-and-error | synthetic seeded | FAIL | sku-preserved FAIL, net-weight ERROR |
| error-weight-json-float | synthetic seeded | ERROR | input rejected (JSON number with a fraction) |
| error-duplicate-key | synthetic seeded | ERROR | input rejected |
| error-truncated | synthetic seeded | ERROR | input rejected |
| contract-unsupported with pass | synthetic | INDETERMINATE | reserved `relationship` rule |

Every row is `synthetic`. None is a customer incident or a partner-confirmed defect; those categories are empty until a pilot provides them.

## Design decisions that need practitioner review

- Is a case quantity of `"12"` instead of `12` a defect, or a harmless typing difference? The contract treats it as a defect; a different contract could declare otherwise only if the engine supported type coercion, which it does not.
- Is a SKU comparison that is case-sensitive and normalization-free what practitioners expect?
- Are exact factors without registry validation acceptable, or do practitioners expect UCUM or GS1 units of measure code lists?
- Does a headline FAIL with an ERROR rule inside it (see the design note) suit their pipelines?
