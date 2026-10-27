# Checked instantiation of bare row arguments

Measured on 2026-10-07.

## Contract and change

Core's checked type relation owns declaration instantiation and the residual
row substitutions consumed by local-row materialization. A row beneath a nominal
constructor, such as `Proxy (y :: Int | r)`, is invariant but still matches by
label. Distinct label order is irrelevant; duplicate bare-row labels retain
their occurrence order. Closed and rigid rows cannot absorb unmatched fields.

Previously Core compared bare `RowExtend` nodes positionally, although record
rows already had a residual relation and P5 accepted the nominal argument.
The inferred nested `Union` use consequently failed at P7 when `y` moved behind
`a` and `b` in the concrete row. Both invariant and subsumption entry points now
delegate bare rows to the shared row relation. Record-specific duplicate checks
stay at the record boundary. Residual field equality also uses the shared
invariant relation, including nested nominal row arguments.

The matcher retains a checked residual even when no arena node represents it.
No verifier check was bypassed, and no Union-specific backend conversion was
added. Tests verify reordered fields, duplicate-label occurrence order,
consistent repeated residuals, nested row fields, rigid-tail rejection,
missing-field rejection, and incompatible field types.

## Evidence

The baseline is HEAD `11db1757c20b76b5231e033395f000714f279baa` with the preceding
WIT payload repair in the working tree. The locked package remains revision
`01d6cd406cdce68a7ea1ec4c26a44793ead34571`, fingerprint
`fnv1a64-v1:b2890fecd9c42aa3`.
`core-row-instantiation-observations.json` records the comparable single-file diagnosis and
the executed Wasm artifact separately.

| Check | Baseline | Result |
| --- | --- | --- |
| Nested Union diagnosis | P7 Core type/context mismatch, span 476–482 | Compilation accepted |
| Nested Union Wasmtime execution | Blocked at Core verification | Exit 42, empty stdout/stderr |
| `prim_row` integration tests | Nested execution failed | 12 passed |
| Core unit and optimizer tests | Existing cases | 87 passed |
| Rank-N source/runtime tests | Existing cases | 2 passed |
| Cross-declaration runtime tests | Existing cases | 9 passed |

The complete fixture is `tests/prim_row/deferred_execution.rs::SOURCE`.
Its inferred constraint requires `Union (y :: Int | left) right output`; `main`
instantiates it with `left = (a :: Int)`, `right = (b :: Boolean)`, and the
three-field output. The test requires Wasmtime when `PSRS_REQUIRE_WASMTIME=1`.

```sh
cargo test -p psrs-core --lib
PSRS_REQUIRE_WASMTIME=1 cargo test -p psrs-driver --test prim_row
PSRS_REQUIRE_WASMTIME=1 cargo test -p psrs-driver --test rank_n
PSRS_REQUIRE_WASMTIME=1 cargo test -p psrs-driver --lib declaration_calls::
```

The preceding WIT payload fix is checked separately with the 146 WASI driver
tests. Formatting, source layout, and workspace clippy are integration checks;
the full workspace test suite was omitted by the user's explicit instruction.

## Direct residual evidence and scoped exits (2026-10-27)

This #184 slice removes an arena-wide representation lookup from Core's
authoritative checked type relation. The integrated baseline is the audited
320/340 checked-instance board. No replacement scoreboard is claimed yet.

### Baseline and owner

The independent #183 Eq/Ord record candidate exposes a later P7 blocker in
official `DerivingTraversable.purs`. The complete-support runtime path exceeds
its unchanged 110-second outer bound, although ordinary imports-mode diagnosis
compiles in 28.091 seconds. Temporary probes observe 4182 linked declarations
and 1229072 type nodes. Scope verification completes in 0.510 seconds; expression
verification reaches `main` after the preceding declarations in 6.864 seconds.
Individual `eqRec`, `eqRowCons` and `eqRowNil` scheme checks take 90–155 ms
despite only 29–100 checked relation steps.

`verify/types/matching/rows.rs::assign_row` searches every type node for an
existing row matching a solved residual. The optional lookup reconstructs rows
through `row_fields`, including unrelated types. The existing `RowInstantiation`
already represents the complete residual without an arena node. P7 checking
owns that evidence; CC consumers use its fields and tail through the checked
instantiation API.

### Implementation contract

Row solving records the residual directly, after the existing occurs check,
repeated-variable consistency check and tail classification. It preserves field
type identities, stable duplicate-label occurrence order and the complete tail.
No type relation, support visibility rule or runtime/compiler bound is relaxed.

Removing the lookup makes row residuals common where an ordinary replacement
previously happened to be available. A focused regression first reproduces an
incomplete quantifier exit: ordinary replacements were released but residuals
remained. Both subsumption and invariant instantiation now use one exit operation
that clears every temporary binder's flexible flag, replacement and residual.

### Evidence

- `shared_quantified_row_fields_have_independent_instantiations` checks two
  uses of a shared `forall` row type at different concrete rows and verifies that
  no residual evidence escapes. It passes on the old representation lookup,
  fails when only that lookup is removed, and passes with the complete exit.
- `row_evidence_agrees_with_or_without_an_existing_residual_node` checks that
  arena availability does not change the retained row evidence.
- Existing Core tests cover absent residual nodes, nominal row arguments,
  repeated-variable disagreement, rigid tails, occurs checks, nested rows and
  duplicate-label occurrence order.

### Validated Core-only checkout

Required-runtime workspace validation exits zero: 79 targets, 2430 passed,
zero failed and seven ignored. Formatting and Clippy with warnings denied pass.
Logs are `/tmp/psrs-row-residual-workspace.log` and
`/tmp/psrs-row-residual-clippy.log`; the parsed validation summary is
`/tmp/psrs-row-residual-workspace-validation.json`.

An independent #183 source overlay with this Core fix executes both official
programs under the unchanged 110-second outer, ten-second guest and
524288-byte engine-stack limits. `DerivingTraversable` exits zero with observed
first output `Done` in 31.28 seconds; `DerivingFunctor` does likewise in
26.90 seconds. These are focused observations, not general timing guarantees.
Logs are `/tmp/psrs-row-residual-traversable.log` and
`/tmp/psrs-row-residual-functor.log`. The frozen consumer executable's SHA-256 is
`06fe3fdd1413996687850178c7feadcf279cf2d5c54dd0bb3c4cd02dd7ed985b`.

The #183 code remains outside this Core-only checkout. A replacement full-board
measurement belongs to the combined integrated candidate; the formal board
stays 320/340 until that run completes and its inputs are audited. Official
library sources and the package lock are unchanged.


### Combined consumer acceptance (2026-10-27)

The [integrated record-comparison candidate](record-comparison-deriving.md)
subsequently completes the full runtime board at **322/340**, recovering both
forced consumers with no lost agreement against 320/340. The complete 365-root
run exits zero in 1734.256 seconds; all agreeing program exits are zero. All
input hashes, unchanged FFI exclusions and library payloads are audited. This
is combined acceptance with #183, separate from the Core-only validation above.
The wider runtime gate remains open.
