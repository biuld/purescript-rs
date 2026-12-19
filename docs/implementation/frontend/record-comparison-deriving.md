# Eq and Ord deriving for record fields

This #183 slice extends structural comparison through closed record fields.
The integrated baseline is the audited 320/340 checked-instance board. The
complete 2026-10-27 measurement is 322/340.

## Baseline and semantic owner

Official `DerivingFunctor.purs` and `DerivingTraversable.purs` stop at P5
`NoInstanceFound` for `Eq (f a)`. Their instances supply `Eq1 f` and `Eq a`.
The old generator selects `eq1` only at an outer constructor field and requests
ordinary Eq for a whole nested record. The reduced rejection is retained in
`/tmp/psrs-record-deriving-baseline.log`.

Official `TypeChecker/Deriving.hs::toEqTest` and `toOrdering` recursively
inspect closed records, using `decomposeRec` to sort labels. They use the
higher-kinded method only for an immediate applied-variable head. The owning
compiler rules now share one traversal for both method lookup and generated
comparisons. Field aliases are expanded through the existing normalizer.
Closed row-tail aliases, explicit Record applications and kind annotations
receive the same treatment as record syntax. An open record remains a whole
ordinary Eq/Ord obligation. No unknown tail field is dropped.

## Focused acceptance

- Data and newtype executions cover nested and empty records, five equivalent
  record forms, aliases, imports and canonical lexicographic Ord ordering.
  Each successful observation returns 42. Tests retain the existing ordinary
  applied-variable control and reject missing leaf dictionaries and open tails.
- Twelve comparisons with installed official purs agree on acceptance or
  `NoInstanceFound`, including nested records, explicit Record, closed row-tail
  aliases, empty records, missing leaf constraints and unknown tails.
- The independent candidate initially recovers `DerivingFunctor` with observed
  `Done`, but `DerivingTraversable` exposes a later P7 verifier timeout in the
  complete-support path. The ordinary imports-mode trace passes; this is not
  runtime acceptance for that complete-support program.
- The separate [Core row-instantiation repair](core-row-instantiation.md)
  removes the unrelated-arena lookup while preserving residual evidence and
  quantifier scopes. With both fixes, bounded independent executions of both
  official programs exit zero with observed first output `Done`; Traversable
  takes 31.28 seconds and Functor takes 26.90 seconds. These focused timings
  are not general guarantees or a replacement board total.

A separate CLI program uses the actual locked standard library's Eq1/Ord1
and superclass dictionaries to compare a nested-record newtype. It builds and
executes with exit 42 and empty stdout/stderr, observing canonical label order.
Source, artifact, build log and observation are retained under
`/tmp/psrs-record-deriving-stdlib-probe/`.

## Integrated validation

The seven Rust implementation/test files are integrated after the separately
validated Core fix. Required-runtime workspace validation exits zero with
79 targets, 2433 passed, zero failed and seven ignored. Formatting and Clippy
with warnings denied pass. The maintained official-purs differential test
executes in this workspace run. Focused executions additionally cover aliases
imported from a separate declaration module and reexported through the producer.

Release frontend boards retain L1 904/908, L2 76/76, passing resolution 405/413,
L3 50/50, L4 65/65, L5 101/101 and roles 12/12. Logs use
`/tmp/psrs-record-deriving-integrated-`; its `validation.json` records the
workspace totals and frozen executable identity.

The complete frozen 365-root run exits zero with **322/340** against the
audited 320/340 baseline. It recovers exactly `DerivingFunctor.purs` and
`DerivingTraversable.purs`, with no lost agreement. All agreeing programs exit
zero. The remaining 18 are eight P5 typecheck, three P5 kind check, three P3
resolve, two P0 lex, the unchanged `TCOMutRec` assertion trap and BigFunction's
incomplete allocation verdict under 8 GiB (-6 after 36.806 seconds).

`/tmp/psrs-record-deriving-runtime-full/` retains the complete summary, per-root
results/logs, compiler and library archives, terminal exit and acceptance audit.
All 365 roots, 25 unchanged FFI exclusions, 74 support sources, 439 corpus
sources, 1214 compiler inputs and 479 unchanged package payload files are
reconciled. Residual failure observations are unchanged. The four-worker run
takes 1734.256 seconds with unchanged ten-second guest, 110-second normal-case,
90-second BigFunction and 524288-byte stack limits. Wasmtime remains 48.0.1.
`/tmp/psrs-record-deriving-audit.py` passes.

The frozen executable is `/tmp/psrs-record-deriving-suite-frozen`, SHA-256
`6390e0f4e6eb635649e98c7bedb522c19df381969b5335576d8f054c26b6addc`.
The observation proves the combined integrated candidate's coverage; it is not
a general compilation-time guarantee.

The package lock and all official library sources remain unchanged. No whole
backend, deriving topic or runtime gate completion is claimed.
