# Import Introductions and Scope Selection

Issue #186 has complete local implementation and acceptance evidence. Initial
work used an independent source copy while the self-export measurement was
frozen. Work now continues in the main checkout after the audited
323/340 self-export commit `c35f0364`. The completed frozen common-scope
checkpoint and the final diagnostic-corrected compiler both measure 325/340.
Publication and integration into the remote default branch remain separate work.

## Current integration — 2026-10-29

The common scope relation now owns ordinary/qualified value, constructor,
class, type and operator selection. Operator introductions retain validated
fixity payloads so selected target, origin, associativity and precedence travel
together. Legacy identity-only import maps and last-writer fixity maps have
been removed. Lexical local bindings remain separate from module scope.

P3 publishes a module/program warning output, including partial-resolution
warnings from modules that later fail. Warning-aware driver entry points carry
`ScopeShadowing` through ordinary and lenient checking, compilation, diagnosis
and trusted-prefix conversion. The nine primary introduction observations now
pass in the maintained differential target, together with its seven adjacent
namespace/import tests (`/tmp/psrs-common-scope-differential-v3.log`).

Five warning-path tests cover ordinary/lenient/diagnosis output, per-use warnings,
no warning at declaration, partial failure preservation and the two unchanged
official warning fixtures with P3 stage, user source and import-span checks
(`/tmp/psrs-common-scope-warning-paths-v4.log`). Required Wasmtime observes the
explicit import's value 1 instead of the open competitor's 2. An additional
execution observes local value 2 through a module reexport; official purs/Node
also observes 2 (`/tmp/psrs-module-extraction-value-oracle.json`).

Module extraction uses common selections while preserving constructor parents
and repeated filters. Six native producing-interface comparisons pass
(`/tmp/psrs-common-scope-extraction.log`). The first L2 remeasurement reached
409/413 passing files but exposed a failing-case regression at
`ExportConflictClassAndType`: 75/76 failing agreement. That measurement is
pre-correction evidence, not a replacement acceptance count.

The native `Exports.hs`/`Env.hs` contract separates explicit local filtering,
self union and reexport assembly. Explicit imported name exports are
`UnknownExport`; they do not select ordinary import scope. Reexport type
insertion after a same-spelling class conflicts, class insertion has no inverse
check, and self union bypasses the check. Each module reference adds types
before classes, while distinct module references retain source order. These
rules now have explicit assembly modes and twelve native comparisons
(`/tmp/psrs-export-assembly-differential.log`). Namespace separation remains
intact; neither a flat namespace nor a category-specific name exception is used.
Two old synthetic resolver fixtures were corrected to reexport through module
references rather than assert native-invalid imported-name exports.

The canonical-origin-only complete workspace run finished at 79 targets,
2458 passing tests, one known provenance/warning failure and seven ignored
(`/tmp/psrs-canonical-origin-workspace.log`). The first common-scope run has
passed its unit/integration targets but two doctests failed after overlapping
Cargo builds replaced dependency metadata; it also predates the export-mode
correction. The final v7 validation ran serially and completed all 79 Rust test
targets: 2473 tests passed, none failed and seven were ignored, with Wasmtime
required. Formatting and all-target workspace Clippy with warnings denied pass.
The release frontend boards report L1 904/908, L2 failing 76/76 and passing
409/413, L3 50/50, L4 65/65, L5 101/101 and roles 12/12. The four remaining L2
passing blockers are P0 lexing. Evidence is retained under
`/tmp/psrs-common-scope-validation-v7/` and in
`/tmp/psrs-common-scope-clippy-v7-final.log`.

The shared relation also validates canonical target and fixity consistency
across different qualifiers, with atomic rollback on an invalid introduction.
The resolver's focused run passes 57 tests. Raw symbolic bootstrap operators
obtain fixity from the intrinsic registry; there is no spelling-based default
fixity table. A required runtime check combines `%`, a source alias and
backticked `intAdd` and observes exit 3.

The frozen release suite has SHA-256
`44f9358536b4c8279648cc218917ff1ea8571fcafcaee7408237f4375a227283`.
Both official target programs compile, validate and execute with exit zero in
the bounded focused runner, recovering 2/2 with no loss
(`/tmp/psrs-common-scope-runtime-focused/`). The full 365-root inventory
completed in 1745.868 seconds, with terminal exit zero and **325/340** agreement.
All agreeing programs exit zero, both target roots recover, and there is no
loss or changed residual failure observation. The 25 exclusions, 439 corpus
sources, 1236 compiler inputs, separate validation fixture, frozen binary and
483 package payloads are audited under
`/tmp/psrs-common-scope-runtime-full/acceptance-audit.json`. The existing four
workers, 10-second guest limit, 524288-byte stack and compiler limits are
unchanged. The remaining 15 are eight P5 typecheck, three P5 kind check, two P0
lex, the existing `TCOMutRec` assertion trap, and `BigFunction` without a compiler
verdict after allocation failure under its 8 GiB compiler bound. This full
checkpoint establishes the new measured gate count; it predates the additional
diagnostic correction below.

Stricter native-compatible export filtering exposed invalid imported-name
exports in the target-owned WASI umbrella. The separately committed package
`e3ff8e67765378f8d55705ca9a4cb0faf62fca68`, fingerprint
`fnv1a64-v1:fdb4277b63c2ecb3`, uses selective module reexports. All 15 named
types and 66 functions are preserved. Colliding enum constructors remain
available through their focused modules; the previous facade's constructor
export promise was invalid. The package's `docs/wasi-umbrella.md` records this
target boundary. Of 479 existing payloads, 477 are byte-identical; only
`lib/WASI.purs` and its target hash in `upstream-lock.json` changed, and four
conformance payloads were added. Official upstream sources and pins did not
change. The compiler lock pins this package. Four mandatory compiler runtime
tests and three library-owned Node conformance runs execute the console, poll
and enum contracts. The old accepted compiler with this same new package still
fails both target roots at P3 (`/tmp/psrs-common-scope-paired-baseline/`), so the
package change alone does not explain their recovery.

An additional diagnostic rejection probe found that native purs emits
two `ScopeConflict` errors when ordinary type `X` and class `X` independently
conflict in one module. The preceding frozen compiler suppresses the second by
spelling and then emits a missing-diagnostic fallback for that signature.
Evidence: `/tmp/psrs-conflict-namespace-diagnostics-oracle.json` and
`/tmp/psrs-conflict-namespace-diagnostics/psrs-result.json`. Four further probes
show the same defect for repeated unqualified and qualified value references
in separate declarations: native purs reports both source conflicts, while the
candidate replaces the second with the fallback. A single array expression
stops at its first conflicting element in both compilers. Evidence is retained
in `/tmp/psrs-conflict-occurrences/results.json`. Merely adding namespace to a
module-wide deduplication key would leave the declaration case broken. The
common selection entry now reports each conflict through the ordinary error
publisher, and the module-wide deduplication state is removed. A resolver test
and five maintained native differential observations reproduce the old failure
and pass after the correction. Logs are retained in
`/tmp/psrs-conflict-reporting-fix/{resolver,upstream}-{red,green}.log`. Separate
declarations keep separate errors; one expression still short-circuits. The
five structured diagnosis baselines are indexed by
`/tmp/psrs-conflict-diagnosis-before-manifest.json`: every command terminates
successfully as an operation, every source program is rejected first at P3
`ScopeConflict`, and none times out or crashes. The missing-diagnostic fallback
is evidence of the suppression defect and must retain its invariant check.
Final serial v8 validation completed all ten steps successfully with unchanged
compiler inputs: formatting, 79 workspace targets (2475 passed, zero failed,
seven ignored, Wasmtime required), all-target workspace Clippy with warnings
denied, all release frontend boards, and final CLI/suite builds. The frontend
counts remain L1 904/908, L2 failing 76/76 and passing 409/413, L3 50/50,
L4 65/65, L5 101/101 and roles 12/12. Evidence is retained under
`/tmp/psrs-common-scope-validation-v8/`.

The final frozen suite SHA-256 is
`818f11d9cf0cc002807630d3f63d9918e042f0c1a36ed282139c0c100d5afc48`;
the final frozen CLI SHA-256 is
`a76f9c448344a63dae9df4525dde23d16b960fee00982e004a6bd5c959350179`.
Five after-diagnosis runs preserve the same complete inputs, rejection stage,
source origin and first diagnostic; each independent failing declaration now
retains its own `ScopeConflict` instead of the fallback. The audit is
`/tmp/psrs-conflict-reporting-fix/final-diagnosis-audit.json`.
Both official target programs again compile, validate and execute exit zero
under the final suite: 2/2, with the original bounds, in 5.657 seconds
(`/tmp/psrs-common-scope-diagnostics-runtime-focused/`).

The final complete bounded runtime measurement terminated with exit zero in
1748.934 seconds: **325/340**, all agreeing exits zero, both original target
roots recovered against 323/340, with no loss against either that baseline or
the preceding 325/340 checkpoint. All 365 roots, 25 unchanged FFI exclusions,
439 corpus sources, 1238 compiler inputs, three separate validation fixtures,
frozen suite and 483 package payloads are audited in
`/tmp/psrs-common-scope-diagnostics-runtime-full/acceptance-audit.json`.
Compiler and guest limits are unchanged. The 15 remaining cases have unchanged
failure observations: eight P5 typecheck, three P5 kind check, two P0 lex,
`TCOMutRec`'s assertion trap, and `BigFunction` without a compiler verdict after
allocation failure under its existing 8 GiB bound. This final run establishes
local #186 acceptance; the broader runtime gate remains open. The preceding
325/340 checkpoint remains historical evidence for its own exact frozen inputs.

## Requirement-to-evidence review

| Contract | Authoritative owner | Maintained evidence | Current state |
| --- | --- | --- | --- |
| Retain import form and introduction multiplicity | HIR `ImportKind`; common `Scope` | Resolver `import_kinds` and `scope` tests; upstream `import_provenance` primary observations | Passed in v8 |
| Preserve canonical owners independently of alias targets | Interface production; HIR import/export metadata | Resolver `fixity_origins`; HIR verifier tests; upstream alias-origin differential; driver `namespace_bindings` | Passed in v8 |
| Separate class/type and value/type-operator selection | HIR namespaces; P3 import and scope adapters | Upstream `import_provenance` namespace/hiding observations; three executed class/data consumers; compiler-facade origin checks | Passed in v8 |
| Preserve explicit export categories and native assembly policy | CST/AST export syntax; P3 local filtering and export accumulation | Upstream class-export categories, `export_assembly` and `scope_extraction`; official L2 rejection board | Passed in v8 |
| Select fixity with its alias identity | Common scope payload; intrinsic registry for bootstrap symbols | Resolver consistency/rollback tests; selective operator differential; executed bootstrap precedence case | Passed in v8 |
| Publish actual P3 shadowing decisions with source attribution | Resolver warning output; driver warning conversion | Driver `scope_warnings`, including ordinary/lenient/diagnosis/trusted-prefix paths, both unchanged official warning fixtures and partial resolver failure | Passed in v8 |
| Every independent failed declaration retains its diagnostic | Common selection error publisher | Resolver and upstream `conflict_diagnostics`; five complete before/after diagnosis comparisons | Passed in v8 |
| Repair target facade without changing valid official source | Independent stdlib package and pinned compiler lock | Payload/API audit, four required compiler runtime tests, three public Node conformance executions, old-compiler/new-package paired comparison | Passed for the stated facade contracts |
| Preserve complete runtime acceptance for final compiler inputs | Bounded runtime runner and terminal input audit | Final focused 2/2; complete 365-root final run | Passed in final full run |

The topic inventory contains 66 paths, including 25 new files and
two deleted paths (one is the resolver test-module move). Every changed Rust
input matches the final frozen archive and remains within the 500-line source
limit. The two new namespace `.purs` fixtures are compile-time inputs to the
workspace consumer tests, separate from runtime-suite roots. Both are retained
alongside `self_exports.purs` in the final runs' three-file
`validation-fixture-files.json` and `build-source/` archive. The inventory is
`/tmp/psrs-common-scope-topic-review-inventory.json`; it does not establish a
terminal runtime verdict or make those fixtures official corpus cases.

The sections below retain earlier investigation checkpoints; their outstanding
implementation statements describe those checkpoints rather than this current
integration.

## Baseline and semantic owner

The frozen two-root runtime cohort reports 0/2 at P3: `ResolvableScopeConflict`
reports `ScopeConflict`, and `ResolvableScopeConflict3` reports `ExportConflict`.
The complete root/support groups and original limits are retained in
`/tmp/psrs-import-provenance-runtime-before/`.

Official `Sugar/Names/Env.hs::checkImportConflicts` groups introductions by
original module, retaining their multiplicity. Exactly one nonimplicit
introduction can select a winner across distinct origins; two explicit paths,
even identical repeated imports, do not become one merely because their
resolved identity agrees. The same owner is used for references and exports.
P3 must also publish `ScopeShadowing` warnings rather than reconstructing them
after type checking. The current driver collects source warnings only at P5.

Nine complete primary experiments are retained in
`/tmp/psrs-import-provenance-oracle.json`. Official warning fixtures
`ScopeShadowing.purs` and `ScopeShadowing2.purs` require warning-code evidence;
the warning parse board does not establish that evidence.

## Retained import form

HIR now has an `ImportKind` enum instead of a `hiding` boolean. The AST import
list determines the form at the P3 boundary. Qualification and enumerated member
identity remain independent. A resolver test covers identical member identities
under different forms, repeated explicit introductions, qualification and
hiding. The targeted resolver run passes 47 tests; targeted Clippy with warnings
denied and formatting pass. Evidence: `/tmp/psrs-import-kind-resolver.log` and
`/tmp/psrs-import-kind-clippy.log`.

This retains a required input fact; production scope adapters and warning
propagation remain unimplemented. The new differential tests intentionally still reject
the current implementation: `/tmp/psrs-import-provenance-red.log` records both
the explicit/open conflict and the class/data export gap. Those are red
regression tests, not passing acceptance evidence.

## Shared selection relation

HIR now defines the six namespaces, resolved member identity and a separate
`DefinitionOrigin` for source declarations, compiler interfaces, builtin types
and raw intrinsics. `psrs_resolve::scope::Scope` retains complete introduction
records and selects by canonical origin plus introduction multiplicity. Its
output explicitly distinguishes missing, unique, shadowing and conflicting
names. Shadowing preserves the implicit introduction's span and all original
records for diagnostics. Insertion checks namespace shape and consistent
targets for an existing canonical definition, with no mutation on failure.
Origin and location correctness remain producer obligations; the relation does
not infer defining origins from target IDs.

The resolver's 54 tests pass, including seven shared-relation tests for local
versus explicit imports, repeated canonical paths, disjoint class/type keys,
qualification, equal alias targets with different origins, distinct compiler
interfaces, hiding and invalid-state rejection. Targeted all-target Clippy with
warnings denied passes (`/tmp/psrs-import-scope-resolver.log` and
`/tmp/psrs-import-scope-clippy.log`). Existing production lookups have not yet
been migrated. These checks do not establish the two official runtime recoveries
or a working P3 warning output.

## Class export syntax preservation

The parser previously discarded the `class` export marker and represented both
`class C` and ordinary `C` as a type export. CST now retains the keyword span
in a class export node; AST keeps an unresolved class export category. Explicit
class exports are checked against local class declarations, while a bare class
name no longer succeeds as an ordinary type export.

Five installed-purs observations agree: class/data export acceptance, both
category mismatches (`UnknownExport`), and a class export with a constructor
list (`ErrorParsingModule`). Evidence: `/tmp/psrs-export-category-oracle.json`
and `/tmp/psrs-export-category-green.log`. The AST, parser and resolver focused
tests pass (`/tmp/psrs-class-export-front.log`). The official `ClassRefSyntax`
program is the complete runtime consumer for this distinction. Its frozen
release probe exits zero at 1/1 and prints `Done`
(`/tmp/psrs-class-export-official-runtime/`, 5.538 seconds). This is a focused
consumer observation, not a replacement full-board result. Formatting and
all-target workspace Clippy with warnings denied pass for this foundation
(`/tmp/psrs-provenance-foundation-clippy.log`). At that checkpoint the provenance and namespace regressions were both red.
The subsequent namespace migration below repairs the class/data regression;
the provenance regression remains red and the complete feature is not accepted.

## Namespace and source-origin obligations

Imported classes and ordinary types need separate lookup categories. A
three-module source uses an imported class `Token`, its `Token Int` instance,
and a local data type `Token` simultaneously. Official `purs` compiles it;
Node execution observes 42 through a data constructor and class method.
Evidence: `/tmp/psrs-class-export-value-consumer-oracle.json`.

The reverse category example reveals an additional reference-compiler boundary:
the producer alone compiles and emits JavaScript plus externs, while adding a
consumer reusing that output reports `ExportConflict`. Both runs preserve
identical producer source. Evidence:
`/tmp/psrs-class-export-cache-roundtrip-oracle.json` and the broader matrix in
`/tmp/psrs-class-export-namespace-oracle.json`. The official `externsEnv` path
rebuilds an export environment from externs and invokes export elaboration
again. Its role in this asymmetry needs careful analysis; a rejected consumer
alone is insufficient evidence that a producer declaration is invalid.

Canonical origins must be retained at interface production. Operator aliases
can originate in a different module from their target ID. Compiler-provided
imports all currently share one `COMPILER_PRELUDE` module ID. The target's
compiler-owned `Unit` type and `unit` value are also explicit primitive
boundaries: `Data.Unit` reexports them without source declarations. Origin
metadata must represent those facts rather than infer an ordinary source
declaration or invent a missing origin.

Shared scope selection, namespace separation, canonical-origin propagation,
P3 warning outputs, imported-module extraction, and full compile/runtime
acceptance remain required. Do not call this topic complete on the two immediate
program recoveries or on the import-form metadata alone.

## Namespace propagation through checked consumers

Interfaces and resolver environments now key ordinary types, classes and type
operators independently. Constraint heads resolve in the class namespace;
constraint arguments and ordinary type applications resolve in the type
namespace. The same-name `Token` class/data consumer passes through open,
selective and qualified imports. Both declarations have the same arity, and
three required Wasmtime executions observe exit 43 through the constructor and
instance method (`/tmp/psrs-namespace-focused.log`). Producing-interface
comparisons cover both imported-class/local-data and local-class/imported-data
exports without imposing the native externs re-elaboration inconsistency as a
source declaration rule.

Compiler primitive declarations explicitly expose their registered namespaces.
Primitive classes can expose both a type and class entry; selecting the type
entry does not import the class entry. Eight native observations cover the
primitive import forms and the `Partial` constraint boundary. Twelve additional
native observations cover hiding a whole constructor selection, a partial
selection, a bare type and a class. These checks pass; introduction multiplicity
and scope warnings still fail (`/tmp/psrs-namespace-differential.log`).

HIR imported types now retain their full namespace rather than a class flag.
Import fixities are selected independently in the value-operator and
type-operator namespaces. A value operator and type operator can have the same
spelling with different targets, associativity and precedence; importing one
must not import the other's fixity. A maintained differential checks selective
imports, module reexports, checked consumers in each namespace and rejection of
uses in the unimported namespace (`/tmp/psrs-operator-import-namespace.log`,
six native observations). HIR verification checks the allowed namespace,
class-reference shape and constructor-list ownership at the import boundary,
preserving the imported member span for malformed shapes. This is representation and import-selection
work, not acceptance of canonical-origin propagation or common scope selection.
The published runtime gate remains 323/340.

Full-workspace validation found a further namespace leak in exported-interface
construction: fixity lookup matched only spelling, so an explicit export of
same-spelling value/type aliases could retain the value fixity for the type
alias. Interface construction now matches the namespace as well. The official
`TypeOperators` checked frontend fixture passes again
(`/tmp/psrs-official-type-operator-namespace.log`), and the six-observation
maintained differential now uses an explicit producing export list. A complete
required-runtime workspace rerun uses `--no-fail-fast` so remaining failures do
not hide the other target results (`/tmp/psrs-import-namespace-workspace-final.log`).

The current focused HIR/resolver run passes 17 and 54 tests respectively
(`/tmp/psrs-import-namespace-hir-resolve.log`). The complete maintained
`import_provenance` differential target now reports six passing tests and one
failure, solely `introduction_multiplicity_and_scope_warnings_match_purs`
(`/tmp/psrs-import-namespace-differential-final.log`). Formatting and all-target
workspace Clippy pass. The complete workspace rerun remains in progress; these
focused results do not establish a green workspace or feature completion.

## Canonical defining origins in production interfaces

Production value definitions now carry their symbol, namespace and canonical
origin together. Type definitions carry their reference and origin together,
with the namespace retained by the interface key. HIR imported/exported names
retain this metadata. Local declarations receive the explicit current module
owner; reexports copy the selected definition instead of adopting a facade's
module or inferring an owner from its target ID. Export accumulation compares
complete definitions, so two alias declarations targeting the same value or
type no longer collapse solely because their targets agree.

Resolved fixities retain their own alias declaration origin. Exported fixity
metadata is retrieved by namespace, spelling, target and canonical origin;
matching spelling alone cannot select an unrelated alias's attributes. The HIR
verifier rejects a local alias with a different defining origin, an exported
alias missing matching fixity metadata, and imported symbols outside the value,
constructor and value-operator namespaces. It trusts P3 to establish the
correct defining origin for ordinary imported/exported declarations; it does
not independently reconstruct source ownership from target IDs.

Compiler interfaces supply their declared module owners. `Safe.Coerce` exposes
`Coercible` with original owner `Prim.Coerce`; its `coerce` value remains owned
by `Safe.Coerce`. The declaration-free `Unit` and `unit` facade retains explicit
builtin-type and intrinsic origins. A maintained driver check covers these
boundaries, and the three same-name class/data execution forms now also assert
that class/method and data/constructor origins survive their shared facade.
Required Wasmtime executions still observe exit 43
(`/tmp/psrs-canonical-origin-runtime.log`).

Four additional native observations compare same-target value/type operator
aliases through export unions. Reexporting one canonical alias through two
facades succeeds; independently declaring the same spelling in two modules
reports `ExportConflict`, even when both aliases target the same identity
(`/tmp/psrs-alias-origin-differential.log`). A focused resolver test verifies
separate original owners and fixity attributes across facades, plus rejection
of malformed local owner metadata. The HIR/resolver focused run passes 17 and
55 tests (`/tmp/psrs-canonical-origin-focused.log`). Formatting and all-target
workspace Clippy pass (`/tmp/psrs-canonical-origin-clippy.log`). Export
accumulation moved into a focused module to preserve the source size limit.

The preceding namespace-only complete workspace run terminated with 2455
passing tests, one failing provenance/warning differential and seven ignored
tests; two doctest targets separately failed to load dependency crates. Its log
is `/tmp/psrs-import-namespace-workspace-final.log`. A fresh complete
required-runtime run validates the canonical-origin migration and rechecks
those doctest targets, without concurrent Clippy mutation of build artifacts
(`/tmp/psrs-canonical-origin-workspace.log`). Do not treat that run as passed
until its terminal results are observed. Production lookup still uses the
legacy selection paths; common Scope integration, P3 warning publication,
official warning evidence and complete runtime acceptance remain open. The
published full-board count remains 323/340.
