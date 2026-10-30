# Repeated Type-Row Labels

Issue #188 has complete local acceptance on 2026-10-31; remote publication and
integration remain pending. Baseline commit `224541bc` has audited runtime
agreement 326/340; the complete remeasurement reaches 327/340.
The governing contracts are [rows and records](../../design/frontend/type-system/rows-and-records.md),
[primitive relations](../../design/frontend/type-system/prim.md),
[D-01](../../design/D-01-frontend-and-ir-boundaries.md), and the
[open-record backend](../../design/backend/fp/open-records.md).

## Baseline and native observations — 2026-10-30

`/tmp/psrs-row-multiplicity-diagnosis-before.json` records unchanged official
`passing/DuplicateProperties.purs` failing at P5 `TypesDoNotUnify`, with no
operational failure. `signature.rs::elaborate_row_fields` rejects later
same-label entries and skips elaborating their types. Bare row and record
syntax share this owner. Existing inference normalization and primitive
alignment already retain occurrences in nested row extensions.

The maintained `upstream::row_multiplicity` tests now cover 27 native
PureScript 0.15.16 comparisons. Flat repeated rows, record shorthand, explicit
`Record`, nested-to-flat equality and `Row Symbol` entries are accepted.
Distinct labels can reorder, but equal-label swaps and dropped occurrences
reject with `TypesDoNotUnify`. An invalid second field reports
`KindsDoNotUnify`. Literal/update duplicates report `DuplicateLabel`.
`Nub` selects the first entry, `Union` and `RowToList` preserve stable repeated
entry order, open-tail extraction succeeds and rigid-tail erasure rejects.

Repeated record patterns infer repeated row entries: a single-entry caller
rejects with `PropertyIsMissing`. When checking a known repeated record type,
field binding uses its first same-label type, including for a later pattern.
The native linter treats logical occurrences as independent coverage columns;
it does not prove runtime correlation of repeated tests of the same property.
The coverage comparison has no native or local warnings.

The expected-type update path is a separate native rule. Official
`TypeChecker/Types.hs::check' ObjectUpdate` replaces targeted expected entries
with unknowns, introducing one unknown per update; `infer' ObjectUpdate`
instead retains the inferred residual tail. A closed expected result repeating
an updated label can therefore reject with `AdditionalProperty`, and a rigid
open variant with `TypesDoNotUnify`, while an inferred update preserves the
residual occurrence. Both rejection cases are maintained comparisons. A failed
base check stops the update rather than generating a misleading second error.

The original 14-case baseline differential was two passing and twelve failing
comparisons. Exact-source probes are retained under
`/tmp/psrs-row-multiplicity-native/`; the 26-case focused run is
`/tmp/psrs-row-multiplicity-v8.log`; all 27 maintained comparisons pass in the
final workspace validation recorded below.

## Implementation

The common type-row elaborator retains and elaborates all occurrences.
THIR record matching uses the same stable alignment and residual-tail contract
as bare rows, with field subsumption for records and invariant nominal
arguments. Core record matching consumes its existing shared row relation.
Record literals, updates and patterns retain their operation-specific rules.

Core retains complete logical row types and supplies
`record_projection_fields`, the first observable field per label. P8 product
planning, conversions, projections, record-pattern realization and ABI mapping
consume that shared view. They do not rewrite the semantic type to a map.
Literal/dictionary construction still checks unique declared fields; ordinary
record references no longer pass through class dictionary uniqueness checks.
A closed immutable update reads untouched fields from the source layout and
constructs its result layout, including when the updated field changes physical
representation. Open updates keep the existing labelled-storage owner.

Shared coverage expansion retains each same-label pattern occurrence in a
separate logical column, matching the native linter's approximation. Actual
backend product-pattern specialization retains every binder and refutable test
while projecting each physical field once. Independent coverage columns are
not a claim that contradictory repeated tests can match at runtime.

## Focused source and execution evidence

`/tmp/psrs-row-multiplicity-runtime-v10.log` has six passing driver tests,
including six mandatory Wasmtime executions, all exit 42:

- Full occurrence types survive THIR and Core, including distinct repeated
  field types; a full record parameter survives direct Core lowering and has
  a one-label projection view without losing its second logical occurrence.
- Imported aliases and successive row extractions actually execute.
- Repeated bindings both remain available, and a contradictory repeated test
  in the first branch falls through to the correct second branch.
- Type-changing updates execute with repeated closed rows, repeated rows passed
  through a generic open-tail function, and ordinary records. Values assert
  the new String field, preserved unrelated field and unchanged original Int.

Repeated-record runtime inputs use the existing `Unsafe.Coerce` contract to
introduce homogeneous shadowed type entries over a matching first-field
representation. They do not fabricate compiler evidence or use an invalid
single-occurrence caller as proof. Earlier `runtime-v3` successes used that
incorrect caller and are superseded. The later failed probes exposed real P8
layout and type-changing update defects; current focused evidence is v10.

## Requirement-to-evidence review

| ID | Requirement | Current evidence |
| --- | --- | --- |
| RM-01 | Retain every logical occurrence and check all types/kinds | Native flat/nested/record/Symbol, bad-second-kind, ordering and drop tests; direct THIR/Core inspection |
| RM-02 | Preserve substitution and rigid/open tails across imports | Native open-strip/rigid-tail and primitive relations; imported alias extraction executes |
| RM-03 | Keep operation-specific diagnostic and checking rules | Literal/update `DuplicateLabel`, pattern missing-occurrence/first-type and expected-update rejection comparisons |
| RM-04 | Discharge shadowed fields only at explicit storage projection | Core full-type versus projection inspection; common P8 storage/ABI consumers; unchanged dictionary checks |
| RM-05 | Preserve all repeated pattern tests/bindings | Native coverage comparison, direct coverage engine test and two executed repeated-pattern programs |
| RM-06 | Keep source/result layouts distinct for immutable updates | Three executed update variants observe new type, preserved field and original value |
| RM-07 | Preserve workspace/frontend agreement | Full serial v2: 2532 passed, zero failed, seven ignored across 79 targets; formatting, Clippy and release L1–L5/roles pass |
| RM-08 | Recover unchanged official program and audit full runtime gate | Complete matching diagnosis, focused official execution and terminal 365-root input/regression audit pass; 327/340 with no loss |

## Serial validation and official recovery

Validation v1 completed all 79 workspace targets with 2530 passing, one
failing and seven ignored tests; its compiler inputs stayed unchanged. The
sole failure was an old `records` assertion expecting duplicate-type rejection.
The exact native source instead reports `PropertyIsMissing` at its
single-occurrence caller; after v1 terminated that assertion was corrected and
a 27th maintained comparison was added.

Serial v2 terminates successfully with unchanged compiler/fixture inputs:
**2532 passed, zero failed and seven ignored across 79 mandatory-runtime
workspace targets**. Formatting and all-target workspace Clippy with warnings
denied pass. All release frontend boards pass: L1 904/908, L2 failing 76/76 and
passing 409/413, L3 50/50, L4 65/65, L5 101/101 and roles 12/12. Evidence is
`/tmp/psrs-row-multiplicity-validation-v2/`; the earlier failed run is not
represented as passing acceptance.

The frozen suite SHA-256 is
`c7029cdafab6162f8110ecd77218a0b7b591be555a542ee32650ba0e55ab2bd6`;
the CLI SHA-256 is
`9da5f2174459f8126f194aac27c372645192092dea9fec18db85526e451b9eae`.
Unchanged official `DuplicateProperties.purs` now compiles, validates and
executes, exit zero with stdout `Done`: **1/1**, 23.889 seconds for the bounded
focused inventory. `/tmp/psrs-row-multiplicity-diagnosis-audit.json` verifies
identical complete before/after input fingerprints: P5 `TypesDoNotUnify`
becomes completed frontend/backend/component validation without diagnostics.
The before trace groups the frontend, so an inner last completed stage and a
canonical earliest artifact difference remain unobserved.

The complete frozen 365-root bounded run terminates zero in **1721.267 seconds**:
**327/340** agree, all exiting zero. It recovers only unchanged
`DuplicateProperties.purs` against 326/340, with no lost agreement or changed
residual failure observations. All 25 FFI exclusions remain identical. The
remaining 13 are six P5 typecheck, three P5 kind check, two P0 lex,
`TCOMutRec`'s assertion trap and `BigFunction` without a compiler verdict after
allocation failure under its unchanged compiler-only 8 GiB bound.

`/tmp/psrs-row-multiplicity-runtime-full/terminal-status.json` records the
actual runner exit. Its `acceptance-audit.json` verifies all 365 roots, 439
corpus sources, 1243 compiler inputs, six separate validation fixtures and 483
locked library payloads against archived inputs and the current checkout.
The corpus, library and four-worker compiler/guest/stack bounds are unchanged
from accepted 326/340. GitHub Corpus cases is zero after actual official
execution, verified by read. Runtime output is recorded, not compared with
upstream goldens. README/D-04 publish the new measurement only after this audit.

The corpus has no non-FFI `DuplicateLabel` annotation case; native comparisons
establish that diagnostic's behavior without claiming extra corpus coverage.
Local topic acceptance is complete; the broader runtime gate and goal remain
open. Final Git-blob verification is retained separately from the source review.
