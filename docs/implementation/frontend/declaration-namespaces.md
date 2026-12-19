# Declaration namespaces: 2026-10-25

This #181 slice was developed in an independent temporary source snapshot while
the primitive-saturation measurement kept the main checkout frozen. The
integrated checkout has complete runtime acceptance: measured 2026-10-25,
audited 2026-10-26.

## Baseline and semantic owner

The current checker rejects `data E a = L a; data L a = C a` at P3 with
`DeclConflict`. The installed official `purs` accepts the minimal module with
no warnings or errors. Evidence is retained in `/tmp/psrs-next-namespace/`:
`Namespaces.purs`, `purs.json`, `purs.log` and `baseline.json`.

Official `Sugar/Names/Env.hs::exportType` checks type names against types and
classes, and constructors against constructors and classes.
`exportTypeClass` checks against both namespaces. The existing resolver instead
uses one uppercase-name set. Declaration planning owns these collision rules;
the distinct `TypeId` and constructor `SymbolId` representations already exist.

The common planner now retains separate constructor names
and type names. Classes continue to conflict with either namespace, including
the specific `DuplicateTypeClass` verdict for two classes. Source ranges,
declaration order and stable allocated identities are preserved.

## Focused evidence

- All 46 resolver tests pass. New tests check the two declaration orders,
  distinct resolved identities and class collisions with either namespace.
- A maintained driver test executes selective and qualified imports across
  explicit exports, including a newtype sharing another type's constructor
  name. Both executions return 42.
- The release annotation boards retain L1 904/908, L2 76/76, L3 50/50,
  L4 65/65, L5 101/101 and role agreement 12/12. Passing-file resolution moves
  from 403/413 to 405/413.
- Official `TypedWhere.purs` compiles, validates and runs with exit 0 and
  observed `Done`. `GenericsRep.purs` passes resolution but then reports
  `ExpectedTypeConstructor` at P5: Generic deriving rejects a newtype. Only
  `TypedWhere` is a focused runtime recovery.

`candidate.json` records the exploratory frozen executable hash and changed source hashes.
`TypedWhere-runtime.log`, `GenericsRep-runtime.log`, `imports-test.log` and
`frontend.log` retain focused observations. The library lock and payload are
unchanged.

## Current-checkout validation

Required-runtime workspace validation exits 0 with 79 targets, 2,415 passed,
zero failed and seven ignored. Formatting and Clippy with warnings denied pass.
The current-checkout frontend boards retain the agreements above and confirm
passing resolution at 405/413. Logs are `/tmp/psrs-namespace-workspace.log`,
`/tmp/psrs-namespace-clippy.log` and `/tmp/psrs-namespace-frontend.log`.

The complete frozen release run exits 0 with **318/340**, recovering only
`TypedWhere.purs` and losing no agreement against the audited 317/340 baseline.
All completions exit zero. `GenericsRep` moves from P3 to its separate P5
Generic-newtype rejection; it is not counted as a runtime recovery. The 22
remaining programs are 12 P5 typecheck, three P5 kind check, three P3 resolve,
two P0 lex, `TCOMutRec`'s unchanged assertion trap and BigFunction's incomplete
allocation failure under 8 GiB (-6 after 36.496 seconds).

`/tmp/psrs-namespace-runtime-full/` retains the complete summary, per-root
results/logs, compiler/library archives, terminal exit and acceptance audit.
All 365 roots, 25 unchanged FFI exclusions, 74 support sources, 439 corpus
sources, 1,208 compiler inputs and 479 unchanged package payload files are
reconciled. The frozen suite SHA-256 is
`43b852e4db6efe297e71d8c2b7982a16064480044d4354e75aeb31b0c285fe6d`.
The run takes 2248.623 seconds with the same Wasmtime 48.0.1, four workers,
ten-second guest limit, 524288-byte engine stack and compiler bounds.
`/tmp/psrs-namespace-audit.py` passes; its only changed residual observation is
the recorded `GenericsRep` stage transition. The source-namespace slice has
zero remaining first-blocking P3 cases, down from two; #101 remains its parent.

## Adjacent incomplete work

An independent Generic-newtype experiment is preserved under
`/tmp/psrs-generic-newtype-candidate/`. It is not part of this candidate.
The initial ordinary record/function round trip passes, but an imported
Generic dictionary use fails Core verification: the producer fixes the
representation while the consumer re-elaborates the source wildcard as an
unknown. A subsequent closed-instance interface prototype addresses that
boundary and passes the focused executions; its broader acceptance is separate
and unverified by this measurement. Core verification remains strict.

The subsequent [checked-instance interface acceptance](checked-instance-interfaces.md)
separately recovers `CyclicInstances` and `GenericsRep` in a complete 320/340
measurement on 2026-10-26. It leaves this namespace measurement unchanged.
