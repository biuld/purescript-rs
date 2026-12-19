# Kind Normal Forms Acceptance

**Feature:** [F-01](../../feature/F-01-source-inspection.md)

**Design:** [kinds](../../design/frontend/type-system/kinds.md) and
[D-01](../../design/D-01-frontend-and-ir-boundaries.md).

**Status:** In progress. Full runtime is **334/340**, remeasured on
2026-11-05 after the whole-use kind-renaming correction, retaining the preceding
334/340 with no lost agreement or changed residual observations. Earlier
recoveries of TypeSynonymsInKinds and PolykindBindingGroup2 are retained. The
latest measurement uses the frozen sixteenth worktree snapshot based on
`d7632b789562ed0e1ffda04039582305ffc65f2b` (332/340); no new committed revision is
claimed. The broader #101 coverage item and KN-09 remain open.

**Current interpretation (2026-11-05):** the historical same-sort forwarding
rejection is not proof that missing per-use applications caused a false
acceptance. Controlled native alpha-renaming observations contradict that
attribution; [DEC-28](../../decision/DEC-28-alpha-equivalent-quantified-kinds.md)
records the correction. Raw native agreement remains 31/32 and 5/8 in the
respective cohorts. Historical descriptions below of that difference as a
required rejection or an unweakened regression are superseded by this decision.
Semantic kind application integration remains independently required under
KN-09. New semantic checking and final validation are recorded below.

## Selection and bounded baseline

The read-only project snapshot in `/tmp/psrs-scoreboard-project-v1/` contains
all 52 items, with terminal success. Phase 5 is the lowest phase with open
work; #101 is unblocked, already In Progress and has the highest Corpus cases
value (one). This work continues its frontend prerequisites. It does not close
the backend coverage item or change its direct-backend case count.

`/tmp/psrs-kinds-remaining-baseline-v1/` records five complete-input trace
diagnoses with the accepted frozen CLI, 20-second worker and 30-second outer
bounds. All finish normally. TypeSynonymsInKinds first reports P5 kind-check
ExpectedType, retaining `Id Type` as a named application. NewtypeInstance
reports UndefinedTypeVariable; Rank2Kinds reports KindsDoNotUnify;
PolykindBindingGroup2 reports TypesDoNotUnify and PolykindInstanceDispatch
reports OverlappingInstances. These are distinct observations, not proof of a
shared cause. The full-program trace exposes the frontend-to-Core boundary;
canonical artifact divergence remains unavailable.

## Native counterexamples and ownership

The 16-case observation set in
`/tmp/psrs-native-kind-normalization-probes-v1/` uses PureScript 0.15.16,
Node v26.8.1 and pinned Prelude v6.0.1 at f4cad0a. Native accepts nine cases,
all actually returning 42, and rejects seven. The accepted target baseline
agrees on six of sixteen accept/reject outcomes.

Six valid forms fail in the target: parameter/result aliases, quantified binder
aliases, inner kind ascriptions, imported aliases and valid discarded arguments.
Four invalid forms are accepted: an argument of the wrong sort discarded by
a synonym, different symbol indices, different integer indices and a literal
alias used as a kind. Partial and cyclic synonyms remain rejected. The aliased
different-symbol example currently rejects while denotation retains distinct
alias identities. Normalizing aliases while erasing literal values would make
that rejection unsound. Alias normalization therefore requires the shared value/sort foundation.

`psrs-kind` owns kind denotation, source sort checking, synonym normalization,
substitution and equation solving. P5 consumers must use that owner and its
program environment. CST remains syntax, and no alias-name exception, private
overlap rule or runtime representation change supplies the missing semantics.

## First foundation replay

The first frozen prototype is
`/tmp/psrs-kind-normalform-build-v1/psrs-frozen`, SHA-256
`1e48f0ee23b852902597f297f015f1739a80710b3a566492aee60724da77dd9e`.
Its release build and source snapshot verification terminate zero.
`/tmp/psrs-kind-normalform-replay-v1/` records terminal success and agreement on
**8/16**, improving the baseline's 6/16: both direct different-symbol and
different-integer kind applications now reject as KindsDoNotUnify, matching
native. No previously agreeing probe loses agreement. The two remaining false
acceptances and six valid alias rejections remain explicit obligations.
The five official before/after diagnoses have complete matching inputs and
remain blocked; this slice publishes no replacement full runtime count.
All-target checking passes, and the focused kind/typechecker suite passes
75 plus 154 tests. Full workspace, Clippy, frontend boards and runtime
acceptance remain pending for the complete topic.

## Requirements and evidence

| ID | Requirement | Current evidence | State |
| --- | --- | --- | --- |
| KN-01 | Normalize transparent aliases at every kind-denotation entry point, including imported and quantified forms. | Common environment-dependent denotation now serves all three production entry points; third frozen replay agrees on 30/32 native observations. Full integration remains subject to KN-09. | In progress |
| KN-02 | Preserve literal values separately from their sorts throughout the common kind model and solver. | Exact literal values and shared constant-leaf operations are implemented. Original and extended literal acceptance/rejection probes agree in the third frozen replay. | In progress |
| KN-03 | Validate original argument sorts before checked publication, including arguments discarded by substitution. | Original annotations are sort-checked before synonym erasure; direct, discarded and imported wrong-sort probes reject in the third frozen replay. | In progress |
| KN-04 | Preserve binder identities and capture avoidance; restore lexical scopes on failures. | Quantified denotation restores bindings on failure. Scheme imports now use the shared lexical closure; collision, sort-sharing and malformed-metadata regressions pass. Semantic application identities remain under KN-09. | In progress |
| KN-05 | Preserve saturation, cycle and malformed-input errors, without successful defaults or incomplete speculative rollback. | Fallible expansion and shared post-expansion saturation retain error causes and ranges. Missing-body, scope restoration and P5 diagnostic propagation regressions pass; full integration remains open. | In progress |
| KN-06 | Match native direct/aliased/imported, acceptance/rejection and value-sensitive observations. | Thirty-two maintained native cases replay with 31 raw agreements and one DEC-28 compatibility difference. Sixteen accepted values execute in both Node and Wasmtime; combined source bytes match. | In progress |
| KN-07 | Recover relevant unchanged official programs without full-inventory regressions under unchanged budgets. | Full inventory reaches 334/340: kind normal forms recovered TypeSynonymsInKinds from the committed 332/340 baseline; the subsequent given-scope correction recovers PolykindBindingGroup2 from 333/340. Neither full measurement loses agreement. NewtypeInstance, Rank2Kinds and PolykindInstanceDispatch remain compiler blockers. | In progress |
| KN-08 | Complete workspace, Clippy, frontend boards, frozen replay, full runtime and source/commit audits. | Sixteenth prototype: 2691 workspace tests pass, zero fail and seven ignore across 79 targets with required runtime. Format, Clippy, all frontend boards, frozen replay and complete 334/340 runtime measurement pass their checks. All 1374 validated inputs match the frozen source; no new commit association is claimed. | In progress |

The literal representation is a necessary foundation slice. It does not
establish complete alias normalization, source sort checking, topic completion
or the broader roadmap gate.

## Integration work after the second prototype

The second frozen prototype (`/tmp/psrs-kind-normalform-build-v2/`, CLI SHA-256
f00d0aad024ea9253e184d6006c2f02c8b23f9e36c4c5138ba43221eb574ac51)
agrees on all original **16/16** observations and compiles unchanged official
TypeSynonymsInKinds. The other four bounded official cases remain blocked.
Ten further native cases in
`/tmp/psrs-native-kind-normalization-extended-v1/` all finish normally; native
accepts five and rejects five. The second prototype agrees on **9/10**.
The valid mixed-kind declaration fails because inferred-scheme instantiation
freshens an unresolved spine, losing equations shared by its variables.
Resolving first and freshening each equivalence class once fixes the maintained
regression. The intermediate resolution-only version left orphan fresh unknowns
and failed three tests; deduplication is required, not a test expectation change.

Denotation now requires the program alias environment at every production entry
point. Missing bodies remain represented and diagnosed, expansion failures have
explicit causes, and saturation uses one shared predicate after substitution.
P5 preserves the kind owner's diagnostic, and failed signature denotation no
longer silently supplies Type. Capture-avoiding and malformed-metadata tests
execute. Source arguments retain their original sort checks before publication.
The latest focused run passes 80 kind plus 154 typechecker tests.

Four ascription probes in `/tmp/psrs-native-kind-ascription-values-v1/` expose
another value/sort mix-up: reading `Int :: Type` as a kind must retain Int, and
an ascribed nominal head must retain its identity. Native accepts two and rejects
two; the quoted-label case is a row literal, not a symbol ascription, and its
rejection is retained. The common denotation now reads the ascribed expression;
the source checker separately verifies its annotation. Frozen replay is pending.

Two additional probes in `/tmp/psrs-native-kind-forall-sorts-v1/` are both
rejected by native as KindsDoNotUnify, while the accepted target baseline accepts
them. Native's diagnostics distinguish per-use implicit kind applications of a
quantified type variable; the target inference representation currently has no
such application node. These are not evidence that equality can be repaired by
comparing binder annotations alone. This unresolved foundation must remain
visible while the shared representation and operations are extended.

| ID | Additional requirement | Current evidence | State |
| --- | --- | --- | --- |
| KN-09 | Preserve semantic implicit kind applications through type inference, substitution and matching; discharge them explicitly before erasure. | The different-sort counterexample now rejects correctly. The same-sort counterexample still exposes discarded per-use applications. Representation/owner integration and complete validation remain required. | In progress |

The new observations do not establish complete kind checking. Official full
runtime remains 332/340; no replacement result or complete-topic claim is made.

## Third frozen replay and maintained source association

On 2026-11-03 the third frozen CLI is
`/tmp/psrs-kind-normalform-build-v3/psrs-frozen`, SHA-256
`24b3062af2f9c84dbf39976995e26e25925bd4b8dbc59228dd1227dc10375cb4`.
Its successful build checks 1339 compiler, manifest, test and fixture inputs
against the starting snapshot. The completed replay in
`/tmp/psrs-kind-normalform-replay-v3/state.json` agrees on **30/32** native
observations. The only disagreements are the two quantified per-use
application false acceptances above. Each fixture's exact source, optional
helper, acceptance, error codes and successful value are associated with the
native records before replay. Each target diagnosis has a complete input set
and finishes as accepted or rejected, without an operational failure.

All five official before/after comparisons have compatible cohorts and
identical input fingerprints. TypeSynonymsInKinds compiles; NewtypeInstance
still reports UndefinedTypeVariable, Rank2Kinds KindsDoNotUnify,
PolykindBindingGroup2 TypesDoNotUnify and PolykindInstanceDispatch
OverlappingInstances. This is bounded compile evidence, not a runtime recovery
or replacement full-board measurement.

The maintained driver tests now contain all 32 cases. Fourteen ordinary
rejections check both strict and lenient entry points, native error codes and
user-source origins. Sixteen accepted cases compose across modules and run in
one actual Wasmtime program returning 42 with empty output. The two quantified
counterexamples are separate, unignored failing regression tests. The focused
driver run finishes with three passing and two failing tests.

The same combined accepted program compiles with purs 0.15.16 and executes with
Node v26.8.1, returning 42. Its 18 source payloads, including the support module
and numeric main, match the maintained generated program byte for byte;
`/tmp/psrs-kind-native-combined-v1/maintained-source-audit.json` records these
hashes. This extends the independent per-case native value observations and
checks that composition uses the same sources in both runtimes.

The official implementation confirms the missing ownership boundary:
`TypeChecker/Kinds.hs` retains KindApp in inferAppKind and instantiateKind,
with each fresh argument carrying its binder's sort. `TypeChecker/Unify.hs`
compares the heads and arguments of KindApp separately. Its ordinary type
substitution and generalization retain those arguments. The target currently
has neither semantic kind applications in InferType nor the sort of a nested
Kind::ForAll binder; denotation reads that annotation and discards its result.
Both pieces must survive the common representation and scoped operations.
Adding a comparison at one source annotation cannot establish KN-09.

Four further probes in
`/tmp/psrs-native-kind-quantified-parameters-v1/` vary Symbol and Int binder
sorts in a quantified data parameter and a signature. Native rejects all four
as QuantificationCheckFailureInType, including equal-sort variants; the third
prototype accepts all four. Native's diagnostic shows an implicit application
`g @t3` in the elaborated constructor type. These probes therefore expose
another consequence of discarded kind arguments, not isolated evidence for a
binder-sort comparison fix. They are a separate four-case exploration and do
not change the maintained 32-case replay denominator.

## Quantified binder sort preservation

A direct owner-level probe in `/tmp/psrs-kind-binder-sort-before-v1.json`
shows that denoting `forall (s :: Symbol). Type` and
`forall (s :: Int). Type` produces identical values. It fails an inequality
assertion before the change. Kind::ForAll now retains the binder's sort;
denotation retains an explicit annotation or introduces a fresh inference
sort. The sort is outside its own binder's scope. Common equality,
substitution, occurrence checks, resolution, free-variable collection and
interface closing preserve it, including dependencies on earlier binders.
Quantification records that sort when it instantiates a nested binder instead
of prescribing Type. The same owner-level probe passes after the change.

Six maintained tests exercise unused distinct sorts, unannotated sort inference,
the scope boundary during substitution and resolution, parameters occurring
only in sorts, and dependent sorts across closed interfaces. All **86 kind and
154 typechecker tests** pass. The focused required-Wasmtime driver run now has
**four passing tests and one failing test**, without skips: the different-sort
quantified counterexample rejects with the native code and source origin;
the same-sort per-use application counterexample remains falsely accepted.

The fourth frozen CLI is
`/tmp/psrs-kind-normalform-build-v4/psrs-frozen`, SHA-256
`cd220db17840c7553c5e3adaae8271068a5a049546566ce77b35302b89db4100`.
Its 1340-input build snapshot is unchanged. The completed fourth replay agrees
on **31/32** native observations, without losing a third-prototype agreement.
All five official comparisons retain matching inputs and the third prototype's
outcomes. Format checking and all-target Clippy finish zero. The full workspace and official frontend scoreboards are recorded below for
this representation change. This repairs one missing invariant; semantic kind applications and
their generalization remain required under KN-09.

Before this binder-sort change, the full required-Wasmtime workspace run in
`/tmp/psrs-kind-workspace-v1/` completes all 79 targets with 2591 passing,
two failing and seven ignored tests. Only the two new quantified regression
tests fail, and all 1335 recorded crate inputs remain unchanged. This is a
failed predecessor validation, not acceptance of the current worktree.

The complete required-Wasmtime workspace rerun in
`/tmp/psrs-kind-workspace-v2/summary.json` finishes with **2598 passing, one
failing and seven ignored tests across 79 targets**. Cargo exits 101. The only
failure is the unignored same-sort per-use application regression. The final
hash audit verifies all 1340 recorded compiler/fixture/manifest inputs remain
unchanged. `/tmp/psrs-kind-binder-sorts-checks-v1/state.json` records successful
format checking and all-target Clippy with warnings denied.

The fourth frozen suite (SHA-256
`6386ee5b7c07ad617c1b4f2f08db4f267225e1e1c9e12cb1f5e9bea78436f2a9`)
retains L1 **904/908**, L2 **78/78 failing and 409/413 passing**, L3 **50/50**,
L4 **65/65**, L5 **101/101** and roles **12/12**. Every frontend command finishes
zero; `/tmp/psrs-kind-frontend-v4/state.json` records the commands' terminal
results and unchanged 1340-input snapshot.

The filtered official runtime run in `/tmp/psrs-kind-runtime-focused-v4/`
compiles, validates and actually executes unchanged TypeSynonymsInKinds under
Wasmtime 48.0.1. It agrees **1/1**, exits zero and records stdout `Done` under
the unchanged 110-second outer compiler bound, ten-second guest budget and
524288-byte stack. Its source snapshot's 1272 entries match the fourth frozen
build; the broader build snapshot also covers maintained fixtures. The numeric
combined native/Wasm value test supplies separate execution evidence for the
alias APIs. This one-case official run is not a full inventory, and it does not
replace the formal **332/340** measurement. KN-09 remains incomplete, no topic
acceptance or commit is claimed, and a complete runtime remeasurement remains
required after the remaining inference invariant is repaired.

## Solver namespaces and per-use evidence

The next direct P5 regression demonstrates a separate capture error in kind
scheme instantiation. A producer's scheme contains free parameter 1 and nested
binder 0. The consumer's first fresh parameter is also numbered 0; direct
substitution captures it under the producer binder, making both arrow positions
the same variable. The focused regression fails before the repair in
`/tmp/psrs-kind-scheme-capture-before-v1.log`.

The kind owner now imports a zonked scheme through its existing joint lexical
closure. It renames parameters, nested binders, body and binder sorts together;
the returned instance retains the producer's parameter/binder order and all
sort metadata. Producer numbers are never resolved through unrelated consumer
solutions. Missing quantification is an error before allocation, and P5
retains the original use range when reporting it before recovery. Constructor
metadata now retains its source range for that diagnostic. One common free
variable traversal serves kind generalization, sort quantification and P5
instantiation, preserving the sort-before-binder scope boundary.

Four owner tests and two P5 tests cover source/consumer id collisions, preexisting
consumer solutions, binder-only parameters, dependent sort sharing, lexical free
occurrences and malformed-metadata errors with their use range. The focused
suite passes **90 kind and 156 typechecker tests**. The required-Wasmtime driver
cohort still has four passes and the one explicit same-sort failure; this
namespace repair does not supply semantic kind applications.

Eight further native observations in
`/tmp/psrs-native-kind-per-use-positives-v1/` distinguish direct implementation
and ordinary identity from forwarding a rank-kind-polymorphic value. Native
accepts keep alone, a second direct identity body, imported identity, an
unannotated forwarding binding and an unused quantified result. It rejects
explicit-signature forwarding in direct, eta-expanded and lambda forms as
KindsDoNotUnify. All five accepted observations execute with Node and return
42. The fourth target prototype accepts all eight; these are a separate
eight-observation cohort, including the already known direct counterexample,
not an expanded official denominator.

Decoding the accepted native externs with the local generic CBOR reader
`/tmp/psrs-decode-native-externs-v1.py` shows an additional generalized Symbol
parameter and retained KindApp nodes in keep's exported type. The separate
direct identity has its own nested kind-quantifier scope, while unannotated
forwarding retains keep's nested scope. The hashes and these assertions are in
`externs-audit.json`. The reference checkout at
`1d4bcef2e7bb111245b81ea781cd2c313b8a93a1` uses ordinary type unknowns for kind
arguments and retains SkolemScope in ForAll; its structural eqType includes that
scope, while kind unification does not decompose ForAll as subsumption does.
These observations require preserving both application evidence and scoped
identities. They do not prove the first divergent equation in the rejected
native program, nor that adding an application node alone will recover its
diagnostic. Do not replace the normative relation with a source-name or
quantifier-scope exception to make the one regression pass.

Four explicit-input import observations in
`/tmp/psrs-native-kind-import-scopes-v1/` further constrain that interpretation.
Native accepts same-sort forwarding and its eta form when keep is imported.
The different-sort import rejects as KindsDoNotUnify, agreeing with the target.
Adding an unused local direct identity before the same-sort forwarding changes
native acceptance to KindsDoNotUnify; the target still accepts. The cohort is
therefore **3/4** agreement, not evidence for rejecting all higher-kind uses.
Decoded accepted interfaces show matching numeric nested-kind scopes across
provider and consumer, whereas the separate local direct identities above have
distinct nested scopes. `externs-audit.json` retains exact source/helper and
externs hashes. This context dependence does not prove target soundness or
justify a nominal scope-number rule. It also does not establish that expected
hidden arguments should all become rigid before checking a body: native accepts
direct identity bodies and generalizes their shared Symbol argument afterwards.

The fifth frozen CLI is
`/tmp/psrs-kind-normalform-build-v5/psrs-frozen`, SHA-256
`5c0f8090785c9ee50584d9bdfd77d3fe6a7eafbc194389c324208bda5c78edf9`.
Its completed replay retains **31/32** maintained native observations and all
five official outcomes under compatible input comparisons. The separate eight
per-use observations retain **5/8**, without losing the fourth prototype's
agreements. The full required-Wasmtime workspace run in
`/tmp/psrs-kind-scheme-validation-v1/state.json` finishes with **2604 passing,
one failing and seven ignored tests across 79 targets**; Cargo exits 101 solely
for the unignored same-sort per-use regression. Format and all-target Clippy
finish zero. All 1341 recorded inputs remain unchanged.

The fifth frozen frontend suite, SHA-256
`db28e43a93cca5f4fc3e303b2b97d8f51426e23fd7448a098bbf9287e178b02c`,
retains all frontend board numbers listed above. The filtered official runtime
rerun in `/tmp/psrs-kind-runtime-focused-v5/` agrees **1/1**, actually executing
unchanged TypeSynonymsInKinds with exit zero and stdout Done in 30.282 seconds
under unchanged budgets. Its 1273 runner inputs match the fifth frozen build;
the broader 1341-input snapshot also retains the maintained fixtures. No full
runtime inventory has been remeasured for this prototype, and the formal count
remains **332/340**. Namespace-safe kind instantiation is verified; KN-09 and
the topic's complete acceptance remain open.

## Shared semantic argument vocabulary and equations

The common type language now represents semantic KindApplication separately
from ordinary App, qualified types with their class predicates and source
ranges, and quantifier visibility. Resolution, substitution, lexical closing,
free-variable collection, occurrence checks and equality preserve the new
forms. Existing source kind syntax is unchanged; adding semantic vocabulary
does not make a previously illegal annotation legal.

KindedType pairs an elaborated or inferred type term with its kind in the same
solver namespace. The common argument operation checks the argument's sort,
substitutes its value into the dependent result, and retains KindApplication
in the resulting term. Leading instantiation returns the fresh argument terms,
including arguments absent from the result kind, instead of discarding them.
Typed equations check supplied kind and value equations atomically and retain
which equation failed. Sort mismatches and malformed heads restore the complete
solver snapshot. These operations explicitly trust their producer for input
sorting, lexical scope, level/escape checks and the instantiation/subsumption
choice. They do not certify a checked source program.

Nine maintained tests in psrs-kind's semantic_terms module cover dependent
value-versus-sort substitution, independent per-use arguments and their ordinary
unification, later parameter sorts depending on earlier values, joint interface
closing, qualified arguments with nested visibility and source spans, exact
integers beyond i64, application-form identity, rollback of partial equations,
failure origin, predicate arity/identity and missing quantification. The focused
suite passes **99 kind and 156 typechecker tests**. This is a shared-operation
foundation, not source-producer integration: P5 InferType and its current
signature/interface operations still lack semantic kind applications. KN-09
and the explicit same-sort regression remain incomplete.

At the sixth prototype the equation helper lacked a variable-sort context. Checking the two
supplied root equations is not proof that every nested variable binding
preserves its kind. That validation remains an explicit producer obligation;
the helpers must not be used to publish checked source results without it.
The shared vocabulary and one-graph operations are preparation for that
integration, not a replacement with a restricted type relation.

The sixth frozen CLI is
`/tmp/psrs-kind-normalform-build-v6/psrs-frozen`, SHA-256
`679675705b241b11577f00eab3a1218f5ee9297f70ba262c99d016acb8bebdc5`.
The maintained native cohort remains **31/32**, the separate eight-observation
cohort remains **5/8**, and all five explicit official comparisons retain their
previous outcomes and matching inputs. The complete required-Wasmtime workspace
in `/tmp/psrs-kind-semantic-validation-v1/state.json` finishes with **2613
passing, one failing and seven ignored tests across 79 targets**. Cargo exits
101 only for the retained same-sort source regression. Format and all-target
Clippy finish zero; all 1343 recorded inputs remain unchanged.

The sixth frozen frontend suite, SHA-256
`18c2ee15db61dd3736ce5e81a21af13aa63af41e55dab055535f95c73439604e`,
retains L1 904/908, L2 78/78 failing and 409/413 passing, L3 50/50, L4 65/65,
L5 101/101 and roles 12/12. The focused official runtime rerun in
`/tmp/psrs-kind-runtime-focused-v6/` executes unchanged TypeSynonymsInKinds,
agrees **1/1**, and exits zero with stdout Done in 24.826 seconds under the
original compiler/guest/stack budgets. This is a filtered run. The formal full
runtime measurement remains **332/340**, and complete-topic acceptance remains
open.

The sixth Rank2Kinds report still locates its original kind rejection at
`MkP Id` (source range 340..348). The source application checker currently
infers/instantiates the argument before it knows the expected quantified kind,
then applies structural equality. The governing design requires directional
subsumption. This identifies a concrete producer entry point to investigate;
it does not justify peeling a forall locally without a complete scope,
variable-sort and escape contract.

## Variable-sort metadata and declaration scope

The seventh prototype adds producer-supplied variable-sort metadata to the
common solver. Joint closure and freshening preserve sort-only dependencies,
sharing and namespaces; raw unannotated cells retain absent metadata rather
than guessing Type. Source inferred scheme publication now emits binder sorts
and reports InvalidHir for missing metadata before publishing an environment.
Imported schemes use the shared closure; declarations still being checked keep
their unquantified live cells shared. P5 freshening uses the common owner.
The before/after inferred-Proxy probe in
`/tmp/psrs-kind-inferred-binders-{before,after}-v1.json` changes an actually
missing binder list to a binder carrying Type. It does not establish full
sorted unification: the equation helpers still do not validate every resulting
nested variable binding against this registry, and scope/escape integration
and per-use semantic applications remain incomplete.

The seventh frozen replay remains 31/32. The required-Wasmtime workspace run
in `/tmp/psrs-kind-variable-sorts-validation-v1/state.json` records 2624 passing,
one failing and seven ignored tests across 79 targets; format and Clippy pass,
and 1346 inputs remain unchanged. The failed test is the retained same-sort
per-use application regression. All frozen frontend commands finish zero.
These results supersede the sixth prototype's validation for that source
snapshot, without changing the formal 332/340 runtime measurement.

Seven reduced programs in `/tmp/psrs-declaration-kind-scope-v1/` establish a
separate source-scope defect against purs 0.15.16. Native accepts data,
newtype and synonym definitions referring to a leading standalone kind binder;
the seventh target rejects all three as UndefinedTypeVariable. Native rejects
a binder used in a sibling declaration, a binder nested inside an argument kind,
and a class signature binder used in a member signature as UndefinedTypeVariable.
A definition parameter shadowing the kind binder reports KindsDoNotUnify.
The reference implementation binds standalone signature variables before data,
synonym and class elaboration, but native class-member source checking rejects
that source reference earlier; the target preserves the observed rejection.

The declaration-scope owner now supplies the same eligible source binders to
reference checking and definition kind checking. The latter uses the existing
scheme's binder sorts and identities, reports missing metadata as InvalidHir,
and inserts definition parameters afterwards so shadowing is lexical. Four
maintained tests cover all three definition families, sibling/nested/class
rejections, shadowing and a wrong-sort reference. The additional wrong-sort
native probe also rejects as KindsDoNotUnify. All eight source-scope
accept/reject observations now agree.

The eighth frozen CLI has SHA-256
`88215f397ed7c16ebf51e65c6d1144728b0ea4b8a87f206fdd8b457d27b10dd6`;
the frozen suite has SHA-256
`84225ff93748d40704fdc756b220b7d5d592e75f88dfae7d27c85da95b638cd1`.
The maintained 32-case cohort stays 31/32. The five official diagnoses retain
their original complete inputs. NewtypeInstance now reaches P5 typecheck and
reports an unconstrained type at `derive newtype instance Functor Foo`, instead
of UndefinedTypeVariable in the kind pass. The diagnosis comparison records
matching inputs and a changed first-blocker stage; canonical artifact divergence
remains unavailable. The other four compile outcomes are unchanged.

All eighth frozen frontend boards pass, retaining L1 904/908, L2 78/78 failing
and 409/413 passing, L3 50/50, L4 65/65, L5 101/101 and roles 12/12. The two-root
official runtime run in `/tmp/psrs-kind-runtime-focused-v8/` completes in
77.588 seconds: TypeSynonymsInKinds executes with exit zero and stdout Done;
NewtypeInstance stops at P5 typecheck. There are no incomplete compiler
verdicts. All 1280 runner inputs match the 1348-input build snapshot, which
remains unchanged. This is filtered evidence, not a new full runtime count.

The two smaller deriving observations in
`/tmp/psrs-kind-scope-deriving-probe-v1/` are both accepted by native. The target
accepts the monokind wrapper with explicit `P Type a`, but its polykind wrapper
with `P k a` reports the same unconstrained-type failure at deriving. The
newtype adapter currently reconstructs field variables from visible declaration
parameters only; the missing semantic kind-argument linkage remains a KN-09
obligation. Defaulting that free variable to Type or generalizing the adapter
independently would not establish the shared identity contract.

The eighth required-Wasmtime workspace validation in
`/tmp/psrs-declaration-scope-validation-v1/state.json` completes with 2628
passing, one failing and seven ignored tests across 79 targets. Cargo exits
101 for the existing same-sort per-use application regression; no test is
waived. The kind and typechecker targets pass 113 and 157 tests. Format and
all-target Clippy pass, all 1348 measured inputs remain unchanged, and all
36 changed or new Rust files remain within 500 lines. This iteration repairs
the declaration-scope boundary but does not complete KN-09 or establish a new
full-inventory runtime measurement. Formal runtime remains 332/340.

## Paired source type context

The eighth source checker used one map for both a variable's value and its
kind. `/tmp/psrs-kind-dependent-scope-v1/` records two resulting false
acceptances: `forall (k :: Type) (a :: k). a -> a` and a signature applying a
monokind `P` to `a`. Native purs 0.15.16 rejects both as KindsDoNotUnify. The
same cohort retains polymorphic `P`, nested forall and shadowing positives.
Its two spellings `P (a :: k)` and `P (a :: Type)` parse as row arguments, so
their native TypesDoNotUnify observations are not kind-ascription evidence.

Four further observations in `/tmp/psrs-kind-dependent-declarations-v1/`
disambiguate `P ((a) :: k)` as a genuine ascription, accepted by native, and
`P ((a) :: Type)` as a kind conflict. Native also rejects an earlier visible
declaration parameter mentioned in a later parameter annotation, for both
data and synonym declarations, as UndefinedTypeVariable. The standalone
signature's outer kind binders remain a distinct eligible scope.

Source checking now stores `KindedType` bindings in a paired context. Both
components use the common solver: kind inference reads the recorded kind,
while annotation denotation reads the bound value. Forall values are rigid;
shadowing and scope restoration retain their identities. Declaration scope
imports the existing checked kind binders without reallocating them. Reference
checking binds visible declaration parameters only after checking their kind
annotations. Visible synonym quantification examines free scoped identities,
excluding the signature's own hidden quantified variables. It no longer needs
annotation denotation to fabricate name-based type-variable values.

Five kind tests cover these acceptance and rejection interactions. Eleven
byte-preserved native source fixtures also run through both strict and lenient
driver entry points, including diagnostic origins. A separate maintained
polykind identity passes an Int payload through a constructor and actually
returns 42 in Node and Wasmtime. The native source hash and result are in
`/tmp/psrs-kind-source-scope-native-runtime-v1/summary.json`; the targeted driver
run records six passing tests and the existing same-sort failure. The focused
kind/typechecker targets pass 118 plus 157 tests.

Clippy found the old unused annotation-denotation entry point after the paired
context took ownership. The ninth frontend run and first workspace run were
intentionally interrupted (supervisor exit 130) before removing that path;
neither is complete validation. Final source measurement uses the tenth frozen
prototype and `/tmp/psrs-kind-source-scope-validation-v2/`.
This source context does not supply P5's missing semantic kind applications or
establish complete sorted binding, directional subsumption, scope/escape or
KN-09 acceptance. Formal full runtime remains 332/340.

The final tenth CLI is SHA-256
`72fe3d2d1920ae5fe6c5587ddc434f1258fcf5bf822a6fc7da01e9c02877d32b`,
and its suite is SHA-256
`4149cf52db1a67518da747934ef080b6d0beb919a619972eb1526652f6d4006d`.
The eleven-case frozen before/after comparison improves **5/11 to 11/11**, with
identical complete inputs: five false acceptances and one false rejection are
repaired, without losing any agreement. Original maintained observations remain
31/32 and the five official compile outcomes remain unchanged from the eighth
prototype. All frontend boards pass with their existing counts.

The newly accepted genuine ascription also executes with an Int payload in
`/tmp/psrs-kind-ascription-runtime-v1/`: the eighth CLI rejects its source as
KindsDoNotUnify; the tenth builds it, and Wasmtime exits 42 with empty output,
matching native Node's value 42. The exact Wasm hash and commands are retained.
The two-root official runtime run remains 1/2, with TypeSynonymsInKinds exit
zero and stdout Done; NewtypeInstance still stops at typecheck. It completes
in 55.996 seconds with no incomplete verdict, under the unchanged bounds.
Its 1283 runner inputs match the 1353-input frozen build snapshot.

The required-Wasmtime workspace finishes with **2635 passing, one failing and
seven ignored tests across 79 targets**. Cargo exits 101 for the same retained
per-use regression. Format and all-target Clippy pass. All 1353 source inputs
remain unchanged; all 39 changed or new Rust files are within 500 lines.
This is source-context progress with filtered runtime evidence. The complete
runtime inventory and commit/topic acceptance remain outstanding.

## Common binding and quantified scope contract

Five direct baseline regressions all fail before this repair in
`/tmp/psrs-kind-binding-baseline-v1.log`: public binding solves rigid cells,
overwrites an existing solution, admits an indirect alias cycle, interprets a
lexical forall binder through an equal-numbered solver solution, and captures
an outer unknown during quantified comparison. The original solver source in
`/tmp/psrs-kind-runtime-focused-v10/build-source/` matches the tenth frozen
source hash. These are algebraic operation failures, not new corpus counts.

The public binding function now poses the same equation as ordinary unification.
One private writer checks resolved occurrence, rigidity, allocated/live free
identities and level promotion. Promotion traverses recorded sort dependencies
and commits only after all checks succeed. Quantified comparison checks binder
sorts and alpha-renames both lexical bodies to a fresh local rigid inside one
transaction; no producer binder number is interpreted as a consumer cell.

Common scope checkpoints retain the whole graph. Exports are resolved, flexible
values and their kind dependencies move to the parent, and free local rigids
are rejected. Unique lifetimes reject expired identities in sibling scopes at
the same depth. Abort, failed export and failed quantified comparison restore
all substitutions, metadata, levels, rigidity and allocation state. Canonical
quantified denotation uses this contract and exports the complete ForAll.
Scratch kind-signature quantification now retains new identity facts together
rather than reserving only the allocation counter. The solver is split into
focused modules under `psrs-kind/src/solve/` before crossing the source limit.
P5 retains internal solver ownership failures instead of recoding them as
source KindsDoNotUnify; semantic mismatch classification remains unchanged.

Twenty kind regressions and one P5 cause-preservation regression cover these
contracts. Focused targets pass 138 kind and 158 typechecker tests. Targeted
required-Wasmtime driver validation passes seven tests; the existing same-sort
per-use application regression still fails. No expectation is weakened.

Six source observations in `/tmp/psrs-native-kind-scope-exports-v1/` separate
declaration generalization from equation scoping. Native accepts an unannotated
data parameter used under `forall (k :: Type) (a :: k)`, but rejects the analogous
synonym as VisibleQuantificationCheckFailureInType. Both flexible-sort forms and
both explicitly polykinded forms are accepted. The tenth target accepts all six.
Its synonym publication had lost the inner binder's source name and therefore
failed to recognize the free rigid semantic value. The check now uses the
solver-owned rigid identity, excluding the signature's own hidden parameters;
source names are only diagnostic display information. All six exact native
sources are maintained in driver fixtures and checked strictly and leniently.

A proposal to scope only the returned kind of every source forall was not
retained: source declaration generalization still needs the full elaborated
semantic type. Native's data-capture externs even publishes a kind containing
a free source name k; its unused-main compile acceptance does not establish
sound or equivalent checked-interface behavior. Raw CBOR and decoded externs
are retained. This evidence does not justify guessing Type, giving binders
nominal scope-number identity, or relaxing the common registered-scope check.
The source and term producers must preserve the full abstraction and
instantiation evidence under KN-09. Variable-sort validation of every binding,
source generalization, checked-interface scope validation and P5 integration
remain incomplete; the common scope operations do not establish those claims.

The eleventh full workspace run records 2656 passing, two failing and seven
ignored tests across 79 targets: the existing per-use regression and a source
layout violation, where scopes.rs and its test directory shared a module name.
The module is moved to scopes/mod.rs with identical contents. The focused
layout test passes; final validation is rerun against the twelfth frozen source.
The failed eleventh run is not presented as successful validation.

The final CLI SHA-256 is
`8b8044e946c4d96c1c7f171ba77005efdbf45ac3a398aac5a057aa4c209f54a9`;
its suite SHA-256 is
`1c7f9b3b1dd1c47f24fa3f64e99b188ec38cc7dbc3bcc88f94b2be710965a007`.
The twelfth frozen native cohorts retain 31/32, 11/11 and 5/8, with no lost
agreement; the new declaration-generalization cohort improves 5/6 to **6/6**.
The unchanged official failing/QuantificationCheckFailure3.purs reports
VisibleQuantificationCheckFailureInType in both native and the target kind
checker. Its foreign declarations exclude it from the L3 scoreboard denominator;
this is separate focused official-case evidence, not a new gate total.

All frontend boards retain L1 904/908, L2 78/78 failing and 409/413 passing,
L3 50/50, L4 65/65, L5 101/101 and roles 12/12. The final required-Wasmtime
workspace in `/tmp/psrs-kind-scoped-kernel-validation-v2/` finishes with **2657
passing, one failing and seven ignored tests across 79 targets**. Cargo exits
101 for the retained same-sort source regression. Format and all-target Clippy
pass; all 1360 measured inputs remain unchanged.

The twelfth filtered official runtime run considers three roots and agrees on
two, finishing in 106.306 seconds. BigFunction executes with exit zero and
stdout Done in 44.326 seconds, retaining the original compiler-only 8 GiB /
90-second bound. TypeSynonymsInKinds also executes with exit zero and stdout
Done; NewtypeInstance still stops at P5 typecheck. There are no incomplete
compiler verdicts. Guest timeout, engine stack, corpus and locked library are
unchanged. This is filtered evidence, not a replacement full inventory.
Formal runtime remains **332/340**, and complete-topic acceptance remains open.

## Semantic input checking and alpha-equivalence correction

The thirteenth frozen CLI is SHA-256
`3a190c5d2302491630dba5f93bff9d8007e86a60dfbf0c687896bac7e434d2f3`;
the suite is SHA-256
`c66cb92c61fcb72643918ef55ba8e14b77a6942c3fc08ed2fca1471ba73ad685`.
Its build records 1369 unchanged inputs. All frontend boards retain the counts
above. Raw native replay retains 31/32, paired source replay 11/11, forwarding
5/8 and declaration-generalization 6/6; these are separate cohorts.

The common constraint representation now retains implicit kind arguments
separately from ordinary arguments. Shared substitution, closure, free-variable,
occurs and equation operations traverse both. Saturated application of the
primitive Function constructor uses the same shape as an arrow; partial
applications and explicit kind applications retain their distinct meanings.

The new semantic checker validates resolved, alias-free terms with explicit
kind arguments. It checks the supplied kind itself, nested applications,
quantifier sorts, row element sorts, predicates and all live bindings against
their recorded sorts. Constructor schemas are closed and reopened without
interpreting producer IDs as consumer variables. Invalid context metadata keeps
its underlying cause without masquerading as an official source diagnostic.
Checked equations and argument operations restore the complete state on error.
Expired original variable identities are checked before normalization can erase
them. This is validation of the current graph, not a permanent certificate.

Nineteen new kind tests cover these contracts. Focused validation records
157 kind and 158 typechecker tests passing in
`/tmp/psrs-kind-semantic-check-tests-v6.log`. The required-runtime driver cohort
passes nine tests in `/tmp/psrs-kind-semantic-check-driver-v2.log`.

The native alpha-renaming cohort records acceptance, rejection, acceptance
when an unused bound name is changed first in the consumer and then in both
modules. Both accepted native programs execute with value 42. The three exact
source pairs are maintained as fixtures, preserving the raw native outcomes.
Target tests require alpha-equivalent acceptance under DEC-28 and still reject
different binder sorts. The old same-sort rejection expectation is corrected,
not skipped; this does not repair or establish P5 per-use argument elaboration.
The frozen CLI replay in `/tmp/psrs-kind-alpha-replay-v13/` also accepts all
three complete source pairs, retaining raw native agreement of 2/3.

P5 source production still drops semantic application evidence and some
qualified-type information. Its constructor schemas also require checking
before these stronger APIs can consume them. Source subsumption,
generalization, full checked interfaces and producer integration remain KN-09
obligations. No official corpus or runtime denominator changes follow from
the synthetic compatibility decision.

Final required-runtime workspace validation in
`/tmp/psrs-kind-semantic-validation-v1-final/` terminates zero: **2678 pass,
zero fail, seven ignore across 79 targets**. Format and all-target Clippy also
terminate zero. All 1369 compiler, fixture and manifest inputs remain unchanged.
The historical twelfth workspace failure above records the superseded
same-sort expectation; it is not the current validation result.
The initial source audit verifies that all 1297 runtime inputs match the frozen
1369-input build snapshot. All 53 modified or new Rust files remain within the
500-line limit (maximum 477). Baseline measurement settings, complete root
selection, corpus hashes, standard-library lock and runner hashes are unchanged.


## Full inventory acceptance, 2026-11-05

`/tmp/psrs-kind-runtime-full-v13/acceptance-audit.json` records the terminal-zero
full release run: **333/340**, recovering TypeSynonymsInKinds from the accepted
332/340 baseline with no lost agreement. All 333 agreeing guests exit zero.
There are no incomplete compiler verdicts. All 365 roots, 74 support sources
and the unchanged 25 FFI exclusions are accounted for. This records compilation,
validation and runtime completion; stdout is retained, not compared with upstream
goldens.

The remaining seven decompose as follows:

| First blocker | Program roots | Observation |
| --- | --- | --- |
| P5 kind check | Rank2Kinds | KindsDoNotUnify |
| P5 typecheck | NewtypeInstance | Cannot infer a monomorphic type; previously P5 kind UndefinedTypeVariable |
| P5 typecheck | PolykindBindingGroup2 | TypesDoNotUnify |
| P5 typecheck | PolykindInstanceDispatch | OverlappingInstances |
| P0 lex | StringEdgeCases, StringEscapes | Unpaired surrogate, DEC-16 |
| Runtime assertion | TCOMutRec | Expected an error to be thrown; DEC-23 boundary |

NewtypeInstance is the only changed residual observation. The other six are
unchanged. TypeSynonymsInKinds executes with stdout Done in 24.637 seconds.
Four workers complete the full run in 2059.842 seconds. BigFunction executes
with stdout Done in 41.095 seconds after the pool exits, preserving its original
compiler-only 8 GiB / 90-second bound. Guest timeout remains ten seconds and
engine stack remains 524288 bytes under Wasmtime 48.0.1.

The final audit verifies 1297 archived compiler inputs and 72 additional
validation inputs against the 1369-input frozen build and full-workspace
snapshot. All 439 corpus sources and 483 locked library payloads are unchanged.
Library revision e3ff8e67765378f8d55705ca9a4cb0faf62fca68 and fingerprint
`fnv1a64-v1:fdb4277b63c2ecb3`, complete root selection, runner hashes, exclusions
and measurement settings match the accepted baseline. Both executable hashes
are recorded above. Source association is verified for the uncommitted worktree;
no new commit association is asserted.

A separate producer audit in `/tmp/psrs-kind-producer-schema-audit-v1/` shows
that `data A (a :: forall k. k -> Type) = A` publishes a generalized sort for k,
whereas explicitly annotating k with Type produces a well-sorted schema.
The semantic checker rejects the first supplied schema and accepts the explicit
and monomorphic controls. This localizes a source-producer contract gap; it
is not an official-case recovery or proof that this alone causes Rank2Kinds.
Full source elaboration must share sort equations with the published semantic
value before stronger checked operations can be adopted. The broader kind
normal-form topic, KN-09 and #101 remain incomplete.

## Source kind-template refinement after the thirteenth measurement

The schema probe above is now a maintained regression. Its baseline test in
`/tmp/psrs-kind-producer-schema-audit-v1/regression-before.log` fails because
the published scheme generalizes an extra sort variable. The declaration-kind
producer now refines normalized provisional kind terms before generalizing
unknowns. Source and explicit checked inputs use one semantic inference engine:
the source context synthesizes implicit arguments, while checked input still
requires them. Local constructor heads keep live solver identities; imported
heads pass through lexical closure. This preserves equations that determine an
inner forall binder's sort from its body.

Leading signature binders now have their inferred sort metadata installed in
the owning solver. Implicit arguments remain in ordinary applications and class
predicates, including unused predicate parameters. A failed refinement restores
the complete state and removes the rejected schema. Missing-head recovery while
checking uses cannot republish that declaration as checked. The official
QuantificationCheckFailure test still checks the native diagnostic; its malformed
implicit-before-explicit schema is inspected at the provisional owner and is
absent from the public checked environment.

Five new tests cover direct and standalone nested-forall annotations, an imported
alias plus module recheck, unused predicate arguments, rollback, provisional
quantification evidence and rejected-schema recovery. Focused validation passes
162 kind and 158 typechecker tests. The independently compiled public-API probe
now validates all three schema controls, including the previously malformed
unannotated forall. Native purs 0.15.16 accepts the direct inferred, explicitly
sorted and standalone signature programs; these native runs establish compile
acceptance only.

The fourteenth frozen CLI is SHA-256
`a17e1a3bb6ee878c7d19ae66aa07a9be8322103053c6a69419618893f0c3fc07`;
the suite is SHA-256
`84b41b5ef8758c2144a696396e7ecf9946e263e43b0055b439692169b418ce0a`.
All frontend boards retain their counts. Raw native cohorts retain 31/32,
11/11, 5/8 and 6/6. The input audit verifies 1371 frozen inputs unchanged;
55 modified or new Rust files stay within 500 lines (maximum 477).

The filtered official runtime run considers three roots and agrees on two,
terminating zero in 133.691 seconds. TypeSynonymsInKinds executes with stdout
Done in 56.479 seconds. BigFunction executes with stdout Done in 77.150 seconds,
retaining its compiler-only 8 GiB / 90-second bound. NewtypeInstance remains
blocked at P5 typecheck. These executions overlap full workspace validation;
they are not a serial performance comparison. There are no incomplete compiler
verdicts and no changed outcomes in this cohort.

The complete mandatory-runtime workspace terminates zero with **2683 passing,
zero failing and seven ignored tests across 79 targets**. Formatting and
all-target Clippy terminate zero; all 1371 inputs remain unchanged. Evidence is
in `/tmp/psrs-kind-producer-validation-v1-final/`.

The fourteenth full runtime inventory in `/tmp/psrs-kind-runtime-full-v14/`
terminates zero and retains **333/340**, with no recovered or lost agreements
and no changed residual failure observations. All 365 roots, 74 support sources
and 25 unchanged FFI exclusions are accounted for; all agreeing guests exit zero.
There are no incomplete compiler verdicts. Four workers finish in 2057.173
seconds. BigFunction executes with stdout Done in 43.621 seconds under its
original compiler-only 8 GiB / 90-second bound.

The final audit verifies 1299 archived compiler inputs plus 72 additional
validation inputs against the 1371-input build and workspace snapshots. All
439 corpus sources and 483 locked library payloads remain unchanged. Corpus,
runner, locked revision and fingerprint, root selection, exclusions and all
measurement settings match the thirteenth run. The formal 333/340 measurement
now also applies to this fourteenth frozen snapshot; it does not claim a new
committed revision. Full source type elaboration, directional kind subsumption,
term-level implicit arguments and complete checked interfaces remain open under
KN-09.

## Directional kind checking baseline during full-runtime validation

The independent eight-case cohort in `/tmp/psrs-kind-subsumption-boundary-v3/`
records purs 0.15.16 compile observations and exact-source replay with the
fourteenth frozen CLI. Native accepts six programs and rejects two with
KindsDoNotUnify. Both `check-program-kinds` and `check-program` agree on **2/8**:
they reject both native negatives but also all six native positives. This is a
new synthetic baseline, not an extension of the original 32-case denominator or
an official scoreboard measurement.

The cohort covers vacuous expected quantifiers at Type and Symbol, a preserved
polymorphic identity versus an explicitly monomorphic identity, and quantified
arrow domains. The dependent arrow-domain pair distinguishes direction:
a constructor accepting `Type -> Type` can be checked where one accepting
`forall k. k -> Type` is expected; reversing those domains rejects. Vacuous
domains admit both directions. These distinctions cannot be implemented by
replacing quantified equality with a symmetric permissive comparison.

An earlier six-case observation used constructors whose own elaborated result
retained an undetermined implicit argument. Native rejected three of those as
QuantificationCheckFailureInType, before the intended use was checked. Those
raw observations are preserved in the first cohort. Empty data declarations in
the final cohort remove that separate constructor-publication blocker rather
than changing or overlooking its outcome.

A relation-only Rust experiment uses the actual current Kind vocabulary and
KindState, following reference Kinds.hs subsumesKind: contravariant arrow domains,
expected skolemization, actual instantiation, unknown-arrow shaping and the
ordinary shared equation fallback. Its rule traces match all eight intended
relations. It also confirms that an actual identity kind instantiated before
entering the expected quantifier rejects because its older unknown would capture
a younger rigid; preserving the quantified schema accepts. Late-codomain failure
restores the entire state, and unknown-arrow shaping succeeds through the common
binding operation. This supports keeping the existing scope kernel's rejection.

The experiment does not elaborate source values or provide checked coercion
or abstraction evidence. It has not recovered an official program and is not a
replacement compiler or acceptance measurement. Integration still requires the
source producer to retain schemes, synthesized argument values and any evidence
needed when principal and expected kinds differ. The explicit checked-term
validator's kind equation must not be weakened to hide that missing evidence.


## P5 declaration binder loss: independent field and deriving evidence

The fifteenth frozen CLI still rejects the official NewtypeInstance program at
P5 typecheck. Its reduced native-positive deriving example remains in
`/tmp/psrs-kind-scope-deriving-probe-v1/`: the explicit `forall k` declaration
fails with an unconstrained monotype, while the monokind control succeeds.

A separate copy of the current fifteenth compiler in
`/tmp/psrs-newtype-kind-boundary-v1/workspace/` adds observation-only tracing to
constructor registration and newtype-field elaboration. The source snapshot,
instrumented source, build logs, CLI, exact worker request and response, and raw
stderr are retained there. Its complete-input diagnosis has the same first
blocker and fourteen diagnostics as the frozen uninstrumented compiler.
At the second deriving expansion, the checked declaration schema quantifies
kind variable 141, but the field environment contains only `a = _T308`.
Elaborating the field `P k a` allocates a new `_T309` for `k`; that exact unknown
is the final monotype diagnostic. Constructor registration independently
quantifies the newly allocated ordinary `k` and marks it visible, alongside
`a`, rather than retaining the declaration's kind argument and its relation to
`a`'s kind. Numeric IDs here identify this archived observation only.

Two additional exact-source native controls isolate ordinary field access from
deriving. Both declare `newtype F :: forall k. k -> Type` with field `P k a`.
Native accepts `unwrap :: F Int -> P Type Int` and rejects the corresponding
`P Symbol Int` result with TypesDoNotUnify. The fifteenth frozen compiler rejects
both at the same return expression, reporting a distinct unspecialized unknown
against Type or Symbol. The native rejection itself shows `P @Type @Type Type`
versus `P @Type @Type Symbol`. Sources, hashes, raw native JSON and target output
are archived under `field-Type` and `field-Symbol`, with their observations in
`field-scope-state.json`. This is a new two-case investigation cohort, not a
change to any existing denominator.

The same archive also retains two native runtime controls with a payload-bearing
`P` constructor. One unwraps `F Int` into `P Type Int`; the other unwraps
`F "tag"` into `P Symbol "tag"`. Both construct the wrapper, call unwrap, read
the payload and return 42 under Node with empty stderr. The fifteenth frozen
compiler rejects both at unwrap with the corresponding Type or Symbol versus
unknown mismatch. `field-runtime-state.json` records exact source hashes,
commands and outcomes. Native execution supplies the intended future behavior;
no target artifact exists for these rejected programs.

The clean reference files at PureScript checkout
`1d4bcef2e7bb111245b81ea781cd2c313b8a93a1` corroborate that ownership.
`TypeChecker/Kinds.hs:inferDataDeclaration` scopes the complete leading signature
binders over fields and puts their explicit kind applications into constructor
result signatures. `TypeChecker/Deriving.hs:deriveNewtypeInstance` obtains both
kind arguments and ordinary arguments from the elaborated newtype head and
substitutes them jointly into the checked wrapped type. File hashes and the
reference revision are recorded in the investigation state.

This locates a shared P5 declaration-instantiation gap rather than a newtype-only
rule: the signature binder must retain its semantic value, its sort and its
connection to ordinary parameter kinds in constructor schemes, field templates
and deriving uses. Independent kind and type instantiations cannot reconstruct
that relation. Setting the field variable to Type, generalizing an extra
ordinary variable, or accepting the final unknown would hide the missing
semantic evidence. KN-09 therefore still requires the common semantic kind
application and binder model, followed by explicit checked-interface transport
and erasure; this investigation makes no additional compile or runtime claim.


## Whole-use kind renaming before declaration argument integration

The six-file kind-sharing change previously tested in isolation is now applied
to the main checkout through the before/after hashes in
`/tmp/psrs-kind-subsumption-work-v1/pending-patches.json`. Only the kind-sharing
entries were applied; the isolated copy's old given-rigidity policy and its
kind-subsumption experiment were not copied. The fifteenth accepted 334/340
snapshot and its artifacts remain unchanged.

The old `instantiate_use` instantiates an outer type variable's kind with one
map, but structural forall freshening writes its original kind back over the
fresh binder. A nested binder sharing that kind therefore points to the old
producer cell. Separately freshening visible binders and constraint arguments
loses the same relation. The archived direct baseline in
`/tmp/psrs-kind-subsumption-work-v1/kind-sharing-before-v1.log` has one failing
regression and 28 passing filtered tests. The affected main source files match
that experiment's pre-change hashes.

`copy_type_variables` now owns copying type identities and their recorded kinds.
Scheme instantiation shares one kind renaming across invisible and visible
binders, nested structural foralls, the body and constraint arguments.
Structural alpha-renaming applies that map to resolved kind metadata; it does
not independently instantiate unmapped free kinds. Opening a structural forall
likewise keeps the surrounding free kinds. Both ordinary instantiation and
rank-N subsumption use this opening operation. Removing only the old overwrite
would be incorrect: direct alpha-renaming must preserve its free context.

Five maintained tests in `tests/binding_kinds/instantiation.rs` cover free-kind
preservation, sharing with structural binders and solved aliases, visible and
invisible binder sharing, body/constraint sharing in both scheme operations,
and structural opening. The sharing test also binds the outer variable at Int,
opens the inner quantifier and checks that binding it at a symbol literal fails
with KindsDoNotUnify at the supplied span. The original binding test module is
split before exceeding the maintained-source limit. Current typechecker tests
pass **163/163**. The sixteenth complete mandatory-runtime workspace passes
**2691 tests, zero failures and seven ignored across 79 targets**. Formatting and
all-target Clippy pass. The frozen frontend boards retain L1 904/908, L2 failing
78/78 and passing 409/413, L3 50/50, L4 65/65, L5 101/101 and roles 12/12.
Original raw native cohorts remain 31/32, 11/11, 5/8 and 6/6 separately. All five
focused official observations have the same complete inputs and diagnostics as
the accepted fifteenth snapshot. The build and workspace snapshots match all
1374 inputs, with no source changes during validation. Complete runtime in
`/tmp/psrs-kind-runtime-full-v16/` terminates zero and is fully audited at 334/340,
with no recovered or lost agreements or changed residual failure observations. This is an operation-invariant repair, not evidence that declaration
kind arguments or the three remaining official compiler cases are implemented.
The sixteenth audited runtime retains **334/340**. This confirms the invariant
repair without recovering another official program.


The sixteenth frozen CLI is SHA-256
`6457e3792bacf4c953b811412a6a5b114d4aeff6e632f5d565e8ea7d28323377`;
the frozen suite is SHA-256
`3ab345fc062752489e846d5eb7defad24a55acff039e26668ea2be5e195610ba`.
`/tmp/psrs-kind-sharing-main-v1/` retains the hash-guarded applied file list,
before-source copies, component and binding-behavior logs, official comparison
and input audit. `/tmp/psrs-kind-sharing-validation-v1-final/` retains full
workspace, format and Clippy logs. The runtime runner matches 1301 compiler
inputs plus 73 additional validation inputs; all 63 changed maintained Rust
files remain within 500 lines, with a maximum of 491.


The sixteenth full runtime audit accounts for all 365 roots, 25 unchanged FFI
exclusions and 74 support sources. It verifies all 1374 inputs, 439 corpus sources
and 483 unchanged locked library payloads. Four workers complete in
2106.561 seconds; BigFunction executes in 43.860 seconds under its original
8 GiB / 90-second compiler-only bound. Corpus, runner, lock and all limits match
the preceding run. No incomplete compiler verdict remains. The six residual
programs and their complete failure observations are unchanged. The acceptance
audit and actual terminal status are archived in the runtime directory; no new
committed revision is claimed.


## Semantic constructor signature producer experiment

`/tmp/psrs-p5-semantic-bridge-v1/` contains an isolated copy of the exact
sixteenth compiler inputs. None of this experiment is merged into the main
checkout or included in its audited 334/340. It exports a closed semantic
constructor type through the existing Kind vocabulary and ClosedKinds closure,
retaining declaration kind arguments, ordinary parameter sorts, visibility,
constraints and source provenance. It adds no private kind model.

Provisional constructor scopes retain the source checker's bound type values.
Only after declaration kind checking and generalization finish does the producer
instantiate final named schemes in a separate solver copy. Declaration scheme
parameters are universal while forming that interface. Each successful closed
template is checked again in a fresh graph and context, independently of
unrelated failed declarations. The common semantic elaborator returns normalized
sorts, infers unknown function-kind shapes through the shared binding operation,
and keeps constrained denotation rather than discarding dictionary requirements.
Declarations with source-kind diagnostics cannot publish checked kind schemas
or sibling constructors.

Source-kind acceptance is a different contract from successful constructor-type
generation. The result API exposes Missing or Rejected errors when it cannot
provide a checked signature. A retained boundary case is
`data D f = D (forall (k :: Type) (a :: k). f a)`: purs 0.15.16 accepts the bare
declaration, but subsequent nominal and polymorphic uses reject, including an
undefined k observation. That bare acceptance does not prove a closed usable
interface. The experiment preserves kind-source acceptance while explicitly
rejecting its constructor signature; the original semantic validator and scope
checks are not weakened. P5 must handle the result before checked THIR publication.
This remains an inference/interface obligation, not a completed language feature.

Six new tests exercise a declaration binder used both as a field value and as a
parameter kind, qualified-field kind arguments, an explicitly sorted unused kind
parameter, failed sibling publication, module diagnostic origin and the explicit
rejected-signature boundary. All **168 kind tests pass**; formatting and
workspace all-target Clippy pass. The initial unannotated unused-parameter probe
is retained as a native rejection; the positive test uses the separately
native-accepted annotated source. No native outcome or existing denominator is
rewritten to make the test pass.

The frozen prototype CLI is SHA-256
`6d72e5c3c2ddaf29a0b266a8b894579c49ea121f941db4e11adf88c57a7e2fdf`.
Against unchanged NewtypeInstance and its loaded library dependencies, it
produces **71/71 checked constructor signatures and zero kind diagnostics**.
The complete user input fingerprint and all fourteen P5 diagnostics match the
sixteenth frozen compiler exactly: the monotype failure is still present.
The inventory, worker request and response, source hashes and validation logs
are archived in state.json. This is constructor-metadata evidence, not an
additional accepted program or target execution. Full prototype workspace tests
and scoreboards have not been run. P5 consumption, a common type/value and kind
graph, complete interface transport and checked erasure remain required.

### Source-value fidelity follow-up

The initial 71/71 constructor inventory proves checked metadata shape and sorts,
not that every generated type preserves its written source. Two native-accepted
controls exposed that distinction. A field `Proxy (F :: Type -> Type)`, where
`F :: forall k. k -> Type`, must retain `Proxy @(Type -> Type) (F @Type)`.
Erasing the ascription instead produced a well-sorted but different application.
For `DuplicateAt :: forall k. (k -> Type) -> k -> Type` with body `Pair f f`,
the use `DuplicateAt F a` must check `a` before substitution and retain the same
`F @k` twice, even though the alias body discards `a`. Raw HIR expansion lost
that choice. The retained baseline has **172 passing and two failing** kind
checks; both sources are independently accepted by purs 0.15.16.

The isolated follow-up now elaborates written source arguments before beta
reduction. Semantic applications share the same application operation as the
explicit-term checker. Alias substitution consumes those checked values and
implicit kind arguments; it does not duplicate fresh source interpretations.
Ascriptions select and retain implicit arguments. Saturation is checked after
substitution, so a checked partial alias argument may be applied or discarded
by the enclosing alias. A failed elaboration restores the complete solver state.
The current component run has **177 passing kind tests**. Added checks assert
exact field types for both original counterexamples, applied/discarded/nested
partial aliases and imported aliases, and check rejection plus rollback for
invalid ascriptions and discarded arguments with invalid kinds. An empty row's
explicit `@Type` application remains in the expected record type.

The current producer validation copy is
`/tmp/psrs-kind-source-fidelity-v1/workspace`; its manifest and step results are
archived beside it. It combines the revised producer with the existing main P5
consumer, separately from the unfinished consumer representation migration in
`/tmp/psrs-p5-semantic-bridge-v1/workspace`. Earlier prototype Clippy/build,
168-test and 71-constructor results belong to their archived source, not to
these new files. This follow-up remains unmerged and has no new runtime gate
acceptance. Full semantic transport and consumer integration remain KN-09.


The follow-up validation completed on 2026-11-06 in Asia/Shanghai. Required-runtime
workspace tests pass **2706 tests, zero failures and seven ignored across 79
targets**; formatting, workspace all-target Clippy and the release CLI build
also pass. The frozen frontend suite retains L1 904/908, L2 failing 78/78 and
passing 409/413, L3 50/50, L4 65/65, L5 101/101 and roles 12/12. Four additional
native positive controls accept; two invalid ascription/discarded-argument
controls reject with KindsDoNotUnify. Validation manifests remain unchanged.
The first full-test compilation attempt exhausted the /tmp filesystem; its
failure is archived, and the successful rerun uses the repository target on
/home. No failed test run is reported as successful.

The new frozen CLI SHA-256 is
`f368fc0f2faf7f3d3488c8c52d8bc5fd39ac30a06a650066fc95820c5b6c32d7`.
It again yields 71/71 checked constructor signatures on NewtypeInstance's
complete input, with zero source-kind diagnostics and the exact same fourteen
P5 failures. Acceptance details are in the follow-up acceptance-audit.json.
This is still an isolated producer result: the separate consumer migration
currently fails to compile, and full follow-up runtime acceptance has not run.
All 1374 main v16 compiler/fixture inputs remain unchanged, so the published
runtime gate continues to refer to that earlier 334/340 measurement.


### Shared inference graph and P5 consumer migration

The isolated semantic graph now owns HM inference levels independently of
lexical skolem lifetimes. A binding lowers its complete value and sort dependency
graph together, plans all changes before writing, and rejects a younger rigid
variable even when it is reachable only through recorded sort metadata.
Generalization can request unsolved cells in dependency order, including a sort
allocated after its consumer. Strict graph queries reject missing metadata,
cycles and expired solved aliases before resolving away their identities.
Algebraic kind equations still explicitly permit untyped cells; that raw entry
point does not claim checked sorting. The existing semantic validator retains
its stronger contract.

Two direct binding regressions fail before the change: levels remain too young,
and a rigid sort dependency escapes. Six graph regressions pass after it, along
with the preceding component cases: **183 kind tests**. The separate validation
copy `/tmp/psrs-p5-shared-arena-v1/` combines that kernel with the original main P5
consumer. Required-runtime workspace tests pass **2712 tests, zero failures and
seven ignored across 79 targets**, with formatting, workspace all-target Clippy,
release build and all frontend counts unchanged.

The next producer API elaborates a semantic application through the same source
owner and returns both its normalized type value and kind. A class predicate
retains its own implicit arguments and contextual instantiation of its argument:
`C F` where C expects Type -> Type keeps `F @Type`. It checks only the output's
reachable context, and rolls back completely on error; it does not replace the
existing whole-live-graph validator. Canonical predicate construction and
projection, and complete structural/reference traversal, are shared operations.
Two additional regressions give **185 passing kind tests**. This kernel's
separate copy `/tmp/psrs-p5-semantic-predicates-v1/` passes **2714 workspace tests,
zero failures and seven ignored across 79 targets**, with required runtime,
formatting, all-target Clippy, release build and unchanged frontend counts.
Both copies replay unchanged NewtypeInstance with 71 checked constructor
signatures, zero kind diagnostics and the same fourteen P5 failures. Neither
copy establishes recovery or a replacement full-runtime gate.

The actual consumer migration remains in
`/tmp/psrs-p5-semantic-bridge-v1/workspace`. It has removed the independent type
allocator, substitution, kind, rigidity and level tables in favor of the common
graph. Binder sorts are owned by quantifiers; instantiation must carry kind
applications and class kind arguments through the full semantic tree. The
migration routes constructor registration, patterns, coverage and newtype
underlying-field selection through the producer's checked constructor signature.
Missing/rejected interfaces are explicit errors. Underlying-field selection
instantiates the constructor jointly and unifies its result with the saturated
newtype use, retaining the same kind argument instead of re-reading field HIR.
Value interfaces use one semantic closure. Instance interfaces close their head
and contexts jointly as Constraint-sorted roots, avoiding a fabricated Type body.

These are source changes under construction, not passing P5 acceptance. That checkpoint's
library compile reports **50 errors**. Its own formatting check
passes, while workspace tests and Clippy stop at compilation with exit 101;
these are not the passing compatibility runs above. Constraint lifecycle,
comparison, source signature elaboration, checked erasure and unit-test migration
remain incomplete. The migration's own check logs remain separate from the
passing kernel-plus-original-consumer runs above. Full migrated-program and
runtime evidence are absent. All 1374 main v16 compiler/fixture inputs remain
unchanged, and the formal runtime measurement stays 334/340.

### Written binder identity must survive synonym elaboration

A new native differential control exposes an existing false acceptance in v16:

```purescript
type T = forall a. a -> a
foo :: forall (a :: Type). T
foo = bar where
  bar :: a -> a
  bar x = x
```

purs 0.15.16 rejects with TypesDoNotUnify; the frozen v16 compiler accepts it.
The alias's a must not replace the written outer binder in the annotation scope.
A directly written forall identity function is accepted by both, and the
alias-only form with no outer binder is rejected by both with
UndefinedTypeVariable. The three-case cohort is archived in
`/tmp/psrs-p5-semantic-bridge-v1/scoped-alias-probe/`; it is separate from the
original raw native cohorts and does not change their denominators.

The official implementation's TypeChecker/Types.hs checks kinds before synonym
expansion and retains the scoped-variable list separately (the comment cites
upstream #2542). `kindOfWithScopedVars` in TypeChecker/Kinds.hs returns both the
elaborated type and written binder information. The v16 P5 signature path
expands raw aliases before elaborating, loses ascription choices, and reconstructs
scopes by name. Fixing that source boundary requires retaining written binder
identity and provenance alongside the complete semantic value, including source
hole/wildcard tracking. The constructor producer or a well-sorted closed type
alone cannot certify that source relationship. This false acceptance remains
unfixed; KN-09 and the full P5 integration stay open.


### Source signature provenance and remaining P5 consumers

The isolated source producer now returns the normalized semantic value together
with written leading binder identities, names, ranges and visibility, plus the
original wildcard/hole values and their lexical contexts. It determines the
written leading prefix before alias expansion. Quantifiers introduced by an
alias, or written inside an alias argument, do not become annotation-scope
names. Semantic checking and alias normalization reabstract temporary skolems
back to the original lexical binder identities; equal numeric solver-cell ids
cannot capture those binders. These source artifacts still require body checking
and generalization; they are not closed checked interfaces.

A source wildcard regression also exposed a common scope-exit defect: promotion
resolved a solved sort alias before retaining its metadata edge. The promoted
value then referred to an expired sort cell. Promotion now uses the common raw
dependency order, preserving solved sort aliases and planning all promotions
before mutation. It retains the existing rigid-escape and invalid-context checks.
The isolated kind kernel passes **196 tests**, including the source identity,
hole provenance, principal-kind query, rollback and promotion regressions.

The compatible copy at `/tmp/psrs-p5-source-signature-v1/` combines that kernel
with the original main P5. Mandatory-runtime workspace validation passes
**2725 tests, zero failures, seven ignored across 79 targets**; formatting,
all-target Clippy and the release build pass. Its frozen frontend run retains
L1 904/908, L2 failing 78/78 and passing 409/413, L3 50/50, L4 65/65,
L5 101/101 and roles 12/12. All 2347 recorded source/fixture inputs are unchanged.
This validates producer compatibility, not the unfinished P5 consumer migration.
No new full runtime measurement or gate recovery is claimed.

The actual migration now uses this producer for declaration signatures and
opens written binders through fresh identity maps. Holes and wildcards retain
full inferred values instead of requiring an unsolved cell id. Expected-type
checking and inherited method evidence open owned forall telescopes before
skolem checking. Visible type application reads the binder's immutable sort and
substitutes through the remaining dependent telescope. Free-variable and occurs
queries consume the common semantic traversal, including binder sorts and
predicate kind arguments. Instance heads retain the elaborated class kind
arguments; newtype dictionary transformations carry those arguments and validate
the resulting explicit predicate. Scheme freshening transports the entire
predicate through the shared per-use maps, and constraint partitioning observes
kind-only dependencies. Three new P5 regression tests cover those kind-only
scheme uses; they have not executed because the crate still fails compilation.

The actual library check has moved from **50 to 19 compile errors**, archived as
`consumer-check-v13.jsonl` through `consumer-check-v18.jsonl` under
`/tmp/psrs-p5-semantic-bridge-v1/`. Its own full validation in
`migration-validation-v2/` passes formatting, but workspace tests and Clippy
both stop at compilation with exit 101. No successful migrated P5 execution is
claimed. Remaining ownership work includes full superclass templates, wanted
construction and instance/given matching; quantified comparison with lexical
sorts; role-sensitive substitution; shared source elaboration at ascription and
other legacy entry points; checked kind-argument erasure; and stale unit fixtures.
In particular, arbitrary lexical binder ids must not be used to reconstruct
source names during expected-type checking. Source names at the remaining
entry points need the same written-binder artifact, not a global name lookup.
The native alias-scope false acceptance above remains unreplayed against a
working migrated compiler. All 1374 main v16 inputs remain unchanged, and the
formal runtime measurement stays **334/340**.


### Program-wide declaration order and superclass interfaces

The isolated class interface producer retains complete subclass kind parameters,
ordinary parameters and superclass predicates in one lexical closure. It checks
Constraint-sorted roots directly, using the same source elaboration and alias
owner as Type-sorted signatures. Superclass instantiation substitutes both
argument lists from the existing use; missing interfaces and wrong arities are
explicit errors. The P5 prototype now consumes that interface for dictionary
construction, superclass search and Coercible given closure. Wanted construction,
instance-context substitution and same-relation primitive residuals retain the
existing predicate's kind arguments. These source changes remain unexecuted P5
integration: the latest actual library check still has **12 compile errors**.

The first complete NewtypeInstance input inventory checked 43/47 class interfaces.
Alt, Alternative, BooleanAlgebra and CommutativeRing rejected because the published
class kinds had already generalized a provisional superclass parameter. Diagnosis
located the owner in declaration ordering: binding groups covered one module,
while modules were visited in input order. An earlier child module copied its
parent's unfinished kind; the later parent definition could not refine that copy.
Two new program-level regressions fail before the repair: an inferred child
publishes an erroneous polymorphic kind, and a Symbol-sorted child fails to
report KindsDoNotUnify against a Type-sorted superclass. Both exercise both module
orders. purs 0.15.16 accepts the positive source and rejects the negative with
KindsDoNotUnify in both orders. The malformed exploratory worker requests and
an exploratory empty import list are archived separately and supply no evidence.

Declaration SCCs now span the complete input program. Each declaration still
retains its module identity for diagnostics; external checked imports remain
outside that graph. All **209 isolated kind tests pass**, including superclass
closure, source-root rollback, alpha-equivalence and ordering tests; kind-crate
Clippy passes. The complete official NewtypeInstance input now generates **47/47**
class interfaces. This is producer evidence, not acceptance of its deriving body.
The main checkout independently reproduces both ordering failures, and now
contains the ordering repair plus two regressions. The broader unfinished P5
migration stays isolated. The main v17 full measurement below verifies the
ordering change independently.

The intermediate kernel203 compatibility workspace run is invalid as an acceptance
measurement. Concurrent source checkouts shared one Cargo target directory: tests
could execute an overwritten binary, and driver doctests ultimately failed with
a missing typechecker rlib (terminal exit 1). Its partial test count must not be
published. The frozen release frontend suite was copied before the later release
build and retains the original counts, but does not validate migrated P5.
Replacement kernel209 compatibility validation uses a separate target directory
at `/home/biu/Projects/purescript-rs/target/p5-class-compatible-v2`; actual migration,
observation and main validation use separate target directories as well. No frozen
source or failed log is overwritten to turn the failed run into a success.


### Main v17 acceptance: complete program kind ordering

The frozen main release completes the full 365-root inventory on 2026-11-07
(Asia/Shanghai), retaining **334/340**, all agreeing guests exiting zero. The
25 FFI exclusions, 74 support sources and all six residual failures are unchanged
from v16, including their recorded failure observations. No compile verdict is
incomplete. Four workers finish in **2096.838 seconds**; BigFunction completes in
**42.847 seconds** with the original compiler-only 8 GiB / 90-second limit.
Engine, guest/stack limits, runner, corpus and the locked standard library remain
unchanged. All 1302 runtime compiler inputs, 73 extra validation inputs, 439 corpus
sources and 483 library payload files are verified. The full runner writes its
summary only after checking all frozen inputs; the final log ends in BOARD
COMPLETE. The original process handle has since expired, so no recovered process
exit code is claimed. The measured guest exit codes and full-inventory completion
are retained in `/tmp/psrs-kind-runtime-full-v17/acceptance-audit.json`.

The main snapshot passes **2693 workspace tests, zero failures, seven ignored
across 79 targets**, with mandatory Wasmtime enabled. Formatting, all-target
Clippy, CLI/suite release builds and all frozen frontend boards pass. Counts stay
L1 904/908; L2 failing 78/78 and passing 409/413; L3 50/50; L4 65/65;
L5 101/101; roles 12/12. Two new kind regressions fail before the repair and the
kind crate now passes 164 tests. The four source-identical native compile
observations improve from 3/4 to 4/4: child-first ordering no longer accepts the
invalid Symbol-sorted subclass. These are a separate cohort from the earlier
native controls; their denominators are unchanged. The six-case runtime cohort
retains all three controls and the same three P5 blockers before the full run.

The main CLI hash is `740a56acccd009509c796b48830c27b427a53498c666fc15e147d3a70195f3b5`;
the frozen suite hash is `cb565063512f7c96c4f9a5ed8cc077d5aa8ae3a4bcd90c7092e669243f806dad`.
This is an uncommitted snapshot based on d7632b78. Its review patch against v16
changes only program-wide declaration ordering and the two regressions; previous
work and output/ are preserved. The broader P5 semantic migration is still
isolated and incomplete. No new runtime recovery or gate completion is claimed.

### Isolated substitution and quantified-equation follow-up

The isolated kernel209 copy, with original main P5, completes independent-target
validation with **2738 tests passing, zero failures, seven ignored across 79
targets**, formatting/Clippy/release success and unchanged frontend board counts.
That copy validates producer compatibility, not the migrated P5 consumer.

A later audit found that common substitution removed shadowed mapping keys but
did not prevent free replacement variables from being captured by a nested
forall. Three focused regressions fail before the repair; an unused replacement
control already passes. Substitution now renames only binders that an actual
replacement would capture, respects outer scope in binder sorts, and inserts
replacement terms once. The full isolated kind suite then passes 213 tests.
A common quantified-equation opener adds binder-sort comparison, one shared
rigid identity, explicit scope completion/abort and complete rollback. Six scope
and ownership regressions bring the isolated kernel to **219 passing tests**;
kind-crate all-target Clippy passes. The P5 unifier is source-wired to this opener
while retaining its row equations and complete inference-state rollback.

The actual migrated P5 still has **nine library compile errors** and has not
executed. Matching, role-aware substitution, checked erasure, expected-value
forall scope ownership and legacy source entry points remain open. In particular,
opening expected binders cannot justify publishing the original forall over a
body whose expression types still use fresh skolems. The existing checked-value
binding/reference boundary must retain those scopes before lowering can erase
semantic kind arguments. This is a remaining contract obligation, not runtime
acceptance of the new unifier. The substitution/opener changes have not been
copied into main or included in its v17 measurement.


The prototype now source-wires expected-forall closing through the existing
checked-value definition/reference boundary. The definition keeps the actual
opened binder identities used by its implementation; a separate reference carries
the requested alpha-equivalent type, and the wrapper owns a fresh result scope.
Ascription retains that adapted scope. Three anonymous value programs compile
with purs, and the caller-unknown negative reports EscapedSkolem. New P5 tests
require checked THIR verification and the same rejection; they remain unexecuted
because the library still has nine compile errors. This records a source-level
repair under construction, not a proved erasure contract or main integration.


### Role-directed rewrite migration checkpoint

The isolated P5 candidate now uses the shared semantic substitution walker to
prepare capture-safe binders without inserting pending replacement values.
Three new kernel tests verify alpha-equivalence, unchanged free variables,
nested shadowing, binder sorts and unused mappings. The kernel suite passes
222 tests, with component all-target Clippy passing. This is component evidence,
not complete migrated-P5 acceptance.

The Coercible rewrite candidate preserves interleaved ordinary and kind
applications, nominal kind arguments and forall sorts. Predicate kind and
ordinary arguments remain unchanged; an occurrence of the rewritten variable
in either prevents rewriting the constrained body. Unknown application heads
retain their ordinary arguments. These rules follow the official Coercible
rewrite operation, with the full predicate telescope retained in this target.
Five consumer regressions have been added but remain unexecuted because the
migrated typechecker library does not compile. The library check reduces from
nine to five errors: four obsolete forall patterns in instance matching and
one incomplete checked THIR conversion. No official case recovery or runtime
score increase is claimed. The accepted main snapshot remains 334/340.

The latest mandatory candidate validation passes formatting but workspace tests
and all-target Clippy stop at compilation: five library errors and 101 errors
in the stale typechecker test target. The migration validation input hashes
remain unchanged throughout that run. Consumer regressions are unexecuted;
these results do not replace main's accepted validation or runtime evidence.


### Read-only instance comparison migration checkpoint

The isolated candidate extends the common semantic equality visitor with a
read-only three-way comparison: equal, apart, or unknown. Both operations share
lexical forall handling, binder-sort comparison, complete predicate arguments,
mathematical integer values and stable row-label ordering. Free unknowns are
never assigned. Bound identities are compared by lexical depth, and neither an
occurs cycle nor a value requiring an enclosing local binder can be exported as
a possible free-variable equation. A shared row projection preserves duplicate
label occurrence order. Six new kernel tests execute these contracts; the full
kernel suite passes **228 tests**, and component all-target Clippy passes.

The candidate instance matcher consumes this relation for quantified arguments
and repeated substitutions. Explicit kind applications inside ordinary heads
participate structurally; constraints retain both kind and ordinary arguments.
Row matching compares common labels and retains a complete residual row for a
head variable. Six new consumer tests cover these paths but remain unexecuted.
They must pass before the migrated typechecker is accepted.

Official Entailment.hs selects chain branches using ordinary instance heads;
leading predicate kind arguments are not extra chain discriminators. The
candidate keeps the complete predicate across selection, checks its arity,
freshens variables appearing only in head or context kind arguments, and unifies
the transported kind arguments after selecting a branch. It retains the existing
instance-visibility policy. Kind applications nested in ordinary heads still
participate in selection, as in the official typeHeadsAreEqual operation.

The actual typechecker library now has **one remaining compile error**, the
non-exhaustive conversion of KindApplication and SemanticValue to THIR. This
is an unresolved semantic boundary, not permission to drop kind arguments or
truncate integer values. THIR currently stores type-level integers as i64;
the semantic producer retains full mathematical values. The conversion must
state and check which evidence it discharges, preserve lexical value scopes,
and retain every value needed by downstream checks. Main's accepted runtime
score remains **334/340**; no new official recovery is claimed.


### Exact integer indices through downstream representations

The isolated candidate now retains psrs-span's mathematical IntegerLiteral in
THIR, Core, concrete specialization keys and immutable CC control type identity.
THIR-to-Core lowering moves that value without a width conversion. The legacy
source-signature integer reader also uses the shared mathematical parser instead
of rejecting values outside i64. SemanticValue integer conversion preserves the
whole value; unresolved named semantic values remain errors. KindApplication
conversion is still unimplemented, so the migrated typechecker is not accepted.

The downstream baseline passes 785 tests. After the change, **789 tests pass**
across psrs-thir (40), psrs-core (109) and psrs-backend (640), with zero failures
or ignored tests; PSRS_REQUIRE_WASMTIME=1 is set. Component all-target Clippy also
passes. Four new executed tests check THIR reference compatibility, both Core
lowering entry points, specialization keys and immutable control type identity.
They distinguish equal decimal/hexadecimal values, signs, and distinct large
integers with identical low 64 bits. The existing Core invariant-application
instantiation test now also covers values beyond host width.

Three local purs controls accept equal large indices and large negative indices,
and reject distinct large indices with TypesDoNotUnify. Two corresponding P5
source tests and the updated old overflow-rejection fixture remain unexecuted.
These native controls are not target agreement or official-suite recoveries.
The latest full candidate validation passes formatting but workspace tests and
Clippy stop at one library KindApplication conversion error and 97 lib-test
compilation errors. Hashes of all five affected crates stay unchanged throughout
that validation. The existing 228 kernel tests are unchanged by this slice.

This representation change does not establish full mathematical primitive
arithmetic or reflection support; legacy narrow-value primitive paths remain
separate obligations. It does not justify unchecked kind-argument erasure. The
next boundary must preserve lexical value scopes and discharge semantic kind
evidence explicitly before publishing checked THIR. Main compiler sources remain
unchanged by this checkpoint and the accepted runtime score stays **334/340**.


### Checked lexical scope and first executable migrated P5 checkpoint

The common check_scoped_semantic_term operation checks an already zonked term
against an explicit lexical telescope. It validates every binder sort, including
unused binders, rejects forward/free/repeated telescope identities, and checks
all explicit kind argument values in a private solver namespace. Its immutable
CheckedScopedTerm retains the original complete term, its inferred kind and the
full lexical scope. This certificate covers sorting and closure; source legality,
instance selection and coercion derivation remain their producer contracts.
Shared lexical zonking protects outer binder identities from equal-numbered
solver solutions and keeps each forall sort outside its own binder scope.
Eight new executed kernel tests bring the kernel suite to **236 passing tests**;
kind all-target Clippy passes.

The candidate THIR conversion now checks that complete semantic input before its
explicit dictionary/kind-argument projection. Value types must have kind Type.
Declaration and local-binding scopes come from their own scheme telescopes;
implementation forall scopes retain their owned kinds. The previous module-wide
set of all generalized IDs is no longer accepted as lexical permission. The
recursive projection consumes the checked term rather than resolving erased
subterms again. Newly constructed dictionary types reenter the checking gate.
Constructor field metadata is derived from the producer's checked signature,
including its kind binders, rather than fresh Type parameters and HIR rereading.
Missing class metadata and constructor-finalization errors prevent publication.
These are implemented candidate contracts; full integration is still unverified.

For the first time, the actual migrated typechecker library and CLI build, and
kind/typechecker library Clippy passes. The frozen second candidate CLI executes
seven source checks with THIR verification: two large integer-index positives,
three anonymous/nested forall positives, a TypesDoNotUnify negative and an
EscapedSkolem negative. All seven agree with the existing native controls on
identical source bytes. This is compile/THIR evidence, not Wasm execution. The
CLI's 1332 source/manifest inputs remain hash-identical across those observations.
Formatting passes; mandatory workspace tests and all-target workspace Clippy
remain blocked by **97 typechecker lib-test compilation errors**. Consumer unit
tests in that target have not executed. The migration remains isolated.

The three original official P5 cases were replayed with complete inputs and the
unchanged locked library in two filtered debug-CLI diagnoses. None is recovered.
NewtypeInstance and PolykindInstanceDispatch first report a library lexical-scope
closure failure; Rank2Kinds retains its source KindsDoNotUnify. Additional row
failures reveal the next common representation gap: a valid explicitly applied
empty row, RowEmpty @Type, is not a bare RowEmpty. Existing FlatRow/RowTail
construction and row equations cannot yet transport that evidence. The checked
THIR projection now handles such a tail after validation, but inference still
rejects four small record/class controls that purs accepts. Repair the shared
row carrier and construction/equation operations; do not strip kind arguments
in one consumer or restore permissive global generic IDs. Scope-closure failures
also require producer/implementation binder evidence, not new unknowns.

Two exploratory declarations attempting to refer to an implicit kind variable
from a constructor field or to keep an unused implicit kind binder are rejected
by purs (UndefinedTypeVariable and KindsDoNotUnify respectively). They are not
positive source evidence or justification for a representation boundary.
Main compiler sources remain unchanged, and the accepted main board remains
**334/340**. KN-09 and complete migrated-P5 acceptance remain open.


### Explicit semantic rows: construction, transport and execution

The isolated candidate now owns row construction and checked decomposition in
the common kind layer. SemanticRow retains source-order fields, the complete
semantic tail and its element kind. Constructing a new empty row requires an
explicit kind application; an unconstrained new row retains a fresh element-kind
parameter instead of defaulting to Type. Existing rows with missing arguments
are rejected. Both operations restore the full solver state on failure. Opaque
row tails remain expressible in the common model. Eight new kernel tests check
non-Type elements, duplicate occurrence order, explicit/inferred empty tails,
open/opaque tails and failure rollback; the kernel suite passes **244 tests**.

The P5 row view carries that element kind through every reconstruction. Row
unification checks element kinds before field/tail equations; fresh residual
rows use the actual element kind. New record rows use the primitive Record
parameter kind Type. Signature elaboration uses the common constructor. Record
inference, patterns, subsumption, coercion and primitive row relations transport
existing tail metadata. Nub and Union rebuild typed empty tails; RowToList keeps
the same explicit kind argument on Nil and Cons. A failed normalization stops
the consumer instead of manufacturing a closed row. The P5 inference consumer
still reports unsupported checked opaque tails explicitly; this slice does not
establish complete row or P5 acceptance.

Four native-positive record/class controls rejected by the preceding frozen
candidate now compile and verify THIR. A fresh same-source native matrix agrees
on **22/22** cases: records, dictionaries, all five primitive row relations at
Symbol kind, empty Symbol rows, record patterns, row coercion through a visible
newtype, integer indices and quantified values. Negative cases retain their
TypesDoNotUnify, NoInstanceFound, KindsDoNotUnify and EscapedSkolem codes.

Three maintained driver tests execute independently of the stale typechecker
unit target. They pass with PSRS_REQUIRE_WASMTIME=1: seven programs traverse the
compiler and execute under Wasmtime, checking two record reads and five Symbol
row-relation consumers. Their expected exit values are 42, 42, 23, 29, 31, 17
and 19. Another assertion rejects the wrong duplicate field before codegen.
All seven component artifacts are retained by SHA-256 and replay successfully
under Wasmtime 48.0.1 with the same 524288-byte engine stack. The capture wrapper
only preserves bytes before invoking the unchanged engine and arguments. These
are focused user-program executions, not a replacement official runtime board.
The added typechecker source unit tests remain unexecuted because that target
still has **97 pre-existing migration compilation errors**. Three test calls
were updated to supply the new RowList kind argument; the intermediate 100-error
checkpoint is superseded by that 97-error result.

Kind all-target Clippy, kind/typechecker library Clippy and driver all-target
Clippy pass. Formatting passes. Full workspace tests and full workspace Clippy
remain blocked by the typechecker unit target; six changed crates have unchanged
input hashes during the final mandatory run. The current frozen CLI has 1337
source/manifest inputs and is byte-identical to the CLI used for the fresh native
matrix and the last official replay.

The unchanged official NewtypeInstance, PolykindInstanceDispatch and Rank2Kinds
inputs were replayed with the same complete fingerprints and locked library.
Their diagnostic counts fall from 87/84/85 to **28/28/29**, with the earlier row
shape failures absent. None is recovered. Remaining failures include lexical
closure, repeated binder identity, THIR variable scope and missing source kind
applications; Rank2Kinds retains its original kind rejection. Fix their semantic
producers and source elaboration rather than relaxing the common checks or
stripping kind arguments. Complete migrated typechecker tests and the full
scoreboards remain required before integration. Main's 1375 frozen inputs are
unchanged, and its accepted runtime result remains **334/340**.
