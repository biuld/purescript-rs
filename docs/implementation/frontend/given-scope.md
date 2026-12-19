# Given Evidence and Type Variable Scope

**Feature:** [F-01](../../feature/F-01-source-inspection.md)

**Design:** [type inference](../../design/frontend/type-system/type-inference.md)
and [classes and evidence](../../design/frontend/type-system/classes-and-evidence.md).

**Status:** The fifteenth full runtime inventory is audited at **334/340**,
recovering PolykindBindingGroup2 without lost agreement. Mandatory-runtime
workspace and all frozen frontend boards pass. The broader runtime gate remains
incomplete.

## Baseline and owning contract

The fourteenth frozen compiler rejects a constructor call with a field type
`C a => Proxy a` and argument `Proxy :: Proxy Int` as TypesDoNotUnify. Its `a`
is the caller's inference unknown. Entering the given scope temporarily made
all non-wildcard argument variables rigid, so ordinary checking could not solve
that unknown as Int. Adding dictionary evidence had incorrectly acted like
introducing a forall binder.

The native counterexample in `/tmp/psrs-given-flexibility-native-v1/` uses purs
0.15.16. It accepts the caller-unknown program and Node evaluates main to 42.
Native still rejects an explicit `forall a` checked against `Proxy Int` as
TypesDoNotUnify, and rejects using `C a` to prove `C Int` as NoInstanceFound.
These three exact sources and a second positive program are maintained in
`crates/psrs-driver/src/tests/given_scope/cases.json` with their raw native
outcomes. No corpus, library source, oracle, exclusion or runtime bound changes.

## Change and evidence

Quantifier checking owns rigidity. `with_givens`, `with_given_chain` and the
declaration dictionary entry point now add or replace evidence without changing
variable rigidity. Caller unknowns remain flexible; source universals and
skolems retain their existing rigidity. Scope exit restores the evidence chain
and retains body-created skolems. The temporary given-rigidity table and its
wildcard exception are removed. Given matching still requires equality of
resolved arguments; functional dependencies retain their separate improvement
rules.

The existing scope regression now checks ordinary binding of the caller unknown
inside the given scope and preservation of a body-created skolem. Required-runtime
driver validation passes three tests in
`/tmp/psrs-given-flexibility-native-v1/after-driver-v2.log`:

- Strict and lenient checking accept both native positives; both negatives retain
  their native codes and source origin.
- Both positive programs execute through Wasmtime and return 42. The polykind
  field program constructs and consumes qualified fields at Int and Symbol,
  then invokes their actual dictionary methods. Main returns 42 only after
  observing the distinct method values 42 and 43. Native Node also returns 42.
- Unchanged official PolykindBindingGroup2 compiles and runs with stdout Done
  and exit zero. Its main alone does not exercise the unused field APIs; the
  separate positive program supplies that behavior evidence.

Focused kind and typechecker validation passes 162 plus 158 tests. The fifteenth
mandatory-runtime workspace in `/tmp/psrs-given-scope-validation-v1-final/`
terminates zero with **2686 passing, zero failing and seven ignored tests across
79 targets**. Formatting and all-target Clippy pass, and all 1373 snapshotted
inputs remain unchanged. All frozen frontend boards retain L1 904/908, L2 failing
78/78 and passing 409/413, L3 50/50, L4 65/65, L5 101/101 and roles 12/12.
Original raw native cohorts retain 31/32, 11/11, 5/8 and 6/6 separately.

The frozen CLI SHA-256 is
`291b45f7b07674524100df4f9be5db822186fb110c1c2f13cf1d34ed9480d5f9`;
the frozen suite SHA-256 is
`54d311e8538b74d51ad33ad264f2d0a9817914dbf6f54aecd7e698342f4f5b56`.
`/tmp/psrs-given-runtime-frozen-v1/` retains exact sources, build reports, Wasm
hashes and required Wasmtime 48.0.1 executions for both positives, plus the two
negative checks with native codes. Both guests return 42 with empty streams
under a 524288-byte engine stack and ten-second timeout.

An additional two-module integration replay in
`/tmp/psrs-given-import-runtime-v1/` moves Proxy, C, both instances and Box into
an imported Library module. Main constructs both qualified fields and invokes
the distinct dictionary methods exactly as in the maintained positive case.
Native accepts and Node returns 42. The fourteenth frozen compiler rejects;
the fifteenth accepts, builds and executes with Wasmtime exit 42 and empty
streams under the same stack and timeout. Exact two-module sources, hashes,
before/after outputs, commands, build report and Wasm are archived in state.json.
This confirms the fix across an imported declaration boundary; it is separate
manual integration evidence and adds no official scoreboard case.

The complete fifteenth runtime run in `/tmp/psrs-kind-runtime-full-v15/`
terminates zero and is audited at **334/340**. It recovers unchanged
PolykindBindingGroup2 against the audited fourteenth 333/340, with no lost
agreement and no changed residual failure observations. All 365 roots, 25
unchanged FFI exclusions and 74 support sources are accounted for. The six
remaining programs are NewtypeInstance and PolykindInstanceDispatch at P5 typecheck,
Rank2Kinds at P5 kind check, StringEdgeCases and StringEscapes at P0 lex, and
the unchanged TCOMutRec assertion trap. No incomplete compiler verdict remains.

Four workers complete in 2097.795 seconds; BigFunction executes in
43.685 seconds with its original compiler-only 8 GiB / 90-second bound.
The audit verifies 1300 archived compiler inputs and 73 additional validation
inputs against the same 1373-input build and workspace snapshots, plus all 439
corpus sources and 483 unchanged locked library payloads. Corpus, runner,
exclusions, runtime limits and library lock are unchanged. No new committed
revision is claimed for this uncommitted snapshot. Completion date is
2026-11-05 in Asia/Shanghai; full output, hashes, terminal status and comparison
are retained in acceptance-audit.json. Output is recorded rather than compared
with upstream goldens.
