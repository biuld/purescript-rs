# Type Inference and THIR

**Feature:** F-02

**Status:** Draft

**Prerequisites:** [kinds](kinds.md), [modules and resolution](../semantics/modules-and-resolution.md), type schemes, subsumption, and skolemization.

**Summary:** P5 infers ordinary expressions and checks annotated polymorphic expressions using PureScript's quantified and constrained types. It performs higher-rank subsumption, row unification, and class entailment, then emits verified THIR with checked types and explicit evidence. Inference and the checked IR share one type spine, every type unknown carries the kind the kind layer maintains for it, and a declaration's inferred constraints become its scheme's constraints rather than obligations that must already be solved.

## Scope

This document owns schemes, instantiation, generalization, bidirectional checking, signatures, term and binder typing, subsumption, the shared type spine, and THIR. [Kinds](kinds.md) owns kind legality and the kind of every unknown; [rows](rows-and-records.md) owns row equations; [classes](classes-and-evidence.md) owns constraint entailment and evidence. Runtime erasure belongs to the backend.

## Background

HM inference supplies declaration generalization; unannotated local bindings do not generalize new inference unknowns, but retain quantifiers already present in their values. PureScript additionally supports `forall` beneath arrows, constrained types, explicit type application, and row-polymorphic records. Variable synthesis freshens an existing scheme while retaining its `forall`; value application and monomorphic checking instantiate it. Checking against an expected `forall` skolemizes it and rejects escaping skolems. Subsumption handles function variance and inserts dictionary evidence at permitted expression boundaries. Recursive declarations are checked as dependency groups; signatures supply polymorphic recursion where accepted by the source language.

## Model

```text
InferType = Constructor | Variable | Application
          | ForAll | Constrained | RowEmpty | RowExtend | TypeLevelString
          | TypeLevelInt | Skolem | Wildcard | Unknown(InferVarId)
Scheme = { quantified_type_vars, quantified_kind_vars, constraints, body }
THIR = { declarations, typed expressions, typed binders,
         explicit type and dictionary evidence, source_ranges }
```

`InferType` is the whole type spine plus the inference-only `Unknown` and `Wildcard` nodes. HIR type expressions are elaborated into it, the kind layer reads the same expressions in a kind position, and THIR and Core keep the result, so a row, a type-level literal, and a primitive head mean one thing at every stage. An arrow is `Application(Application(Constructor(Function), a), b)`, a record is `Application(Constructor(Record), row)`, and a user type keeps its resolved declaration identity however many arguments it is applied to.

`Constrained` is a typechecker node, not a checked-IR node. Finalization discharges each constraint of a scheme into a dictionary parameter, so THIR and Core keep the spine without it, exactly as official PureScript's `ConstrainedType` disappears once dictionaries are elaborated. `Unknown`, `Wildcard`, and `Skolem` are inference-only as well: a quantified variable that survives generalization is a THIR `ForAll` binder, not an exported solver cell.

Inference unknowns have levels, kinds, and substitutions private to P5. Quantified variables and skolems have distinct identities and scopes. `Effect a` is an ordinary imported type application for P5: no compiler-native effect row, handler, private constructor, or special inference rule is introduced, and unification does not identify it with a function. Its runtime closure is produced later by one representation lowering ([effects](../../backend/fp/effects.md)). THIR and Core carry the same representation ([DEC-15](../../../decision/DEC-15-unified-type-representation.md)).

Inference state has three owners with distinct lifetimes. The `SemanticEnv` is immutable for the module being checked: imported signatures, visible instances, checked kinds and roles, class and constructor tables, synonyms, and type names. The `InferState` is the mutable solver: substitutions, levels, the kind substitution and the kind of every unknown, wanted constraints, solved evidence, and diagnostics. `Scope` is the lexical chain: globals, locals, givens in scope, and annotation variables. Rigidity belongs to the solver and is introduced by quantifier checking. Entering or leaving a scope and speculating over a candidate are operations on those three, with one snapshot and rollback, so a feature cannot save a different subset of fields than its neighbour.

An expression integer has two distinct facts: its checked source type is `Int`,
and its exact mathematical value may or may not fit the runtime's signed i32.
Inference retains the mathematical value without truncating it to a host
integer. Publishing an i32 literal requires an explicit representability check;
a checked `Int` type alone is insufficient. Source ranges survive that check.
The shared source-integer parser also serves signed literal patterns, whose
coverage representation requires their validated i32 value. Expression
finalization retains `SourceInteger` in provisional THIR. The literal owner
first verifies every typed term, including dead branches, then discharges
literal obligations and verifies the result again. Only that result and its
closed interfaces are published as a successful P5 producer. Core rejects any
remaining `SourceInteger`, including a bounded one; conversion is explicit.

The designated source sign operation is the canonical `Data.Ring.negate`
value, or the registry's `IntNeg`. Designation alone grants no rewrite. A
bounded symbolic proof follows checked producer definitions, lexical value
aliases and the already-selected dictionary evidence, and must establish
`IntNeg argument` or `IntSub 0 argument` at the checked `Int -> Int` use type.
New wrapper lambdas retain their own origin; unrelated same-name values gain
no rule. Unknown foreign values, casts, writes and possible traps grant no
proof. The ordinary library implementation remains in use for runtime operands,
including i32 negation's wrapping behavior. No in-scope name is bypassed.

Closed Boolean proofs may select a branch after its type/evidence checks have
run. Unused inert local values may disappear after lexical dependency analysis;
captures and dictionary uses keep their dependencies alive. Every remaining
mathematical integer is checked with the shared exact conversion before global
pruning. Ordinary calls cannot erase a wide argument by ignoring it. Producer
term bodies are separate from imported type assumptions: signatures alone do
not establish a function's implementation. The symbolic proof is bounded at
4096 term/evidence steps; an unproved operation leaves its range obligation intact.

An explicit primitive binding is interpreted conditionally on its existing P8
contract. Literal elaboration preserves all original external tables and
checked signatures; P8 still validates even unused bindings before ABI erasure.
The literal pass does not duplicate or discharge that validation. See the
[integer literal acceptance record](../../../implementation/frontend/integer-literal-range.md).

## Design

Infer synthesizable expressions and check expressions with expected types. Instantiate `forall` and solve constrained uses through class entailment. When checking a signature or higher-rank argument, skolemize expected quantifiers, perform structural subsumption, and check that skolems do not escape. Function parameter comparison is contravariant and result comparison covariant; record subsumption compares common labels and checks closed-row extras and omissions. Evidence can be inserted at elaboration sites, while comparison under a type constructor cannot invent term-level dictionaries.

A multi-scrutinee case or multi-equation declaration retains a `MatchProduct`
until checking. Its fields are independent pattern scrutinees: a local
structural `forall` survives variable patterns, and each branch instantiates
its own bound value at use. Patterns requiring a monotype instantiate only
that field. The checked product becomes a closed record in THIR. Ordinary
source record construction and updates instantiate fields whose source is a
name, constructor, or visible type application of one. An explicitly annotated
polymorphic field retains its checked boundary. This is official
`inferWithinRecord`/`propertyShouldInstantiate`; the rule does not apply to the
independent scrutinees of a `MatchProduct`.
Guard fallthrough captures the saved product to preserve the same rule.
An unannotated array instantiates each element before unifying its element
type. Arrays checked against an explicit element type retain the bidirectional
checking path, including explicitly quantified elements.

An inferred lambda instantiates the leading quantifiers and constraints of its
body before constructing its arrow type. A declared polymorphic result is
checked through the expected-result path instead. For case analysis, constructor,
literal, record, array and monomorphic typed patterns instantiate the scrutinee
before matching; variable and wildcard patterns do not force that boundary.
Each independent field of a multi-scrutinee case follows the same rule.

A local signature's written `forall` binders scope over its annotated body,
including visible type arguments there. They leave scope before the next
binding and the enclosing `let` body are checked. Kind-reference checking and
term checking must observe that same boundary.

An expression ascription checks its body in the scope of its written binders
and constraints, then adapts the checked value to its surrounding expected type.
Leading expected quantifiers and givens enter their scope before an inner
ascription is checked. A nested written quantifier shadows the outer one by
identity. Adaptation does not recheck that body under different binders: it
retains the whole checked value in a local binding and checks a reference using
the ordinary instantiation, subsumption and dictionary operations.

The same preservation boundary applies when a compound polymorphic expression
is consumed by an application, monomorphic check or visible type application.
Its original definition keeps its quantified types and evidence; a freshened
reference consumes the required binders. A wrapper's quantified result has its
own alpha-equivalent binder scope, distinct from the definition and reference.
Freshening uses the shared scheme and kind operations, and the value is
evaluated exactly once in its original position. Atomic references already
have a declaration boundary; a pending method retains its explicit dictionary
selection contract.

One scheme use owns one kind renaming across its invisible prefix, visible
binders, structural quantifiers, body and constraint arguments. Resolving an
alias of a shared kind must not create a second parameter. Renaming a structural
type binder applies that enclosing renaming to its recorded kind; it preserves
unmapped free kinds from the surrounding context. Opening a structural quantifier
substitutes type values without independently instantiating those context kinds.
These operations do not supply missing declaration-level semantic kind arguments
or generalize variables that the scheme has not quantified.

Coercion primitives checked against an expected arrow take its parameter and
result as their exact source and target boundary types. Function variance must
not instantiate a quantified input and leave the cast's stored source at an
unresolved monotype. Checked casts retain a `Coercible` obligation over those
same boundary types; unchecked casts retain their declared unchecked origin.
This contextual boundary check does not change ordinary function subsumption.

Lexical givens and their superclass projections discharge a wanted only when
all resolved argument types already agree. Dictionary lookup does not unify an
unconstrained wanted variable with a given's skolem: that would prematurely
choose the type of an unannotated local binding before its uses constrain it. Functional
dependency improvement remains the owner of permitted argument refinement,
including dependencies exposed by the instantiated superclass closure of each
lexical given.
For example, under `BoundedEnum a` with an `Ord a` superclass, a local integer
stepper's `Ord ?state` must stay residual until its enclosing declaration
generalizes it or it is fixed by its integer seed; the superclass dictionary proves `Ord a`, not `Ord ?state`.

Infer a recursive SCC with shared placeholders, respecting explicit signatures, then solve and generalize only variables permitted by the environment and remaining constraints. Use kind-correct constructor and pattern types; type-check case alternatives, literals, arrays, record operations, newtypes, and foreign imports. Visible type application `e @T` substitutes `T` for the operand's outermost quantifier after a kind check and is erased, and `e @_` consumes that quantifier without choosing a type. A typed hole `?name` is one inference variable. An expression hole has kind `Type`; a hole in a type has a fresh kind, the same as a wildcard. After the module is solved, `HoleInferredType` reports the type that variable was solved to, and the hole is not lowered to THIR. A quantified kind argument is instantiated implicitly, because no source form applies one to a type constructor. Build THIR only after zonking, ambiguity checks, and evidence elaboration.

A declaration's scheme carries the constraints that were inferred for it, whether or not the source declared them. Generalization is therefore one sequence and not two:

```text
solve what can be solved       -> evidence for the obligations that a given,
                                  a superclass path, an instance, or a
                                  primitive relation discharges
retain what may be generalized -> the residual wanted constraints, with their
                                  origins, are the scheme's constraints
check ambiguity                -> every residual variable is determined by the
                                  result type and the class functional
                                  dependencies, or AmbiguousTypeVariables
generalize type and constraints -> quantify the unknowns that survive, each
                                  with the kind the kind layer recorded for it
abstract dictionaries          -> one dictionary parameter per retained
                                  constraint, in source order
```

Requiring every wanted constraint of a signatureless declaration to be solved before generalization rejects a program official PureScript accepts: `f x = method x` for `class C a where method :: a -> a` must infer `C a => a -> a`, and demanding the constraint first turns it into `NoInstance`. Only genuinely ambiguous or unsolved constraints are errors. Official PureScript draws the same line in the other direction: residual constraints of a recursive group are reported rather than generalized, because generalizing them would admit unsound polymorphic recursion.

Every type unknown's kind is maintained where the unknown is bound, not where it is used. `bind_type_variable` performs the occurs check, the skolem-escape check, level adjustment, and kind compatibility through the one kind solver; a row-valued binding checks `Row k`, and a `forall` binder's kind annotation is checked against the kind recorded for that variable. Whether a kind is therefore enforced must not depend on the feature that triggered the binding, so no feature keeps its own kind table or its own compatibility test.

Preserve `ForAll` beneath arrows and inside fields during signature
elaboration. A lambda parameter with a quantified expected type enters the
local environment as a polymorphic value; each reference opens only its
leading quantifiers with fresh unknowns. Constructor patterns and record
projections retain the same field quantifiers. Checking a record literal or
constructor argument propagates the expected field type to its value, rather
than first inferring all values as monotypes.

Checking a leading `forall` allocates a fresh skolem scope and checks the body
with rigid representatives of its binders. Substitutions of unknowns that
outlive that scope must not contain its skolems. Restore quantified binders in
the checked result after the escape audit; do not export solver skolems as free
Core variables. Generalization excludes locally bound variables and never
captures a skolem. Substitution below `ForAll` respects binder shadowing and
uses fresh identities to avoid capture.

Higher-rank checking does not imply arbitrary impredicative inference. When
an expected type is an unconstrained unknown, instantiate an inferred
polymorphic expression before solving the unknown, following the official
checker's rule. Explicit polymorphic fields and annotations supply the
boundaries at which a polymorphic value may be retained.

When checking an application against a monomorphic result context, constrain
the callable's result before checking its argument. This keeps a known result
such as `Int` concrete while a rank-N callback opens a skolem scope, so a rigid
mismatch reports `TypesDoNotUnify` rather than a premature `EscapedSkolem`.
Instantiate the result with the ordinary scheme operation and apply any result
dictionary evidence to the actual application. Contexts containing nested
universal or qualified types retain synthesis followed by subsumption: pushing
them into fresh constructor parameters would admit impredicative inference.
The common unknown-binding escape check remains authoritative.

Core replays those checked explicit instantiations, including universal types
used as nominal constructor arguments. Its shared type matcher binds only the
declaration's flexible parameters and retains a replacement's complete `ForAll`
structure. Repeated occurrences must agree, constructor fields use the same
bindings, and nominal slots remain invariant. This replay does not change P5's
rule for solving unconstrained inference unknowns.

Rejected alternatives: pure HM cannot check higher-rank signatures; unifying a `forall` as though it were a monotype is unsound; generalizing recursive uses before group checking admits unsound polymorphic recursion; and carrying solver cells into THIR breaks the P5 boundary. Demanding that a signatureless declaration's constraints already be solved is rejected because it makes a hand-written signature a precondition for inferring a qualified type. Letting each feature module check kinds for itself is rejected because whether an operation is kind-corrected would then depend on the caller's path.

## Algorithms

```text
check(expr, expected):
    if expected begins with forall: skolemize binder, check body, reject escape
    if expected begins with constraint: bind given evidence, check body
    if expr has a written annotation:
        check its body at that annotation within the written binder scope
        retain the checked value and check a reference against expected
    if expr is lambda and expected is arrow: bind parameter, check result
    if expr is record: check each field against its expected field type
    if expr is application and expected is monomorphic:
        synthesize callable; instantiate its leading quantifiers/constraints
        instantiate and subsume its result against expected; retain evidence
        check argument against parameter; apply result evidence to application
    otherwise synthesize expr and subsume synthesized type against expected

infer_variable(scheme):
    freshen existing binders and their kinds, preserving visibility
    retain forall and its nested constraints; apply only exposed constraints

infer_local_binding(value):
    synthesize value; retain its existing quantifiers without generalizing unknowns
    elaborate a retained pending method under its quantified dictionary parameters

infer_application(function, argument):
    synthesize function; instantiate only its leading quantifiers/constraints
    if its arrow is known: check argument against the parameter type
    otherwise infer a monomorphic argument and solve an arrow with fresh result

infer_lambda(parameter, body):
    bind parameter at a fresh monotype; synthesize body
    instantiate body's leading quantifiers and constraints
    construct arrow(parameter_type, instantiated_body_type)

subsume(actual, expected):
    if expected begins with forall:
        enter a fresh scope; skolemize expected; recurse and reject escape
    if actual begins with forall:
        instantiate its leading binders inside the current comparison scope
    elaborate actual constraints where expression evidence can be inserted
    compare arrows contravariantly/covariantly and records by row rules
    otherwise unify kind-correct monotypes

infer_group(group, environment):
    allocate placeholders; expose declared signatures at recursive uses
    infer/check all bodies and patterns; solve row and class obligations
    for each declaration: solve the wanteds a given, superclass path, instance,
        or primitive relation discharges, and retain the rest as its constraints
    for each declaration: check that every residual variable is determined by
        the result type and the class functional dependencies
    generalize each declaration's type and constraints, quantifying the
        permitted unknowns with their kinds
    abstract one dictionary parameter per retained constraint
    zonk types and emit typed declarations with explicit evidence

bind_type_variable(variable, ty, span):
    reject an occurs-check failure and a skolem escape
    adjust the levels of ty to the variable's level
    unify the recorded kind of variable with kind_of_type(ty);
        report KindsDoNotUnify when they differ

speculate(f):
    snapshot the mutable InferState and lexical Scope
    run f; on failure restore both snapshots and report no progress
    on success keep the result, including any diagnostic the caller must preserve

with_scope(f):
    save locals, annotation variables and solver level; run f; restore them

with_givens(givens, f):
    add evidence and temporary argument rigidity; run f
    restore prior evidence and remove only the temporary rigidity
    retain skolems allocated by f
```

Occurs checks traverse applications, rows, quantifiers, and constraints. Type errors retain both expected and actual types and the originating source range. Row normalization reports an invalid shape rather than returning a partial row; see [rows](rows-and-records.md). A speculative candidate uses `speculate`, so a failed match leaves no substitution, level, kind, or diagnostic behind, and a diagnostic a caller must keep is re-emitted deliberately instead of surviving by accident.

Comparison-local unknowns may refer to the comparison's skolems; unknowns
created outside that scope may not. This distinction accepts two equivalent
quantified signatures without allowing an inferred monomorphic parameter to
escape into a higher-rank signature.

## Code map

`crates/psrs-typecheck/src/typecheck/` owns `infer/` for synthesis and expected
type propagation, `signature.rs` for scoped signature elaboration, `unify.rs` for
equality, `order.rs` for the binding-group order and whether a group is recursive,
`group.rs` for the per-group solve, retain, ambiguity, generalize, and abstract
sequence, `generalize.rs` for residual-constraint generalization, `rows.rs` for the
shared row normalizer, and focused `rank_n/` and `kind/` modules for subsumption,
quantified instantiation, skolem scopes, and the shared kind solver. `classes/`
provides the adjacent constraint solver. The semantic entry consumes HIR and the
program-wide checked kind environment and produces THIR. `crates/psrs-thir/src/`
owns checked types, expressions, evidence, and
`verify_module(&Module) -> Result<(), Vec<VerifyError>>`.

The state is split so the split is visible in the types:

- `SemanticEnv` is built once per module from the program-wide checked
  environment and the module's own declarations, and is read-only afterwards.
  Imported signatures, visible instances, `CheckedKindEnv`, class and constructor
  tables, synonyms, and type names live here.
- `InferState` holds the substitutions, levels, the kind substitution and per-unknown
  kinds, wanted constraints, solved evidence, and diagnostics. `InferState::snapshot`
  and `restore` are the only way state is saved, so a speculative path cannot
  accidentally omit the kind table that a later binding depends on.
- `Scope` holds globals, locals, givens and annotation variables. `with_scope`
  restores locals, annotation variables and solver level; `with_givens` restores
  the evidence chain. Givens do not quantify their argument variables. Skolem
  rigidity belongs to `InferState` and persists after lexical scope exit.

The higher-rank owner provides `check_expr(expr, expected)`,
`subsume(actual, expected, evidence_mode)`, and scoped
`instantiate_forall`/`skolemize_forall` operations. Evidence mode distinguishes
expression boundaries that can insert dictionaries from structural comparison
inside a type. Both THIR and Core retain `ForAll` with bound identities and
body references, including at local binder and field types. The kind owner
provides `denote_kind`, `primitive_kind`, `unify_kind`, `bind_kind_variable`, and
`kind_of_type` as described in [kinds](kinds.md); coercion and rows call those
rather than re-deriving kinds.

## Invariants and verification

Every THIR expression and binder has a kind-valid type; every reference is resolved; every required dictionary is supplied or abstracted; and no unknown, wildcard, or escaping skolem remains. Quantified variables have valid scope. Every type unknown has a kind, and every binding preserves kind compatibility, so no expression can be typed at a kind its declaration forbids. Every inferred declaration's constraints appear in its scheme, and every scheme constraint becomes a dictionary parameter in the emitted declaration, so a signature is never a precondition for using a class. Every speculative path restores the whole mutable state on failure. Accept and reject cases cover rank-N arguments, subsumption direction, explicit type application, recursive signatures, inferred constrained polymorphism, rows, ADTs, and ambiguous constraints; compare them with official `purs`.

## Worked example

`apply :: (forall a. a -> a) -> Int` requires an argument polymorphic at the call site. `apply (\x -> x)` checks the lambda against a skolemized `forall a. a -> a`; a monomorphic `Int -> Int` argument fails. An inferred local lambda needs an explicit polymorphic annotation for independent instantiation: `let id = (\x -> x) :: forall a. a -> a in id id`. An unannotated local identity is monomorphic, so self-application is an infinite type.

For `class C a where method :: a -> a`, the declaration `f x = method x` has one wanted `C ?a` that no instance discharges. Generalization retains it, checks that `?a` occurs in `f`'s result type `?a -> ?a`, quantifies `?a` with kind `Type`, and gives `f` the scheme `forall a. C a => a -> a` with one dictionary parameter. `f 1` then instantiates that scheme and solves `C Int` at the use, while `f (\y -> y)` is rejected for lacking `C (Int -> Int)` if no such instance exists.

## Boundaries and interfaces

A successfully checked module publishes immutable value and instance interfaces before
constraint erasure. Each interface closes its type variables over explicit
lexical binders, retaining their visibility and checked kinds, structural
quantifiers, class constraints in dictionary argument order, nominal declaration
identities, type-level literals and declaration ranges. Kind parameters are
closed jointly so kinds shared by different binders remain shared. No solver
substitution, inference unknown or mutable cell crosses the module boundary.
Only the producer constructs these interfaces, and only after its required
kind, type, evidence and checked-IR validations succeed.

An instance interface closes the producer's solved class head and context in
one binder scope. It preserves context-only variables, their checked kinds,
class identities and type-level literals. Importers open that scope freshly
and the common instance solver instantiates its variables for each selection.
They must not reconstruct a derived representation from a source wildcard or
an erased dictionary. Class-imposed kinds are recorded by the common kind
owner even when an empty dictionary has no fields that mention its parameters.

The program driver threads successful interfaces in dependency order and
selects imported values by the resolver's export/import identities. Inferred,
written, qualified, transitive and re-exported values use the same consumer
instantiation contract. A failed producer publishes no checked interface;
lenient compilation retains its diagnostic and skips dependent checking rather
than certifying unavailable metadata. Handwritten signatures can be assumptions
inside a checked dependency group, but are not substitutes for a failed
producer's result. Cycle handling must state which assumptions are trusted.

Instance selection follows the same successful-producer rule in strict and
lenient compilation, preserving the resolver's instance visibility and the
driver's checked support closure. A missing checked wildcard instance is an
invalid input. The low-level compatibility API may accept concrete source
instance heads under an explicit already-checked trust assumption; it cannot
recover a producer's solved wildcard through that path.

The interface is a P5 semantic artifact, separate from HIR and from
constraint-erased THIR. Reconstructing an inferred scheme from dictionary arrows,
adding types to CST, or re-running a dependency's inference in each importer
would violate this boundary.


P5 consumes normalized HIR and the program-wide checked kind environment. It emits verified THIR for [Core lowering](../semantics/core-lowering.md). No inference substitutions, class search state, or runtime layouts cross the boundary. WIT-bound foreign declarations receive ordinary checked PureScript types; ABI validation occurs later.

THIR is verified, and the verification has a stated boundary. `verify_module` checks what THIR alone can decide: every type reference indexes the module's type table, quantified variables are in scope at every use, each expression and binder is typed against its checked type, a local or global reference is a valid instance of its scheme, literals and aggregates match their type's shape, and each evidence node matches the constraint it claims to prove at the expression boundary. Three guarantees are trusted from P5 rather than re-derived, because THIR deliberately does not carry the metadata they need: kind legality of a type, which the checked kind environment established and THIR does not repeat; coherence of instance selection, which the solver established when it chose a branch; and the derivation of a `Coercible` proof from roles and newtype visibility. THIR keeps quantifier identity and variable scope precisely because it does check those, and it retains the checked `Coercible` boundary types so the verifier can reject a proof attached to a different conversion. Any future guarantee that must be verified rather than trusted needs the corresponding immutable metadata added to THIR; the verifier does not claim a check it cannot perform.

## Open questions and future work

Track official behavior for partial signatures, and ambiguity/defaulting in executable compatibility cases. [DEC-04](../../../decision/DEC-04-official-test-suite-roadmap.md) records implementation coverage, not changes to this semantic target.

Visible type application follows official `TypeChecker/Types.hs`. A binder is visible only when the source wrote `forall @a.`. A plain `forall a.` binder is invisible and is instantiated before a visible application can select it. `@T` kind-checks its argument against the next visible binder and substitutes it; quantifiers the application does not select stay quantified, so a later check against a monotype is what instantiates them. `e @_` makes that binder invisible without substituting, so `f @_ @Int` selects the following one. Value application and a check against a monotype instantiate every leading quantifier. Class parameters are the visible prefix of a method type, not a side table. `failing/VisibleTypeApplications1.purs` and `failing/VisibleTypeApplications2.purs` report `CannotApplyExpressionOfTypeOnType`. `failing/ClassHeadNoVTA3.purs` reports `NoInstanceFound`.

The type checker kind-checks a visible argument against its quantifier. A `Symbol` argument, a higher-kinded argument, and a leading quantified kind are legal when they match, and a mismatch is `KindsDoNotUnify`. A visible binder that the result type does not mention stays quantified, so `identityCheck @Id` and `constCheck @(Const Int)` type-check. Each use of a polykinded constructor instantiates its kind variable. `passing/4500.purs` and `passing/4535.purs` compile, validate and execute with the locked package; the [Phase 4 review](../../../implementation/frontend/phase-4-acceptance.md) records their public VTA and reflection acceptance. `passing/VTAsClassHeads.purs` type-checks, including a class-head chain such as `constClass @Int @Number`.

## References

- [PureScript type checker](https://github.com/purescript/purescript/blob/master/src/Language/PureScript/TypeChecker/Types.hs), [subsumption](https://github.com/purescript/purescript/blob/master/src/Language/PureScript/TypeChecker/Subsumption.hs), and [skolems](https://github.com/purescript/purescript/blob/master/src/Language/PureScript/TypeChecker/Skolems.hs). `typesOf` is the reference for the solve, retain, ambiguity, and generalize sequence and for rejecting residual constraints in a recursive group.
- [Kinds](kinds.md), [rows](rows-and-records.md), [classes](classes-and-evidence.md), and [primitives](prim.md).

## Implementation notes

`InferType` has no explicit row-constructor node or `KindApplication`.
Signature elaboration accepts the `Record` and `Row` primitive heads, the general
`Row` form, type-level `String` and `Integer` literals, and a record row tail that
is an ordinary type; `Type`, `Constraint`, and `Symbol` are also accepted as
ordinary type constructors with the kinds their primitive declarations give
them. Naming one of these constructors does not require a kind application.
There is no `KindApplication` node in the source type spine. PureScript's CST
has no kind-application node either: its kind checker synthesizes `KindApp` when
ordinary type application instantiates a polymorphic kind, and this compiler
performs that instantiation in the kind solver. No source form applies a kind
argument to a type constructor, so retaining the internal node is not a
source-compatibility requirement. `forall @a b .`, `t :: k`, and the visible
type application `e @T` are the forms that name a kind or type explicitly, and
each is a separate CST node rather than an application of a kind argument. A
negative type-level integer is likewise not a prefix-operator node: `- 1` is the
literal `-1`, carried by the literal's own text as `1` is carried by `1`.
Record syntax and an equivalent `Record`
application reach one construction: `elaborate_record` builds the same
`Application(Constructor(Record), row)` the explicit application does. The
primitive classes are declared with their kinds and functional dependencies;
their rule and report coverage is owned by [primitives](prim.md) and measured in
[D-04](../../D-04-suite-roadmap.md).

Generalization retains the wanted constraints a signatureless declaration could
not discharge. `solve_wanted_constraints` takes the policy for a constraint it
cannot discharge and returns the ones it retained, so the line between solving
and retaining is one decision rather than two. A declared signature keeps the
`RequireSolved` policy, because its own dictionary parameters are the only
evidence it has. A declaration without one retains an obligation only when some
argument is still a flexible unknown, which is official's `canBeGeneralized`: `C
?a` is deferred to generalization, `C Int` and a rigid `C a` are missing
instances. Nullary constraints can be generalized on their own. Report-only
`Fail` and `Partial` follow this shared retention policy: `Fail (Quote ?a)` can
remain residual while `Fail (Text "message")` reports immediately, and nullary
`Partial` can remain residual until a context requires it to be solved. `order.rs` reports whether a group is recursive, and that decides
whether a retained obligation is generalized or reported as
`CannotGeneralizeRecursiveFunction`. `check_residual_ambiguity` measures a
retained obligation's variables against the result type and the one functional
dependency closure, which `check_ambiguity` also uses, and
`abstract_dictionaries` gives each retained constraint one parameter whose type is
that constraint's own dictionary type, recorded as `WantedSolution::Abstracted`
so the body's evidence and the parameter the scheme hands on are one dictionary.
`group.rs` runs the sequence and `entry.rs` hands it the module. A wanted from an
earlier declaration is not re-solved: that declaration has already generalized or
reported it, so a second attempt could bind a variable it has since quantified.

A finished binding also owns the flexible implementation variables that no
public result type mentions, such as the phantom argument in `discard Proxy`.
After solving and ambiguity checking, generalization traverses its checked
expression, patterns, cast boundaries, and solved evidence. It records the
remaining free variables as additional scheme binders with their checked
kinds. Variables already bound by a nested scheme or rigid quantifier are not
captured, and variables belonging to an outer level stay in that scope. This
applies to declarations, local bindings, and instance dictionaries. It supplies
explicit THIR scope for internal types without choosing a default type or
adding evidence for an unsolved obligation; unused binders in the public type
remain meaningful when the implementation mentions them.

Unannotated local `let` and `where` bindings do not generalize fresh unknowns,
as in official PureScript's `inferLetBinding`. They retain an existing quantified
value, regardless of binder visibility: `let f = identity` can use a declared
polymorphic identity at different types, and `let f = method` retains the class
parameter and its qualified dictionary function. Only already-exposed constraints
become enclosing obligations. A pending method field selection must be elaborated
under dictionary parameters when its quantified value is retained; ordinary
terms already contain their dictionary function and keep their evaluation order.
Variable synthesis shares one scheme-freshening operation across globals,
locals, imported declarations and foreign signatures, preserving binder kinds
and source spans. Applications, monomorphic checks, inferred lambda results,
record projection/update and Boolean conditions consume their required
monotypes through the shared instantiation and expected-checking operations. This is preservation of inherited quantifiers,
not inference of a new local qualified scheme.

Fresh unknowns and wanteds introduced by a local lambda or application still
belong to the enclosing declaration. Local uses can solve those unknowns before the
enclosing binding group solves, checks ambiguity, and generalizes. A local's
unused class obligation is still an obligation of that declaration: `f y = let
g x = method x in y` is ambiguous when `method :: C a => a -> a`, because the
result of `f` does not determine `a`. Functional dependencies use the same
closure over all retained constraints before deciding ambiguity.

An explicit polymorphic local annotation owns its checked quantifiers and
constraint dictionaries. Each use instantiates that declared type; it does not
share the unannotated-binding unknowns. An enclosing body traversal preserves
these structural binders and must not capture them again. When a checked `let`
expression carries a leading `forall`, its binders scope both local definitions
and the body in THIR and Core. Beta reduction retains the quantifier on the
whole `let`; its argument binding remains monomorphic rather than rebinding
the same type variable. Local bindings do not infer a qualified scheme or abstract unsolved dictionaries independently of
the enclosing declaration. This also prevents implicit polymorphic recursion
in a local recursive group.

The scheme records the kind of each quantified variable, read through the kind
owner, so an instantiation carries the declaration's own polymorphism rather than
reading it back from the solver table.

`bind_type_variable` is the inference-side rule `kinds.md` states. It runs the
occurs check, the skolem-escape check, the level adjustment, and then the kind
compatibility check, in that order, through the one kind solver in
`typecheck/kind.rs`. A variable's kind is recorded when the variable is created,
and `record_variable_kind` is the only writer of that table, so a fresh unknown, a
`forall` binder, a constructor parameter, and a quantified variable's fresh
instance all establish a kind the same way. A binding refused for a kind reason
records nothing and returns `false`, which is the same answer a refused occurs
check gives, so a fixed-point caller reads it correctly. A type whose kind the
checked environment does not supply is left alone, because the missing scheme is
the kind pass's diagnostic and inference must not reject the same module twice.

The three state owners are declared in `typecheck/state.rs`: `SemanticEnv`,
`InferState`, and `Scope`, with `Checker` owning all three. `InferState::snapshot`
and `restore` are the only way solver state is saved, and the operations that use
them are named for what they do rather than for their caller:
`speculate` discards a failed candidate's diagnostics and `speculate_reporting`
re-emits them. Both restore the complete solver and lexical scope on failure;
success retains their results. `without_diagnostics` keeps solved state while
dropping only the diagnostics it reported. Annotation bodies are checked once,
so the former discard-on-success annotation probe is no longer needed.
`with_scope`, `with_givens`, `with_given_chain`,
`with_skolem_scope`, and `in_nested_level` are the only ways a scope is entered
and left. Lexical scope restores locals and annotation variables through the
common operation. Extending or replacing given evidence preserves the existing
rigidity of every type variable: a dictionary assumption does not introduce a
forall binder. Caller-owned inference unknowns can still be determined by the
checked expression. Existing skolems and skolems introduced by the body remain
rigid. `rigid` lives in `InferState` rather than `Scope` because it is keyed by an
identity the solver allocates, so rollback must recycle rigidity with that
identity. The earlier temporary given-rigidity policy incorrectly rejected
qualified constructor fields; [given-scope acceptance](../../../implementation/frontend/given-scope.md)
records the native counterexample and the correction.

`normalize_row` reports an invalid row shape instead of reading it as a closed
row, and it carries the range of the operation that reached the shape because
`InferType` holds no ranges of its own. Finalization discharges `Constrained` into
dictionary arrows, which matches the boundary stated above.

Forall expression annotations retain the value checked at the written scheme.
Their adapter and the shared quantifier consumers preserve that complete value
in an administrative local binding before checking or instantiating a reference.
Monomorphic uses apply the actual dictionary obligations; rank-N uses preserve
the expected polymorphism. All paths use ordinary scope, scheme freshening and
constraint application, preserving nested expression, binder, cast and evidence
types rather than replacing only the expression root type. Empty rows have kind
`Row k` with a fresh element kind constrained by the
surrounding row or application; they do not force `k` to `Type`.
