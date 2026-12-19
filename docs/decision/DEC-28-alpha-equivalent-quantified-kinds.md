# DEC-28 — Alpha-Equivalent Quantified Kinds

**Status:** Accepted  
**Date:** 2026-11-05

## Context and constraints

[DEC-03](DEC-03-purescript-faithful-type-system.md) selects PureScript language
semantics. The [kind design](../design/frontend/type-system/kinds.md) compares
quantified binder sorts and then compares bodies under one bound identity.
Resolved binder identities, rather than source names, define lexical scope.

A local differential test previously required rejecting same-sort forwarding:
`keep` and `bad` both quantify a parameter of kind
`forall (s :: Symbol). Type`, and `bad = keep`. purs 0.15.16 rejects that local
form, but accepts the equivalent imported form. Adding an unused independent
identity declaration changes its acceptance. This was recorded as evidence
that missing per-use kind applications caused the target's acceptance. That
attribution was not established.

A smaller controlled comparison changes only the unused bound name `s` to `t`
in the importing signature. Native accepts the original, rejects the renamed
consumer with KindsDoNotUnify, and accepts again when the provider's unused
binder is also renamed. All other source text is preserved. The raw results,
source hashes and accepted Node values are in `/tmp/psrs-native-kind-alpha-v1/`.
The recorded native outcomes must not be rewritten to agree with this decision.

The inspected reference source's `eqType` compares ForAll binder names and
optional SkolemScope numbers. The native errors report mismatching kinds while
comparing implicit applications of the quantified parameter. These facts
explain why name/scope-sensitive comparison is a relevant suspect; they do not
provide a canonical first-artifact divergence for the original local example.
The controlled alpha-renaming counterexample alone is enough to contradict
using these rejections as the normative definition of kind equality.

## Decision

Quantified kinds are alpha-equivalent when their binder sorts and bodies agree
under capture-avoiding renaming. Source spelling and the allocation order of
reference-compiler scope numbers do not distinguish closed quantified kinds.
Keep the native observations as explicit compatibility differences, and test
the target against the existing alpha-equivalence contract for these cases.
Do not introduce a compiler exception for a fixture, a binder name or an
internal scope number to reproduce the reference implementation's rejection.

This applies to bound quantifiers, not free skolem values. Different binder
sorts, free rigid identities, literal indices and implicit argument values
remain distinct. Scope escape and kind correctness still require their normal
checks. The decision does not establish implementation of semantic kind
applications in P5, source generalization, or checked-interface completeness.

## Consequences

- Correct the local test's expectation and its causal claim. Add the three
  alpha-renaming programs as maintained evidence. This is a specification
  correction with an independently reproduced reason, not a skipped test.
- Raw native agreement remains 31/32 in the original synthetic cohort and 5/8
  in the separate forwarding cohort until measured otherwise. Distinguish raw
  agreement from documented language-semantic compatibility; do not silently
  turn either result into a larger native pass count.
- No official corpus source, program denominator, FFI exclusion, runtime bound
  or annotation oracle changes. Any future official-suite difference still
  requires its own evidence and explicit accounting.
- Accepted native programs with an unused Int main prove compile acceptance
  only. They do not prove execution of the forwarded API or correct retention
  of implicit arguments. Those remain separate validation obligations under
  [kind normal forms](../implementation/frontend/kind-normal-forms.md).
