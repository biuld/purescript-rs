# Module Self Exports

## Baseline and ownership

Issue #185 starts from commit `07783bda` and the audited 2026-10-27 runtime
measurement of 322/340. `ModuleExportSelf` stops at P3: its support module
declares `module A (module A, module Prelude)`, but module reexports search
imports only and report `UnknownExport` for `A`.

`/tmp/psrs-self-export-cohort-before.json` records the filtered diagnosis:
`diagnose --corpus passing --filter ModuleExportSelf --limit 1 --timeout 20`.
The corpus filter selects the support module first. Runtime acceptance must
also exercise its complete parent program, rather than infer success from this
compile observation. A direct root-only diagnosis omitted support module `A`
and produced `ModuleNotFound`; it is not the semantic baseline.

P3 owns the correction. Official PureScript 0.15.16
`Sugar/Names/Exports.hs::elaborateModuleExports` handles the current module by
unioning its complete local declaration exports. The governing contract is
[modules and resolution](../../design/frontend/semantics/modules-and-resolution.md).

## Implementation

The shared resolver `interface` module constructs a local interface from
declarations, checked foreign declarations, type declarations and local
fixities. Both implicit exports and current-module references consume it.
Explicit self exports merge through the existing export accumulator and retain
the ordinary transitive-export and instance-visibility checks. Explicit name
references are processed before module references; self references use a
left-biased union, while imported module references keep conflict checking.
Constructors are exported through the selected type's constructor set, rather
than as unconditional value exports. Repeated explicit type filters merge
their constructor sets. Export spans
point to the module reference; declaration identities remain unchanged.

Constructor name resolution and merged-interface completeness have separate
checks in `exports/members.rs`. The official checker requires all local
constructors when any are exposed, but permits `T(A), T(B)` to satisfy that
requirement jointly. The complete export accumulator is checked after merging,
preserving rejection of an incomplete nonempty constructor set. This also
applies without a self reference and avoids a self-export-specific exception.

Local aliases targeting imported or builtin identities remain local exports.
Unrelated imports are excluded. Empty classes retain their class category.
The separate import-provenance failures `ResolvableScopeConflict` and
`ResolvableScopeConflict3` remain outside this slice.

HIR import metadata now retains the class category from the producing
interface, including empty classes and classes passing through a facade.

## Acceptance — 2026-10-27

The single complete frozen 365-root runtime run exits zero at **323/340**,
recovering exactly `ModuleExportSelf.purs` against the audited 322/340 baseline.
No earlier agreement is lost and residual failure observations are unchanged.
All agreeing programs exit zero. The remaining 17 are eight P5 typecheck,
three P5 kind check, two P3 resolve, two P0 lex, the unchanged `TCOMutRec`
assertion trap and BigFunction without a compiler verdict after allocation
failure under its existing 8 GiB bound (-6 after 37.286 seconds).

`/tmp/psrs-self-export-members-runtime-full/` retains the complete summary,
per-root results/logs, compiler/library archives, terminal exit and acceptance
audit. All 365 roots, 25 unchanged FFI exclusions, 74 support sources,
439 corpus sources, 1218 compiler inputs, a separate validation fixture and
479 unchanged package payload files are reconciled. The audit checks exact
considered/excluded root identities and unchanged engine, limits, lock, corpus
and runner. `/tmp/psrs-self-export-members-audit.py` passes.

The four-worker run takes 1823.225 seconds with unchanged ten-second guest,
110-second normal-case, 90-second BigFunction and 524288-byte stack limits.
This is a measurement, not a compilation-time guarantee. The frozen suite is
`/tmp/psrs-self-export-members-suite-frozen`, SHA-256
`0edbfb7918f6bb554ae5b614cb905cf1cf302e79b6722a93a3a76bdb9e506624`.
Package revision `b817f3daf34247360216b48f10c14d8d14ccca3e` and fingerprint
`fnv1a64-v1:acd7fdd2f2a78577` are unchanged. Output is recorded rather than
compared with upstream goldens.

Required-runtime workspace validation finishes with 79 targets, **2439 passed**,
zero failed and seven ignored. Formatting and all-target workspace Clippy with
warnings denied pass. Evidence uses `/tmp/psrs-self-export-members-`:
`validation.json`, `workspace.log` and `clippy.log`.

The frozen release frontend run exits zero: passing resolution advances from
405/413 to **407/413**, while failing resolution stays 76/76. The six remaining
file blockers are two P3 resolve and four P0 lex. L1 stays 904/908, L3 50/50,
L4 65/65, L5 101/101 and roles 12/12 (`frontend.log`).

Four focused driver tests and **19 official-purs observations** pass
(`focused-v2.log`). They cover the complete local interface, data/newtype
constructors, foreign values and opaque types, empty/nonempty classes, imported
aliases, constructor/operator aliases, repeated exports, both module orders,
constructor filters and split constructor sets. Value-sensitive executions
observe mixed imported/local bindings (42), a qualifier with the current
module's name (46), and both exported field-bearing constructors (42). The
one-root official runtime probe also exits zero at 1/1 (`runtime-focused/`).

## Investigation boundaries

Two earlier candidates passed focused checks and workspace validation at
2436 and 2438 tests, respectively, but additional primary probes exposed
incorrect self-union/filter handling and constructor completeness before
merging. Both earlier full runtime attempts were deliberately interrupted with
exit 130; `/tmp/psrs-self-export-runtime-full/` and
`/tmp/psrs-self-export-union-runtime-full/` are not acceptance measurements.
Their historical validation remains separate from the final 2439-test run.

The matching 20-second debug diagnosis after the initial change times out
without a captured instrumented pass boundary. Its input comparison is
incomplete; it proves neither which stage completed nor complete compilation.
The frozen release full-program executions provide the stronger evidence.

## Remaining interface obligation

The additional probes also expose a broader class/type namespace gap. In
`module Local (module D, module Local)` with `import Classes as D`, the official
compiler accepts an imported class `Token` alongside a local data type `Token`.
The current interface still has one type-name map and rejects this combination
as `ExportConflict`. The reverse category combination can be rejected upstream
as well. Preserving class metadata fixes ordinary class propagation but does
not implement the separate import/export namespaces needed by this valid
combination. The oracle output is retained in
`/tmp/psrs-self-export-union-after-v2.log`. This is an outstanding requirement,
not an intentional language difference or a completed export-topic claim.
