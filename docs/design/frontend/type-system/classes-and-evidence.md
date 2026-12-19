# Classes, Constraints, and Evidence

**Feature:** F-02

**Status:** Draft

**Prerequisites:** [type inference](type-inference.md), [kinds](kinds.md), and PureScript classes and instances.

**Summary:** P5 checks multi-parameter classes, functional dependencies, superclasses, and instance declarations, then solves wanted constraints under PureScript's instance rules. Selected evidence becomes explicit in THIR; the backend later represents it as ordinary dictionary values.

## Scope

This document owns class and instance validation, constraint entailment, functional-dependency improvement, ambiguity checks, and evidence elaboration. [Primitives](prim.md) owns which `Prim.*` members exist, which of them the compiler solves, and what a rule returns; [backend dictionaries](../../backend/fp/type-classes-and-dictionaries.md) own runtime representation; [rows](rows-and-records.md) owns row structure and equations.

## Background

A constraint `C a b` requires a dictionary. A class can have several parameters, dependencies such as `a -> b`, methods, and superclasses. A given dictionary, a superclass projection, an eligible instance, or a compiler-supported primitive relation can discharge a wanted constraint. Instance chains have ordered alternatives; ordinary competing instances must remain coherent. Functional dependencies improve unknown types and affect ambiguity, rather than serving as runtime fields.

## Model

```text
Class = { id, kind_parameters, type_parameters, fundeps,
          superclasses, methods, covering_sets }
Instance = { id, class_id, head, context, chain_id, chain_position, source }
TypeTemplate = { binders: [BinderId], body: TypeExpr }   # over class parameters
Constraint = { class_id, arguments: [TypeExpr], source }
SuperclassConstraint = { class_id, template: TypeTemplate, field, span }
Evidence = Given(LocalId) | Superclass(Evidence, FieldId)
         | Instance(InstanceId, [Evidence])
         | Coercible(SourceType, TargetType) | Primitive(PrimitiveEvidence)
```

One constraint representation serves every position a constraint appears in: a wanted, an instance context, a class parameter's argument, and a superclass edge. A wanted and an instance context are already ordinary types under `InferType`; a superclass edge differs only in that its arguments are written over the subclass's parameters, so it is stored as a `TypeTemplate` with an explicit binder scope and instantiated through the same substitution as everything else. Storing a superclass argument as a parameter *name* is rejected: it cannot express `C (Array a)`, it makes dictionary construction and superclass search re-derive arguments by name lookup, and it gives the same constraint two representations.

An instance chain is a contiguous, ordered group of alternatives in its
declaring module. `chain_id` is unique within that module and local
`chain_position` is contiguous from zero. Export filtering may leave gaps in a
visible subset, so surviving branches retain their original positions and
identity. Ordinary instances are singleton groups. The class environment
records imported and local instances with stable identities and visibility.
Evidence terms are checked against the instantiated constraint they prove.
Primitive classes such as `Prim.Row.Cons`, `Prim.Row.Union`, and
`Prim.Row.Lacks` are solved by dedicated rules but present ordinary constraint
interfaces to inference. `Prim.Coerce.Coercible source target` is
compiler-owned: users cannot provide instances for it, and its evidence is a
checked proof of a representation relation rather than a runtime dictionary
selected by ordinary instance search.

Each compiler-owned primitive is selected by resolved class identity and dispatched according to its evidence class. Proof and relation rules run before direct given lookup; reporting behavior runs after it, so a scoped warning dictionary can take precedence and retained `Fail`/`Partial` constraints can propagate to their use site. [Primitives](prim.md) owns the per-member table and outcome contract; this document owns the shared search path, improvement, and evidence elaboration. A relation that declines continues through ordinary search, and one with no visible instance is reported as a missing instance rather than a coherence error.

Instance bodies contain dictionary members, not module value declarations. A
member's optional type signature must immediately precede its first equation;
the signature applies to that consecutive equation group. Consecutive equations
for one member form one definition, while a later separated group with the
same name is a duplicate declaration. A signature without its matching member
is an orphan type declaration. Member signatures are checked against the class
method after substituting the instance head. Variables introduced by the
instance context share the same type identities in method bodies and
annotations; a context-only variable is valid when the context's functional
dependencies determine it from the instance head. A constrained annotation
specializes to a monomorphic expected method type. Invisible binders are
instantiated, the body subsumes that specialized type, and the exposed
constraint is solved: by another instance, by a given from the instance
context, or by the instance being defined when its own context is empty. An
unsolved constraint is `NoInstanceFound`. A result that does not match the
specialized method type is `TypesDoNotUnify`.

## Design

Class bodies declare method signatures only; implementations belong in
instances. Source default implementations are not part of PureScript syntax.
A backend fixture placing a default closure in a dictionary does not add a
source-language feature.

Compiler-supported deriving is its own topic, [deriving](deriving.md). This
document owns only what every derivation consumes: the class environment, the
instance solver, and evidence elaboration. A derived instance is an ordinary
instance whose members happen to be generated, so it is checked and its evidence
selected by the same path as a written instance; the deriving registry is
selected by resolved class identity, including the declaring module, rather than
by a name at the use site.

`Coercible` consults the role vector in the checked kind environment. Equal
types are reflexive. Matching constructors decompose arguments by role: nominal
arguments must be equal, representational arguments require recursive evidence,
and phantom arguments require none. A newtype may be unwrapped only when its
constructor is visible in the current module; nested visible newtypes may be
unwrapped recursively. Foreign data is nominal unless an explicit trusted role
signature says otherwise. Given `Coercible a b` constraints may justify the
same relation in either direction. User instance declarations for the compiler
class are rejected.

`Coercible` owns the representational relation and nothing else. The kinds of its
two arguments are read from the checked kind environment and compared through the
shared kind solver, which is also what maintains the kind of every inference
variable the proof mentions; a coercion never gets its own reading of what `Row`,
`Record`, or an application's kind is, because that would let the same boundary be
kind-correct in a coercion and kind-incorrect in the binding that produced it.

The source value `Safe.Coerce.coerce` elaborates to a typed coercion expression
carrying `Coercible` evidence and explicit source/target types. THIR verifies
that the proof class and its boundary match the value and result. Core records
that boundary as `RepresentationCast`; P8 must implement it with the existing
typed representation-conversion protocol. The proof authorizes a type-level
relation, not a raw Wasm cast: array elements, functions, records, and ADT
payloads follow their established conversion plans, and unsupported conversion
shapes fail lowering.

Compiler-supported library class interfaces have one declared registration in
`psrs-hir`'s compiler-interface catalog. Resolution links the canonical export
to its normal source declaration identity; qualification, aliases, and
re-exports retain that identity. This is an explicit language/library interface
binding, not recognition by class shape. P5 validates the parameter kinds and
elaborated dictionary contract before enabling synthesis. The solver dispatches
on that recorded identity and never on a function name or the spelling of a
literal. A synthesized runtime dictionary retains its checked ordinary terms as
`DictionaryValue` evidence until Core lowers them. THIR checks those terms and
their dictionary type; it trusts the frontend's registered class rule for the
semantic authorization, as it trusts ordinary instance selection.

Type-level `Symbol` values use the same Unicode scalar sequence as source
strings ([DEC-16](../../../decision/DEC-16-scalar-strings-and-utf8-storage.md)).
`IsSymbol` evidence and `Reflectable` preserve or produce that sequence.
`SymbolCompare` orders by Unicode scalar value, and `SymbolAppend` concatenates
scalar sequences. There is no lone-surrogate `Symbol`: an unpaired surrogate
literal is rejected before solving. `SymbolCons` splits or builds one scalar
head and a scalar tail. These solver rules do not change value-level string
storage.

Check class parameter kinds, dependency indices, superclass cycles, method signatures, instance heads and contexts, and coherence conditions before solving uses. Build a searchable instance environment respecting module visibility and the official orphan and instance-chain rules. Compiler-owned primitive evidence has an evidence-defined place in the search order: proof and relation rules run before direct given lookup; report rules run after it so a warning or unsolved report constraint can propagate through the enclosing declaration. For ordinary class constraints, search givens first, then superclass paths and candidate instances. Matching a given compares all resolved wanted arguments with the given's arguments without choosing values for unknowns. Instantiated superclass arguments follow the same equality rule. Functional dependencies may improve unknowns separately, using the declared dependency relation. Apply functional dependencies to improve unknowns using only the selected branch in each chain; repeat until stable. Compare every class argument in an instance head. Functional dependencies contribute the transitive closure of already matched positions, while arguments outside that closure can still prove a candidate apart. Within each visible chain, continue only when a branch is provably apart. A matching branch commits before its context is solved. An unknown non-final branch blocks later alternatives in that chain; unknown singleton and final branches are ignored. Unknown branches do not create an overlap with one definite match from an unrelated chain. Failure to solve a selected context does not fall through. Unrelated ordinary candidates must remain coherent; overlapping or unresolved obligations receive source-oriented diagnostics. Memoize and bound search to prevent cycles.

A qualified expected type introduces dictionary assumptions over existing type
variables. It does not quantify those variables or make them rigid. For example,
checking `Proxy Int` as a `C a => Proxy a` constructor field may determine the
caller's unknown `a` as Int. An `a` introduced by an enclosing forall remains
rigid because its binder owns that fact. Ordinary unification can determine a
caller unknown from the expression; given lookup still compares resolved
arguments without choosing unknowns. Both dictionary entry points use this
contract, and leaving an evidence scope preserves skolems created by its body.

Row arguments use semantic row equality through the shared row normalizer,
including field permutation and solved tails. Given lookup remains read-only;
it never selects a value for an unknown argument. Functional-dependency
improvement may refine a flexible wanted row against a known given source,
including extending its tail with fields present in the source. It preserves
rigid source variables, and an abstract source tail does not guarantee a missing
field. Superclass contexts use the same improvement when recursively solved.

The common instance recorder rejects a class-argument count mismatch with
`ClassInstanceArityMismatch` before deriving or member inference. Derived
known-class rules separately diagnose a supported rule's own arity contract
with `InvalidDerivedInstance`. THIR compares instance context dictionaries
with semantic type equality, including alpha-equivalent method quantifiers;
Core lowering consumes that verified result rather than comparing arena IDs.

An ordinary empty instance with a direct constraint on the canonical
`Prim.TypeError.Fail` class has an unreachable dictionary body. It may omit all
methods and superclass implementations; its full dictionary type, instance
head, context kinds and ordinary context parameters are still checked and
retained. P5 expresses the body as a typed nonreturning computation and wraps
it in the usual dictionary lambdas, preserving instance-head quantification.
This exemption does not apply to partial nonempty bodies, another class with
the same spelling, indirect superclass paths to `Fail`, or other report-only
primitives. Given evidence can propagate the constraint, but a closed use still
reports the custom `NoInstanceFound` error. No empty successful-looking record,
fabricated method value or general `Prim.undefined` runtime representation is
introduced. See the [unreachable-instance evidence](../../../implementation/frontend/unreachable-instance-dictionaries.md).

Elaboration turns a constrained binding into explicit evidence parameters and inserts evidence at overloaded uses. A method selection projects from its dictionary; a superclass selection follows a dictionary field. The frontend proves and records the selected path. Backend optimization may specialize dictionaries but cannot change which instance was selected. Which constraints become parameters is decided by generalization, not here: a declaration's scheme carries the constraints inference retained, and elaboration realizes exactly those as dictionary parameters, so a signature and an inferred scheme produce the same evidence shape.

A superclass edge is instantiated, never re-derived. Dictionary construction and superclass search substitute the subclass's arguments into the edge's template; construction checks the field type, while lookup compares the instantiated arguments against the wanted constraint, so an edge written over an arbitrary type such as `C (Array a)` needs no separate rule. The dictionary field that stores a superclass dictionary is chosen from the edge's position, so the evidence and the field agree by construction.

Rejected alternatives: a global ban on overlapping heads would reject valid instance-chain programs; choosing the first ordinary candidate is incoherent; postponing instance choice to runtime changes PureScript semantics; and representing a superclass edge as a permutation of parameter names would leave a constraint with two forms that only one of them can express.

## Algorithms

For a declaration's wanted list, first improve functional dependencies and
reach a fixed point of successful searches. A solution can determine an
argument of an earlier obligation, so source order cannot decide whether that
earlier obligation is missing or generalizable. Search trials that do not
succeed restore the complete solver state. Successful trials retain their
evidence and append any residual obligations to the same worklist. Only after
this pass stops making progress does the ordinary final search apply the
declaration's `Retain` or `RequireSolved` policy to unresolved entries.

```text
solve(wanted, givens, instances):
    normalize wanted; improve unknowns using class fundeps and givens
    if wanted has primitive Proof or Relation evidence: apply its checked rule
    if every resolved wanted argument equals the corresponding given argument:
        return Given
    if wanted has primitive ReportingDictionary or ReportOnly evidence:
        apply its report behavior under the Retain/RequireSolved policy
    if a superclass path from a given proves wanted: return Superclass
    collect visible candidate instances and chains
    for each chain in stable module and chain order:
        continue after a branch only when its head is Apart from wanted
        stop at Match and commit to that branch
        stop at Unknown; block later branches only when this is non-final
    select the unique definite match even if another chain is unresolved
    diagnose multiple definite unrelated matches under coherence rules
    if no definite match exists, report no instance with chain ambiguity hints
    freshen the selected instance variables and unify every head position
    recursively solve the selected branch context with cycle and work limits
    do not try another branch if context solving fails
    return Instance(candidate, context_evidence)
```

Every recursive instance-context obligation enters the same functional-dependency
improvement step before given lookup and head selection. The outer wanted-list
fixed point cannot cover context obligations created later by instance selection.
Improvement uses the obligation's captured givens, including superclass closure;
exact given lookup does not independently unify unknown arguments.

Head comparison distinguishes `Match`, `Apart`, and `Unknown`. Repeated head
variables compare all wanted types they capture after dependency coverage is
known. A structural occurs conflict such as `a` against `Array a` is Apart;
distinct unresolved variables remain Unknown. Functional dependencies compute
the transitive closure of matched positions, so a branch can improve
determined positions only when its determining positions identify that branch.

Generalization retains the constraints a declaration could not discharge; see [type inference](type-inference.md) for the solve, retain, ambiguity, generalize, and abstract sequence. Check that every remaining variable is determined by the result type and dependencies; otherwise report ambiguity. Keep constraint origins through improvement and search.

## Code map

The frontend design is organized around these contracts:

- `ClassEnv` owns checked class parameters, superclass edges as `TypeTemplate`s, methods, and functional dependencies. `InstanceEnv` owns visible instance identities, module visibility, and ordered chain membership.
- `instantiate_template(&TypeTemplate, &[InferType]) -> Vec<InferType>` substitutes a subclass's arguments into a superclass edge through the shared substitution; superclass search and dictionary construction both call it instead of matching parameter names.
- `match_instance_head(head, wanted, fundeps) -> Match | Apart | Unknown`
  compares all class arguments, applies transitive fundep coverage, and checks
  repeated-variable substitutions. `select_instance_groups(wanted)` processes
  each ordered chain independently and returns definite candidates plus any
  ambiguity hints for the no-match diagnostic.
- `improve_constraints(wanted, givens, selected_instances)` reaches a fixed
  point without using a later fallback or assigning rigid variables.
  `solve_constraint(wanted, givens, InstanceEnv) -> Evidence | Diagnostic`
  commits the selected branch, freshens and unifies its complete head, then
  solves its context without fallback. A candidate match runs under the shared
  `speculate` operation, so a failed candidate leaves no substitution, level,
  kind, or diagnostic behind.
- `primitive_relation(class_id) -> Option<PrimitiveRule>` is the dispatch table
  [primitives](prim.md) owns; this document's solver calls it by class identity
  before givens and instances, and re-queues whatever obligations a rule defers.
- `validate_coherence(InstanceEnv)` checks visible ordinary instances and
  chain boundaries. `elaborate_evidence(Constraint, Evidence) -> TypedCore`
  emits checked dictionary parameters, applications, and superclass
  projections; the Typed Core verifier checks the evidence boundary.
- `solve_coercible(source, target, CheckedKindEnv, Visibility) -> CoercibleProof`
  is the rule [primitives](prim.md) specifies for `Coercible`; it never consults
  user instances and reads argument kinds through the shared kind solver.
  `coerce(value, proof) -> TypedExpr` records source and target types in the checked
  expression; its evidence remains explicit until Core lowers the proof to a
  `RepresentationCast` boundary.

AST lowering assigns module-local chain identity and source position; name
resolution carries those fields into HIR, whose verifier enforces contiguous
ordered branches and stable class identity. These are implementation
responsibilities for the contracts above, not additional semantic owners.

## Invariants and verification

Every selected evidence term proves exactly its checked constraint; ordinary instance lookup is coherent; chain order and visibility are respected; an unknown non-final branch blocks only its own chain; a unique definite match is not turned into an overlap by an unresolved chain; context failure cannot change a selected branch; improvement never assigns a rigid variable; and search terminates or reports a bounded cycle. A superclass edge is a template over the subclass's parameters, so dictionary construction and superclass search instantiate it through the shared substitution and two spellings of the same constraint cannot disagree. Each compiler-owned class identity reaches exactly one solver. A `Coercible` proof is generated only from a checked role, equality, given, or visible newtype decomposition; it cannot be forged by an instance, and THIR rejects a mismatched evidence boundary. Verify superclass paths, superclass edges over constructed arguments, recursive contexts, fundep closure and independent-argument apartness, repeated-variable occurs checks, ambiguity, inferred qualified schemes without a signature, instance chains, overlap errors, and primitive constraints against official `purs` accept/reject cases; [primitives](prim.md) owns the primitive combinations.

## Worked example

For `class Convert a b | a -> b`, a wanted `Convert Int x` can improve `x` from the matching instance head. If `convert :: forall a b. Convert a b => a -> b`, a use at `Int` receives the selected dictionary as an explicit argument. A superclass method instead receives a projection from an available subclass dictionary. For `newtype Age = Age Int`, `coerce :: Age -> Int` is accepted while its constructor is visible; the resulting checked representation boundary reaches the backend conversion planner.

For `class Pretty a where pretty :: a -> String` and `class Pretty a => Show a`, a wanted `Show (Array Int)` instantiates the edge template over the subclass argument and then unifies the result with the wanted, so the superclass path is found without matching parameter names. For `f x = pretty x` with no signature, the wanted `Pretty ?a` is retained, `?a` is generalized at kind `Type`, and `f` becomes `forall a. Pretty a => a -> String`.

## Boundaries and interfaces

Exported instances carry the producer's closed, checked head and context,
including shared lexical binders and kinds, through the semantic interface
owned by [type inference](type-inference.md#boundaries-and-interfaces).
The resolver owns visibility; the driver supplies interfaces only from
successful producers. The class environment opens that evidence without
re-elaborating the source head. Instance matching and context search continue
through their common per-use instantiation path.

P5 consumes resolved class and instance declarations plus the checked kind-and-role environment. It emits THIR dictionary evidence or a `Coercible` proof boundary. [Core lowering](../semantics/core-lowering.md) makes dictionary evidence operational and preserves coercion source/target types; the backend receives only verified values and proof-authorized conversions. [Polymorphism and erasure](../../backend/fp/polymorphism-and-erasure.md) owns the concrete adaptation plan.

Evidence verification in the checked IR has a stated boundary, following [type inference](type-inference.md). THIR checks that a `Given` names a dictionary parameter in scope, that a `Superclass` node's field exists in its parent's dictionary record with the evidence's own type, that an `Instance` node's constructor type supplies exactly the context dictionaries it claims, and that a `Coercible` node proves the compiler's class with the empty dictionary type at the boundary its expression records. Three guarantees are trusted from P5: that the selected instance was coherent under the chain and fundep rules, that the class identity a deriving rule selected is the one the declaration owner gives it, and that a `Coercible` proof follows from roles and newtype visibility. Those depend on the solver's search and the checked environment, which THIR does not carry; a guarantee that must be verified rather than trusted needs the corresponding metadata retained in the IR.

## Open questions and future work

Track the official compiler's exact orphan, instance-chain apartness, and primitive-class rules as executable compatibility cases. The current source subset covers role-aware higher-kinded given rewriting, checked kind compatibility, and canonical open-row alignment. Class method `forall` signatures, quantified method parameters, and method-local constraints are checked with independent instantiation and scoped dictionary evidence; their verification is tracked in the [rank-N acceptance record](../../../implementation/frontend/rank-n.md). Class-specific deriving rules are owned by [deriving](deriving.md). The function-based `Contravariant` case still reaches a backend closure-capture limit, and open-row runtime conversion remains outside the current CC layout. Implementation coverage belongs in [D-04](../../D-04-suite-roadmap.md) and the [roles and coercions acceptance record](../../../implementation/frontend/roles-and-coercions.md).

## References

- [PureScript entailment](https://github.com/purescript/purescript/blob/master/src/Language/PureScript/TypeChecker/Entailment.hs), [class desugaring](https://github.com/purescript/purescript/blob/master/src/Language/PureScript/Sugar/TypeClasses.hs), and [class environment](https://github.com/purescript/purescript/blob/master/src/Language/PureScript/Environment.hs).
- [PureScript `Coercible` entailment](https://github.com/purescript/purescript/blob/master/src/Language/PureScript/TypeChecker/Entailment/Coercible.hs) and [safe-coerce source API](https://github.com/purescript/purescript-safe-coerce).
- [Backend dictionaries](../../backend/fp/type-classes-and-dictionaries.md).

## Implementation notes

The current bounded coercion solver is a dedicated checker helper, while the
design target exposes it as a separate `solve_coercible` service. Implemented
source cases cover higher-kinded application-head rewrites, kind compatibility,
role-aware canonical-given interactions, and aligned open rows; open-row values
still lack a runtime layout. Class-method local constraints and quantified
parameters are covered under FE-18; class-specific deriving rules and their
coverage are owned by [deriving](deriving.md).

The primitive rule table now covers all twelve row, row-list, symbol, and integer
relations as well as the `Coercible` proof. `Prim.TypeError.Warn` reports through
the typecheck warning result while returning its empty dictionary; an in-scope
warning dictionary still takes precedence so the constraint can propagate to its
consumer. `Prim.TypeError.Fail` reports a custom error for a well-formed `Doc`,
while malformed `Doc` falls back to `NoInstanceFound`. `Prim.Partial` remains
incomplete: this HIR has no producer for the exhaustiveness metadata in its
constraint, so a direct unresolved `Partial` still receives the generic
`NoInstanceFound` diagnostic. The five `Coercible` mismatches also remain open:
proof evidence has no dictionary arguments for the framework's relation-decision
check, so the proof needs its own verified answer contract. See [primitives](prim.md)
for the dispatch and outcome contract and [D-04](../../D-04-suite-roadmap.md) for
measured coverage.

The orphan rule from `TypeChecker.typeCheckAll` is implemented at the common
instance recorder: after an instance head is synthesized — synonym resolution
included — the declaring module is non-orphan exactly when it declares the
class, or when every covering set of the class parameters contains a covered
argument whose leftmost spine-head type constructor it declares. An orphan
instance reports `OrphanInstance` at that boundary and is not recorded, which
reproduces the official throw order: an orphan can neither join the overlap
check nor start its own derivation. The covering sets are the official
inclusion-minimal `typeClassCoveringSets`, computed once at
`classes/fundeps/covering.rs` by the `computeCoveringSets` frontier search and
read by the overlap check, the orphan check, and the determined-head rule; an
enumeration that also kept covering supersets would be order-dependent and
cannot replace it. All seven `OrphanInstance` corpus
cases agree on the M5 board (measured 2026-10-18 with the annotations oracle).
The `DuplicateTypeClass` code is owned by name resolution, not by the class
environment: a class declaration whose name already belongs to a class in the
same module is `DuplicateTypeClass`, while every other same-name declaration
collision is `DeclConflict`. Instance-chain apartness beyond the recorder is
still tracked as future work above.

The parts that *are* reached now include what the previous revision of this note
listed as missing. A declaration's scheme carries the constraints inference
retained, so a signatureless declaration infers a qualified type —
`f x = method x` for `class C a where method :: a -> a` infers
`forall a. C a => a -> a`, matching `purs`, and one dictionary parameter per
retained constraint wraps the declaration. An unsolvable constraint is still
`NoInstance`, and a residual constraint in a *recursive* binding group is reported
rather than generalized, matching official's `CannotGeneralizeRecursiveFunction`.
A superclass edge is a `TypeTemplate` over the subclass's parameters and is
instantiated through the shared substitution. The source and Wasmtime regression
`a_superclass_edge_over_a_constructed_argument_runs_when_wasmtime_is_available`
checks `class (Gamma (Array a)) <= Epsilon a`: an `Epsilon Int` dictionary
contains `Gamma (Array Int)`, and `use` obtains that superclass dictionary from
the edge. This is a constructed argument that parameter-name matching could not
represent.
The coercion rule is dispatched through the shared primitive table by class
identity rather than by a comparison at the call site.

The instance recorder applies one determined-instance-head rule to every local
instance, after synonyms expand and after a head-shape derivation resolves its
trailing wildcard: each elaborated head argument must be a type variable, a
type-level literal, a type constructor, or a constructor or function
application over those, and a row argument is legal only where the class's
functional dependencies fully determine its position. The fully determined
positions are official `typeClassDeterminedArguments`: the arguments standing
in no inclusion-minimal covering set, derived from the shared
`computeCoveringSets` result at `classes/fundeps/covering.rs`, so a
parameter determined only by an argument it itself determines is not determined
and official record helpers that place a closed record in a determined
parameter keep compiling. Every trigger — a wildcard (`TypeWildcards3.purs`),
a free unification variable beneath a synonym (`TypeSynonyms7.purs`), a
derived record head (`3510.purs`, `InvalidDerivedInstance2.purs`), and an
argument no fundep determines (`RowInInstanceNotDetermined0/1/2.purs`) — is
`InvalidInstanceHead`, raised in the recorder before the instance is recorded,
so no overlap or deriving diagnostic follows it. The wildcard-in-context path
keeps its own narrower check with the same code, because a context stays
solvable where the head is not.

Superclass cycles raise `CycleInTypeClassDeclaration` at the class declaration
that reintroduces an ancestor; the reachability check is unchanged and clearing
the edges keeps dictionary construction from recursing while diagnostics
finish. An instance search that exhausts its depth bound reports
`PossiblyInfiniteInstance` at the constraint that would be solved again — the
official `Entailment` work bound — instead of failing silently into an
enclosing `NoInstanceFound`, and the code joins the constraint-failure codes so
no enclosing boundary reports the obligation a second time.

Selected instance contexts retain stable wanted IDs in the shared worklist, so
solving or generalizing a residual updates the evidence the instance constructor
uses. A missing referenced wanted is an invalid-HIR error. Primitive deferrals
share the outer retention policy and a bounded re-entry chain; reported or
stalled obligations are not silently restarted with a fresh budget. THIR scheme
matching compares row fields by label and duplicate occurrence, preserving full
residual row bindings across repeated quantified uses.
