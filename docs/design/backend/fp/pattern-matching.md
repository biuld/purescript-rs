# Pattern Matching

**Feature:** F-02  
**Status:** Stable (design)  
**Prerequisites:** [functional core](../../frontend/semantics/functional-core.md), [CC IR](cc-ir.md), and
the constructor model of [data representation](data-representation.md);
algebraic data types, first-match semantics, and basic decision procedures. Read
[IR boundaries](../00-ir-boundaries.md) first.  
**Summary:** Source patterns are compiled to a decision DAG by the classical
matrix algorithm (specialize/default, with sharing), and the DAG is realized by
ordinary CC variant tests, projections, and conditionals. The same matrix
computation decides exhaustiveness and redundancy and produces a witness
pattern; one `case` evaluates each scrutinee exactly once and preserves
top-to-bottom, left-to-right first-match order.

## Scope

This document owns the pattern decision boundary: the pattern matrix, the
decision DAG, exhaustiveness and redundancy analysis with witnesses, and the CC
lowering that realizes a selected alternative. It does not own pattern type
checking or the source syntax of patterns (frontend; see
[frontend type inference](../../frontend/type-system/type-inference.md) and `FE-06`/`FE-12` in
[DEC-04](../../../decision/DEC-04-official-test-suite-roadmap.md)), the concrete
constructor and record layout ([data representation](data-representation.md),
[CC IR](cc-ir.md)), or
multi-way control-flow structuring and tail calls
([control flow and tail calls](control-flow-and-tail-calls.md)).

## Background

A **pattern** destructures a value by testing its outer constructor and binding
or recursively destructuring its fields. PureScript gives patterns
**first-match** semantics: alternatives are tried top to bottom, and within a
constructor pattern fields are matched left to right. Literals and guards break
the pure constructor algebra because their tests are not constructor
decompositions; they are handled as **refutable tests** with a fall-through edge
to the next alternative.

The reference accounts are Augustsson, *Compiling Pattern Matching* (1985),
which introduced the **pattern matrix** as a uniform representation of a set of
alternatives; Wadler, *Efficient Compilation of Pattern Matching* (1987), which
popularized **specialize** and **default**; and Maranget, *Warnings for Pattern
Matching* (2007) and *Compiling Pattern Matching to Good Decision Trees* (2008),
which give the usefulness algorithm used here for both compilation and
diagnostics. A decision **tree** tests a constructor once per leaf path; a
decision **DAG** shares equal subproblems so a constructor is tested once even
when several rows need it. Sharing does not change first-match semantics because
the test result is a function of the scrutinee, not of the row being tried.

Two conventions matter for correctness. A constructor is identified by its
**case tag** within one sum type, not by a runtime type tag; the erased
representation already recovers polymorphism ([polymorphism and
erasure](polymorphism-and-erasure.md)). A record is a one-case product: its
outer test is trivially true and it specializes by projection.

## Model

### Patterns and scrutinees

Typed Core carries source-oriented patterns so diagnostics keep their spans
(`psrs_core::Pattern`, `psrs_core::PatternKind`, `psrs_core::CaseBranch`):

```text
Pattern = Wildcard
        | Var { id, ty }
        | Literal { value: Literal }
        | Array { elements: [Pattern] }
        | Named { id, pattern: Pattern }
        | Constructor { symbol: SymbolId, arguments: [Pattern] }
        | Record { fields: [(label, Pattern)] }

Literal = Integer(i32) | Number(String) | String(String) | Char(char) | Boolean(bool)
```

Wildcards and variables are **irrefutable**: they match every value.
Constructors and records are **refutable** when they have more than one sibling
case (constructors) or are always-irrefutable productions (records, newtypes,
and single-constructor data types). `Named` binds the current scrutinee value
before matching its nested pattern. `Literal` and `Array` are refutable. Typed
patterns are checked and removed before Core; a Core literal's payload type
must agree with its checked pattern type.

A **scrutinee** is a value already bound in CC, and each `case` has one
scrutinee. Integer, Number, Char, String, and Boolean tests use their primitive
scalar equality. Number equality is numeric (`+0` equals `-0`), and String
equality compares canonical UTF-8 byte length and content, never references.
Boolean has the finite signature `false | true`; the other scalar domains use
an infinite complement represented by the default edge.

### Pattern matrix

A `case` is compiled as a matrix whose rows are the alternatives and whose
columns are the current scrutinee and projected values:

```text
Matrix  = [Row]
Row     = { patterns: [Pattern], branch: usize, span: TextRange }
Surface = { type: TypeId, cases: [CaseSignature] }
CaseSignature = { tag: i32, arity: usize, irrefutable: bool }
```

`branch` is the index into the original `Core` `branches`; it is the value the
decision carries to the diagnostic and to the branch body. `CaseSignature.tag`
is the stable constructor tag from the representation table; `irrefutable` is
true for wildcards, variables, records, and single-constructor data types.

`Literal` heads specialize by primitive value. `Array` heads specialize by
exact length, replacing the array column with its elements in left-to-right
order. The array default covers every other length. Only an exact-length edge
may project an element, and each projected index must be less than that tested
length. `Named` adds a bind action against the existing column; it does not
duplicate a scrutinee or projection.

### Decision DAG

The compiled form is a DAG of decisions over columns, with constructor tests,
literal tests, projections, and variable bindings.

```text
Decision = Leaf   { branch: usize }
         | Fail
         | Switch { column: usize,
                    edges:  [(Test, Decision)],
                    default: Option<Decision> }
Test     = Constructor { type: TypeId, tag: i32 }
         | Literal(Literal)
         | ArrayLength { length: usize }
         | Irrefutable

Action   = Project { field: u32 }        // from a bound scrutinee
         | ArrayGet { index: u32 }       // dominated by ArrayLength(index < length)
         | Bind    { id: LocalId }        // bind a value to a pattern variable
         | Map     { source, target }     // map the current column into a matrix slot
         | TestTag { type: TypeId, tag: i32 }
```

`Switch.edges` are the constructor, literal, or exact array-length tests with
their sub-decisions.
`Switch.default` is taken when no edge matches; it is `None` only when the type
is fully covered by `edges`, in which case a mismatch is a compiler bug and is
lowered to a trap. Specialization threads `Action`s along each edge so the
lowering emits projections and bindings exactly where the pattern introduces
them.

### Invariants

- Alternatives keep source order; the first matching branch wins.
- Every scrutinee expression is evaluated exactly once, before any test.
- Nested tests project from an already-bound value; no source expression is
  re-evaluated.
- A `Switch` on a sum type has at most one edge per case tag, and each tag is
  either an edge or in `default` (never both).
- A scalar literal edge tests primitive equality; duplicate numeric spellings
  with equal `f64` values share one test, including signed zero.
- An array has one edge for each observed exact length and a default for every
  other length. Every `ArrayGet(i)` is reached only through an edge proving
  `i < length`; projections follow source element order.
- A named pattern binds the exact value in its current column before its inner
  tests. Coverage erases binders but keeps their nested refutable pattern.
- Scalar literals do not cover an infinite scalar domain; a wildcard or
  variable is required. Array rows at finitely many exact lengths do not cover
  arrays of other lengths; an irrefutable row is required.
- Every `Leaf.branch` indexes the original `branches` and keeps its span.
- An alternative after an irrefutable one is unreachable and reported as
  redundant.
- Coverage is computed over the same matrix; a non-exhaustive match yields a
  witness pattern, and a redundant row yields a witness value it can never match.

## Design

### Chosen compilation

Compile each `case` by the matrix algorithm of Maranget (2008):

1. **Column selection.** Pick the column whose patterns expose the fewest
   distinct refutable heads: constructor tags, canonical scalar literals, and
   exact array lengths. A column with only irrefutable patterns is consumed
   without testing it.
2. **Specialize.** For a constructor `c`, keep rows whose pattern is `c` or
   irrefutable, replace the column by `c`'s subpatterns, and recurse. For a
   scalar literal `l`, keep rows for `l` and irrefutable rows, then remove the
   column. Number heads are normalized by numeric value, so equal spellings
   share an edge and `+0` and `-0` are one head. For an array length `n`, keep
   rows for length `n` and irrefutable rows, replacing the column with its `n`
   element patterns in source order. Irrefutable rows expand to the required
   number of wildcard columns.
3. **Default.** Keep only irrefutable rows and remove the selected column.
   Literal defaults represent the unmatched scalar complement; array defaults
   represent every length not selected by an exact-length edge. Boolean has a
   closed two-value signature, so its default may be omitted only when both
   literal edges cover that signature. Array element projections are attached
   only to exact-length edges and are emitted left to right.
4. **Share.** Hash-cons the recursive subproblems keyed by their normalized
   matrix; equal subproblems become one `Decision` node. This turns the tree
   into a DAG and tests a constructor once.

Records and single-constructor data types specialize immediately with a
projection and no tag test. Nullary sum types specialize to a `Switch` whose
edges carry no projections. Newtypes erase to their field; a newtype pattern is
compiled as the field pattern against the scrutinee itself.

### Coverage and diagnostics

The same algorithm answers usefulness questions:

- A row `r` is **redundant** when the rows above it already match every value
  `r` could match, i.e. when `r` is not *useful* with respect to them.
- The match is **exhaustive** when the matrix's default part necessarily has a
  row for every value of the scrutinee type; otherwise the *uncovered* set is
  non-empty and yields a witness pattern such as `Some _` or `Red`.

Witness construction is a byproduct of the usefulness recursion: when a
subproblem has no covering row, the algorithm returns a pattern that the
existing rows cannot match. Non-exhaustive matches and redundant rows are
frontend diagnostics; the compiler never silently emits a partial decision.
The shared `psrs-coverage` engine consumes stage-owned type facts. Type checking
uses it after checking alternatives to issue a report-only `Partial` obligation
with a missing-pattern witness. Inferred declarations may retain this
constraint; declared signatures must provide it or report `NoInstanceFound` at
P5. The existing dictionary elaboration convention is preserved consistently
for both inferred and declared constraints; `Partial` exposes no methods.
Authorized cases carry a generated `PartialFallback` trap through THIR/Core.
CC uses the same analysis for decision coverage and redundancy without
reconstructing source authorization. Diagnostics keep the case's source span.

For an irrefutable query over a finite signature, check the default matrix first
when the matrix does not observe every constructor, then construct a finite
inhabitant of a missing constructor. A complete signature specializes every
constructor; if all missing constructors are uninhabited, specialization still
checks the observed constructors for uncovered fields. Witness construction tracks types
along the current field path, so recursive products cannot expand the query
indefinitely. A recursive type without a finite constructor inhabitant does not
justify an uncovered witness. Constructor enumeration order must not affect
termination or first-match behavior.

### Rejected alternatives

- **Ordered backtracking matcher (nested if-chain).** The current lowering
  produces nested if-diamonds with `IntEq` comparisons. Rejected as the target:
  it re-tests constructors for every row, duplicates row bodies on fall-through,
  cannot share nested work, and makes exhaustiveness and redundancy checks
  separate ad-hoc analyses. It also risks re-evaluating scrutinees.
- **Decision tree without sharing.** Correct but duplicates shared subproblems
  across rows, growing code exponentially on nested matches.
- **Compile straight to MIR/CFG.** Rejected: the decision is target-neutral and
  must not name Wasm types, casts, or basic blocks. Representation tests and
  control flow belong to CC lowering and MIR structuring respectively.
- **Flatten each sum to its tag and linearly search constructor arms.**
  Rejected: it does not compose with nested patterns and leaves the default
  matrix implicit, so coverage cannot be proven from the compiled form.
- **Dynamic type tags to distinguish constructors of different sum types.**
  Rejected: constructor identity is the case tag within one sum; source type
  arguments are erased ([DEC-07](../../../decision/DEC-07-runtime-representation-for-parameterized-adts.md)).

## Algorithms

### Decision compilation

```text
compile(matrix, columns):
    if matrix is empty:
        return Fail
    if the first row has only irrefutable patterns:
        return Leaf { branch = first row.branch }
    column = choose_column(matrix, columns)
    if column has no constructor, literal, or array patterns:
        // Only irrefutable heads remain; drop the column and recurse.
        return compile(default(matrix, column), columns - column)

    // Collect constructor tags, canonical literals, or exact array lengths.
    tests = distinct_heads(matrix, column)
    edges = []
    for test in tests:
        edges.push((test, compile(specialize(matrix, column, test), columns)))
    // Only a fully covered closed signature can omit its default.
    default_decision = if signature_is_closed(column)
                          and tests cover the full signature:
        None
    else:
        Some(compile(default(matrix, column), columns - column))
    return share(Switch {
        column,
        edges,
        default = default_decision,
    })
```

The base case checks the **first** row: a later wildcard may not preempt an
earlier constructor row. A missing default compiles to `Fail` and must be
unreachable only when coverage has proved the tested signature complete.

`specialize(matrix, column, Constructor c)` keeps rows whose selected pattern
is `c` or irrefutable; it replaces the column with `c`'s subpatterns (or
`arity(c)` wildcards for an irrefutable row). Literal specialization keeps the
matching canonical literal and irrefutable rows, then removes the column.
Array specialization keeps the requested exact length and irrefutable rows,
replacing the column with the elements in source order. Its edge records the
length fact before any `ArrayGet` action. `default(matrix, column)` keeps only
irrefutable rows and removes the column. `share` interns the normalized
subproblem in a table; two structurally equal recursions under the same column
return the same node.

### Usefulness, exhaustiveness, and redundancy

Usefulness `U(matrix, q)` decides whether the query row `q` matches some value
not matched by `matrix`. Exhaustiveness is `not U(matrix, [wildcards])`;
redundancy of row `i` is `not U(matrix[0..i], matrix[i])`.

```text
useful(matrix, query):
    if query is empty:
        return matrix is empty

    head = query[0]
    match head:
        Constructor c:
            return useful(specialize(matrix, 0, c),
                          c_subpatterns(query))
        Literal l:
            return useful(specialize(matrix, 0, canonical(l)), query[1..])
        Array elements:
            return useful(specialize(matrix, 0, exact_length(length(elements))),
                          elements ++ query[1..])
        Irrefutable:
            if column has a finite signature S:
                if matrix does not observe all of S:
                    if not useful(default(matrix, 0), query[1..]):
                        return false
                    if some missing shape in S has a finite inhabitant:
                        return true
                    // Missing empty constructors cannot hide observed gaps.
                for shape in S:
                    if useful(specialize(matrix, 0, shape),
                              wildcards(field_count(shape)) ++ query[1..]):
                        return true
                return false
            else if the first column is an array:
                // The default is a length absent from the matrix.
                if useful(default(matrix, 0), query[1..]):
                    return true
                for length in observed_array_lengths(matrix, 0):
                    if useful(specialize(matrix, 0, exact_length(length)),
                              wildcards(length) ++ query[1..]):
                        return true
                return false
            else:
                // Infinite scalar domains retain their unmatched complement.
                return useful(default(matrix, 0), query[1..])
```

A witness is produced by returning a concrete pattern at the `Irrefutable`
leaves: for a constructor case, prepend the constructor to the sub-witness; for
an array default, use a length absent from the exact-length heads; for an open
scalar domain, report its unmatched complement. Redundancy reports the row's
own pattern. An open scalar complement may be rendered as `_` in diagnostics;
that marker means at least one value remains, not that all values remain.

`matrix has a full first-column signature` means every constructor of the
scrutinee type occurs in the first column or can be supplied by an irrefutable
row. This is what makes `Some _` (only) non-exhaustive while `_ | Some x`
exhaustive.

### Realizing a decision in CC

The lowering walks the DAG with an environment mapping each column to its
current CC `ValueId`:

```text
lower(decision, env):
    match decision:
        Leaf { branch } -> lower_branch(branch, env)
        Fail            -> trap
        Switch { column, edges, default }:
            value = env[column]
            fallback = lower(default, env) if default exists else trap
            for (test, sub) in reverse(edges):
                cond = test_constructor_tag_literal_or_length(test, value)
                selected = lower_projecting(sub, value, test)
                fallback = If(cond, selected, fallback)
            return fallback
```

`lower_projecting` emits one `VariantGet` or `ProductGet` per field of the
specialized constructor (skipping wildcard fields), and emits `ArrayGet(i)`
only beneath the matching `ArrayLength(n)` edge where `i < n`. It binds
variables to the current column value and recurses. Scalar literal tests use
primitive equality; String equality compares canonical UTF-8 byte length and
contents. A `Switch` whose type is a nullary sum has an empty test column, so it
compiles to a chain of `If`s over integer tags; when tags are dense and the
outer value is already the tag, the target is a MIR `Switch` rather than a chain
([control flow and tail calls](control-flow-and-tail-calls.md)).

### Edge cases

- **Empty `case`** (no alternatives): a frontend error; there is nothing to
  select and the result has no branch.
- **Only irrefutable alternatives:** the first is compiled with no test and the
  rest are reported redundant.
- **Single-constructor data type and records:** specialize immediately and emit
  projections; no tag test.
- **Newtypes:** erase; recurse on the field pattern against the scrutinee.
- **Mixed sums (some cases nullary, some with fields):** nullary edges carry no
  projection; field edges cast to the case type and project, per
  [CC IR](cc-ir.md).
- **Nested patterns:** each nesting level adds a column and an edge; projection
  happens once per field on the path.
- **Parameterized fields:** project the declared template shape and convert
  to the consumer's shape, never re-running the outer test. Bare-variable slots
  require erased recovery; composite slots use aggregate maps or adapters.
- **Guards:** the frontend lowers guarded alternatives to explicit coverage
  provenance and fallthrough structure; only unconditional source rows prove
  exhaustiveness. View patterns remain planned and would add a refutable test
  with their own evaluation-order contract.
- **Scalar literal patterns:** specialize on canonical primitive values; the
  default edge handles the unmatched complement. Boolean's finite signature is
  exhaustive with false and true. Integer, Number, Char, and String coverage
  remains conservative and requires an irrefutable row to establish
  exhaustiveness.
- **Array patterns:** specialize each observed exact length and keep a default
  edge for every other length. The default does not project elements; a
  wildcard or variable row is required to cover all lengths.
- **Named patterns:** bind the value in the current column and continue with
  the nested pattern in that same column. Coverage erases only the binder, not
  the nested tests.

## Code map

The shared `psrs-coverage` crate owns usefulness, specialization, and witness
reconstruction. The type checker projects resolved pattern types and issues
`Partial` obligations; `cc/case/coverage/` projects verified Core types and
reports backend coverage or redundancy. The decision compiler in `cc/case/`
builds the DAG; its realizer emits CC assignments. MIR/Wasm turns tag dispatch
into a `Switch` terminator and then a `br_table`.

```text
psrs-coverage/src/
  engine/             # shared usefulness and specialization
  analyze.rs          # exhaustiveness, redundancy, and witness report
  render.rs           # missing-pattern rendering
psrs-typecheck/src/typecheck/infer/
  coverage.rs         # resolved checker-type adapter
  case.rs             # Partial wanted and authorized trap fallback
cc/
  case/
    mod.rs            # lower_case entry, coverage, and DAG dispatch
    coverage/
      mod.rs          # Core type adapter and backend diagnostic report
    decision/
      mod.rs          # SurfacePattern, Decision, Test, Action, ColumnKey
      compile/        # matrix construction, specialization, sharing
      verify.rs       # path-sensitive exact-length projection checks
      realize/
        mod.rs        # realize DAG nodes and bind selected branch values
        switch.rs     # constructor, literal, and array-length tests
  layout/mod.rs       # constructor tags and variant representation requirements
mir/lower/
  assignment_string/  # StringEq lowering through UTF-8 byte comparisons
mir/
  mod.rs              # Terminator::Switch produced from a tag decision
  instruction.rs      # instruction vocabulary the case lowerer emits
wasm/lower/structure/
  region.rs           # emit a Switch as a br_table inside structured control
```

Required types and entry points:

- The decision compiler defines the pattern model of this document:
  `Row`, `SurfacePattern`, the decision node `Decision` (`Leaf`, `Fail`,
  `Switch`), matcher kinds `Test` (`Constructor`, `Literal`, `ArrayLength`,
  `Irrefutable`), and `Action` (`Project`, `ArrayGet`, `Bind`, `Map`,
  `TestTag`). The compiler entry is `compile_dag(module, newtypes,
  scrutinee_type, branches, span) -> DecisionDag`.
- Its entry point must compile one `case` against one scrutinee:

  ```rust
  impl DecisionCompiler {
      fn compile_case(
          &mut self,
          scrutinee: ValueId,
          branches: &[CaseBranch],
      ) -> Result<Decision, CaseError>;
  }
  ```

- `psrs-coverage` provides usefulness, exhaustiveness, redundancy, and witnesses
  through the `Types` interface. Each adapter resolves every nested pattern
  type after branch unification before analysis. `cc/case/coverage/` reports a
  non-exhaustive verified-Core match or a redundant row with its source span.
- `cc/case/decision/realize/` realizes a decision into CC assignments exactly
  once per scrutinee, in first-match order:

  ```rust
  fn lower_decision(
      &mut self,
      dag: &DecisionDag,
      branches: &[CaseBranch],
      scrutinee: ValueId,
      result_type: ValueShape,
      span: TextRange,
      assignments: &mut Vec<Assignment>,
  ) -> Result<ValueId, Vec<BackendError>>;
  ```

  It projects with `VariantGet`/`ProductGet`, uses `ArrayGet` only beneath a
  matching length edge, and never re-tests an already specialized outer head.
- `cc/case/mod.rs` remains the single entry point for Core cases: it checks
  coverage, reports redundant rows, compiles one decision DAG, and asks the
  realizer to produce the branch result. Newtype erasure is handled by the
  decision compiler using the newtype and representation metadata.
- `cc/layout/mod.rs` must supply the stable constructor tag per case used by
  `CaseSignature`; no decision node may name a Wasm type, cast, or basic block.
- The MIR side must define `Terminator::Switch` in `mir/mod.rs` as an `i32`
  selector with unique case values and a mandatory default, and
  `mir/instruction.rs` must carry the instruction forms the case lowerer emits.
- `wasm/lower/structure/` must emit a `Switch` as a `br_table` with
  depth-resolved labels; nested field tests remain `If` diamonds. The
  controlling contract is owned by
  [control flow and tail calls](control-flow-and-tail-calls.md), the
  constructor layout by [data representation](data-representation.md), and the
  erased-field protocol by
  [polymorphism and erasure](polymorphism-and-erasure.md).

Coverage is checked before lowering, so a generated decision must be total on
the scrutinee type; a missing default for a total `Switch` is a compiler bug.
The decision DAG is short-lived: `cc/lower/case.rs` must discard it once the CC
assignments are built.

## Invariants and verification

- The decision DAG is an internal, short-lived object; it is discarded after
  the CC assignments are built and is not a long-lived IR.
- CC verification checks every generated operation: tag and field selectors are
  in range for the representation, projections use the case type, and both
  `If` arms agree with the declared result shape (`cc/verify/variant.rs`,
  `cc/verify/ops.rs`).
- The decision verifier proves every `ArrayGet(i)` is reached only from an
  `ArrayLength(n)` edge with `i < n`. Action inputs are read from one snapshot;
  mapped and projected outputs update the facts visible to the next DAG node.
- Scalar literal tests use their declared primitive type. Number keys denote
  finite numeric values and canonicalize signed zero; String equality compares
  canonical UTF-8 byte contents, never references.
- MIR verification checks that a `Switch` selector is an `i32`, its case values
  are unique, every case and the default target exists, and every block is
  dominated by the value it tests.
- Coverage and redundancy are checked before lowering, so a generated decision
  is total on the scrutinee type; a missing default for a total `Switch` is a
  compiler bug, not a source error.
- Branch indices and spans are preserved from the original `CaseBranch`; a
  diagnostic can always point back at the source alternative.

## Worked example

Match a small sum with one field:

```purescript
data Option = None | Some Int

toInt :: Option -> Int
toInt o = case o of
  Some n -> n
  None -> 0
```

The matrix has two rows over one column `o`:

```text
row 0: [Some n]  (branch 0)
row 1: [None]    (branch 1)
```

`Some` and `None` are the only constructors, so the first column has a full
signature and no default row. Specializing on `Some` gives the submatrix
`[[n]]`; specializing on `None` gives `[[]]`. Sharing is trivial here. The
target decision is:

```text
Switch(column 0, Variant[Option],
    edges: [
        Some -> Project field 0; Bind n; Leaf(0),
        None -> Leaf(1),
    ],
    default: Fail)
```

CC lowering emits a tag read and a branch per edge (or a single MIR `Switch` on
the tag):

```text
actual   = VariantTag $option(o)
expected = Constant 0                       // Some
cond     = Primitive IntEq actual expected
result   = If cond
    (then: n = VariantGet $option case=Some field=0 o; value = n)
    (else: value = Constant 0)
```

The verifier proves `o` is available at every use, the projection names the
`Some` case, and both arms of the `If` yield `Integer`. The `Some` edge is the
only one that projects, and it does so once.

## Boundaries and interfaces

- **From Typed Core:** a `case` with a single scrutinee and source-spanned
  patterns. Nested constructors, records, variables, and wildcards are
  translated; CC representation IDs or Wasm layouts must not cross this
  boundary.
- **To CC lowering:** a decision DAG plus the original branch bodies. CC owns
  representation tests and casts, projections, bindings, conditionals, and
  switches, and must not reorder alternatives.
- **To MIR/control flow:** a tag test targets `Terminator::Switch`; record and
  field tests become projections plus `If` diamonds
  ([control flow and tail calls](control-flow-and-tail-calls.md)).
- **To diagnostics:** exhaustiveness and redundancy witnesses carry the source
  span of the scrutinee or the offending alternative.
- **Not owned:** pattern syntax and type checking (frontend), constructor
  layout ([data representation](data-representation.md)), and structuring of the
  generated control flow ([control flow](control-flow-and-tail-calls.md)).

## Open questions and future work

- **Guards and view patterns.** The fall-through edge is specified, but the
  frontend does not carry guards yet; a guard that can call arbitrary code
  complicates the "evaluate each scrutinee once" invariant only if a view
  pattern introduces a new scrutinee, which is treated as an extra column.
- **Literal, tuple, array, and as-patterns.** Literals use the same specialize
  step with an infinite complement; tuples are products; arrays and as-patterns
  need either a linear prefix decomposition or a lowered helper call.
- **Or-patterns.** They require row duplication and affect redundancy
  reporting; the matrix algorithm supports them if the frontend normalizes them
  into separate rows that share a body.
- **Warning codes.** Redundancy and non-exhaustiveness need official
  `errorCode`/warning-code agreement (`M8-W` in
  [DEC-04](../../../decision/DEC-04-official-test-suite-roadmap.md)).
- **Column-selection heuristics.** The current design specifies a
  fewest-constructors heuristic; cost models tuned to Wasm local count and
  branch depth remain open.

## Implementation notes

`psrs-coverage` runs cycle-safe usefulness analysis over constructor and record
patterns, including nested fields and recursive data types. The checker issues
witness-bearing `Partial` obligations before Core lowering; annotated values
without authorization reject at P5. Repeated record labels retain separate
logical occurrence columns in coverage, following the native linter's
conservative approximation; coverage does not prove correlation between tests
of the same runtime field. Decision compilation preserves every binder and
refutable test while sharing the physical field projection, so that
approximation does not drop runtime tests. The CC adapter independently checks its
verified-Core input and emits one source-spanned P8
warning for each redundant row. The driver exposes warnings on compiled
artifacts with their source index, and the CLI prints them for `build` and
`wat` commands.

`cc/case/decision/` compiles `SurfacePattern` rows and typed columns into a
hash-consed DAG. It alpha-normalizes residual column slots before memoization,
preserves source-order first-match behavior, and retains branch and test spans.
The CC realizer routes nullary enums, single- and multi-constructor products,
records, newtypes, and nested combinations through this DAG. It emits only
needed field projections; an impossible missing-tag edge becomes CC
`Unreachable`, then a typed MIR `Unreachable` instruction and Wasm `unreachable`.
Nullary enum dispatch lowers through CC `TagSwitch`, MIR
`Terminator::Switch`, and Wasm `br_table`. Field-bearing sums extract their tag
once and realize the selected edges with CC `If` assignments.

CC derives erased projection behavior from the stored slot shape. Constructor
and record layouts normalize declared field templates. Bare-variable slots
use `Reference(Erased)`; composite slots retain canonical references. Recovery
to an erased scalar uses its typed GC box. Nominal array and closed-record
layout changes use explicit aggregate conversion plans, and function signature
changes use adapters instead of casts between distinct closure types. Concrete and generic `Wrap` construction and matching
have component execution coverage. Verified Typed Core fixtures exercise
generic record patterns where current source lowering does not retain those
consumer shapes. The [generic aggregate acceptance record](../../../implementation/backend/generic-aggregate-erasure.md)
keeps source and backend fixture evidence distinct. Open-row patterns remain
outside this conversion contract.

Coverage and DAG compilation currently use separate internal matrix types and
recursions. They implement the same constructor specialization and row-order
rules, with regressions covering redundant duplicate rows, first-match
selection, spans, and binding projections. `lower_case` has no production
matcher fallback; a user-defined type without a runtime representation is
rejected before DAG realization. Literal, guard, and view patterns remain
future work as described above.

The regression suite exercises the mapped stage boundaries: coverage unit tests
check useful/uncovered witnesses and redundant rows; the driver regression
`reports_a_missing_nested_constructor_as_a_coverage_witness` checks the P5
diagnostic, nested witness, and exact case-expression span; and
`exposes_redundant_case_alternatives_as_source_spanned_warnings` checks the
offending alternative range. Decision-compiler tests preserve the first branch
for duplicate constructors, while the realizer regression
`compiled_root_switch_resolves_the_realizer_root_slot` checks the resulting CC
tag switch, selected branch bodies, and row spans. The driver regression
`lowers_enum_case_to_mir_switch_and_wasm_br_table` covers the CC-to-MIR-to-Wasm
switch path.

These regressions enforce the Code map's observable contracts across stages.
The implementation uses finer nested Rust modules and internal entry points
(`compile_dag`, `coverage::analyze`, and `FunctionLowerer::lower_decision`);
there is no structural regression that locks the illustrative file placement
or the exact pseudocode signatures in the Code map. Coverage and compilation
also still use separate matrix representations, so their agreement is tested
through behavior rather than guaranteed by sharing one implementation.

Two audit additions strengthen the behavioral contract. An exhaustive
first-match oracle (`decision/compile/oracle_tests.rs` and
`oracle_record_tests.rs`) compiles every small sum and closed-record matrix and
compares the realized DAG and coverage result against a direct interpreter,
which is the oracle comparison the design requires. A bounded recursive-ADT
oracle in `coverage/tests.rs` checks termination and witness correctness. The
realizer now reports an internal DAG invariant violation (an unbound column or
a missing representation) as `BackendErrorKind::InvalidCompilerIr`, while
coverage failures remain source-associated `UnsupportedSource` diagnostics.

## References

- Augustsson, L., *Compiling Pattern Matching* (1985).
- Wadler, P., *Efficient Compilation of Pattern Matching* (1987), in Peyton
  Jones, *The Implementation of Functional Programming Languages*.
- Maranget, L., *Warnings for Pattern Matching*, Journal of Functional
  Programming (2007).
- Maranget, L., *Compiling Pattern Matching to Good Decision Trees* (2008).
- [DEC-07](../../../decision/DEC-07-runtime-representation-for-parameterized-adts.md)
  and
  [CC IR](cc-ir.md):
  erased parameterized fields and the target-neutral variant representation.
- [Control flow and tail calls](control-flow-and-tail-calls.md): `Switch` and
  structured control.
