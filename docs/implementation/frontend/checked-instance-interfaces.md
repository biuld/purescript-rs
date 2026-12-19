# Checked instance interfaces and Generic newtypes

This #182 slice extends the existing closed P5 value interface to instance
heads and contexts. The baseline is the complete 2026-10-25 namespace board,
318/340. The integrated candidate has complete replacement acceptance measured 2026-10-26.

## Baseline and owners

`CyclicInstances.purs` and `GenericsRep.purs` stop at P5
`ExpectedTypeConstructor`: Generic deriving rejects a newtype. The diagnosis
report and replay inputs are retained at
`/tmp/psrs-next-namespace/generic-baseline.json` and its recorded bundle.
The official `Sugar/TypeClasses/Deriving.hs::deriveGenericRep` consumes a
`DataDeclaration` with either data/newtype tag. The common structural head
check now admits fully applied local data and newtype declarations for
Eq, Ord and both Generic representation/method paths.

Allowing newtypes alone exposes a pre-existing module-boundary defect. The
producer solves `Generic (Box a) _` to
`Generic (Box a) (Constructor "Box" (Argument a))`, but an importer elaborates
the original source wildcard as an unknown. Core correctly rejects the
inconsistent global dictionary use. The exploratory logs are
`/tmp/psrs-next-namespace/generic-probe-detail.log` and
`generic-interface-rejection.log`. No Core verifier change is needed.

## Semantic interface

`CheckedInstanceSignature` is opaque and uses the same closed type/kind codec
as `CheckedValueSignature`. Its scheme is the genuine class predicate with
its context, closed jointly over free head/context variables. It retains
nominal identities, type-level literals, nested quantifiers, source ranges
and shared kind parameters; no mutable solver state crosses the boundary.

P5 freezes candidates before dictionary erasure and publishes them only
after successful checked-IR verification. Strict and lenient driver paths
select successful producer metadata by existing visible instance symbols.
Support environments, import/reexport visibility and instance chain identity
continue through their existing owners. Missing wildcard metadata, missing
class/binder kinds and malformed closed heads produce `InvalidHir`.
The low-level concrete-source import compatibility path retains its explicit
already-checked trust assumption; it cannot elaborate a checked wildcard.

The common kind owner records the checked class scheme's argument kinds even
for empty dictionary classes. Instance selection uses the existing shared
type/kind instantiation operation to refresh every head/context binder in
one scope while retaining matched scoped type identities and connecting their
kinds. An added regression first
observed a context-only `Symbol` binder becoming an unknown kind; it now
preserves both that kind and a kind shared with a matched head binder.

## Focused evidence

- The closed-interface tests cover missing/malformed metadata, empty-class
  parameter kinds and context-only binder identity, kinds and fresh scopes.
- Maintained driver tests execute record/function Generic newtypes;
  data/newtype Generic with Eq/Ord across direct and reexported imports;
  polymorphic-kind heads; Newtype wildcard underlying arrays; and independent
  imported context-only `Symbol` variables. Successful executions return 42.
- A wrong Generic constructor label is `TypesDoNotUnify` in both strict and
  lenient checking. The same fixture is rejected by installed official `purs`;
  evidence is `/tmp/psrs-next-namespace/generic-reject-purs.json` and `.log`.
- Exploratory official runtime probes compile, validate and exit zero for
  `CyclicInstances` (observed first output `Done`) and `GenericsRep` (observed
  first output `false`). These observations do not replace a complete board.
- A higher-kinded Array constructor probe passes checked Core linking and
  verification, but execution has the separate existing P8 error
  `array constructor transport has no checked binding`. The maintained test
  claims checked-Core coverage only. Broader backend coverage remains open.

## Integrated validation

Formatting and Clippy with warnings denied pass in the current checkout.
The corrected frozen release frontend boards retain L1 904/908, L2 76/76,
passing resolution 405/413, L3 50/50, L4 65/65, L5 101/101 and roles 12/12.
A bounded two-case official runtime probe exits zero with both programs
agreeing. The final required-runtime workspace run exits zero with 79 targets,
2,428 passed, zero failed and seven ignored.
Logs use `/tmp/psrs-checked-instances-`; the successful frontend and runtime
probe logs have suffixes `frontend-scoped.log` and `runtime-probe/`.

The first complete-board attempt was deliberately terminated after a separate
regression reproduced lost kinds during per-use instance instantiation. Its
partial results under `/tmp/psrs-checked-instances-runtime-full/` are not a
replacement measurement and will not be combined with the corrected run.
The next candidate reproduced a standard-library skolem escape during the
runner self-check and exited with an operational failure; its partial logs at
`/tmp/psrs-checked-instances-runtime-final/` also establish no board total.
The corrected shared operation preserves matched scoped type identities and
connects their kinds, with a direct regression test for that scope boundary.
The corrected executable passes the frontend and runtime self-checks. Its
SHA-256 is `4aae851c355ef2434b0e664c6b0c521a713c02da437c493b8d7217443125e12d`.
The complete frozen 365-root run exits zero with **320/340**, recovering only
`CyclicInstances.purs` and `GenericsRep.purs` against the audited 318/340
namespace baseline, with no lost agreement. All agreeing programs exit zero.
The remaining 20 are 10 P5 typecheck, three P5 kind check, three P3 resolve,
two P0 lex, the unchanged `TCOMutRec` assertion trap and BigFunction's
incomplete allocation verdict under 8 GiB (-6 after 38.258 seconds).

`/tmp/psrs-checked-instances-runtime-scoped/` retains the summary, per-root
results/logs, source/library archives, terminal exit and acceptance audit.
All 365 roots, 25 unchanged FFI exclusions, 74 support sources, 439 corpus
sources, 1211 compiler inputs and 479 unchanged package payload files are
reconciled. The four-worker run takes 2525.649 seconds with the unchanged
Wasmtime 48.0.1, ten-second guest limit, 524288-byte engine stack and compiler
bounds. `/tmp/psrs-checked-instances-audit.py` passes. Four residual diagnostic
strings differ only in inference-variable numbering; stages, error codes and
constraint structure are unchanged. Neither partial attempt contributes a
result to this complete measurement.

The library lock and official library sources are unchanged. No completion
claim is made for the entire Generic deriving surface, backend topic or
runtime gate.
