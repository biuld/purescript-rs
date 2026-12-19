# Kinds and Type Constructors

**Feature:** F-02

**Status:** Draft

**Prerequisites:** [modules and resolution](../semantics/modules-and-resolution.md), [frontend boundaries](../00-ir-boundaries.md), and PureScript kind polymorphism.

**Summary:** P5 checks kind-correct type, class, data, newtype, and synonym declarations before term checking. Its checked constructor environment also carries representation roles used by the class solver for `Coercible`. The design follows PureScript's shared type-and-kind language, including polymorphic kinds, type-level `Symbol` and `Int`, and rows. Because kinds are types, one denotation, one primitive kind table, and one kind solver own every kind in the compiler: declaration annotations, instance heads, expression-level type applications, and the kind of every type unknown all resolve through them. The checked environment those operations produce is program-level, and an imported declaration's kind is the one its declaring module checked.

## Scope

This document owns kind inference, kind signatures, constructor and synonym legality, and type roles. It also owns the only denotation of a type expression read as a kind, the only primitive constructor kind table, the only kind unifier, the kind recorded for every type unknown, and the checked program-wide kind environment that kind inference and role inference produce together. [Type inference](type-inference.md) owns term checking and consumes those operations; [rows](rows-and-records.md) owns row equations; [classes](classes-and-evidence.md) owns constraint evidence; [primitives](prim.md) owns the `Prim.*` members and their rules, whose kinds are checked here from the registry exactly as a source declaration's are.

Kind inference orders declaration groups over the complete program dependency graph. Imported declarations whose definitions are in that program must finish inference before a later group instantiates them; module input order cannot change the published kind or suppress a superclass kind conflict. Already checked imports outside the program retain their supplied schemes.

A feature module may not keep a private kind table, a private translation from types to kinds, or a private kind compatibility test. Whether a type operation checks kinds must not depend on which module the caller entered through; the kind of a type is one fact with one owner.

## Background

PureScript kinds are types: `Type`, `Constraint`, `Symbol`, `Row Type`, and higher-kinded arrows are written in the same type language. Primitive constructors include `Row`, `Record`, `Function`, and `Array`; the primitive modules also provide `RowList` and type-level `Int` operations. A polymorphic constructor may quantify a kind variable, which the compiler instantiates from its use. purs 0.15.16 has no source form that applies a kind argument to a type constructor; a quantified kind argument is always supplied implicitly, and the kind checker synthesizes `KindApp` to record it. The forms that do name a kind explicitly are `forall @a b . t` and the kind ascription `t :: k`. `Symbol` is the kind of type-level strings, while type-level integer literals have kind `Int`. Kind inference therefore needs quantification and subsumption, beyond first-order HM kind unification.

## Model

```text
TypeExpr = Constructor | Variable | Application
         | ForAll | Constrained | RowEmpty | RowExtend | TypeLevelString
         | TypeLevelInt | KindAnnotation | Skolem | Wildcard

Kind = Builtin(BuiltinType) | Named(TypeId)    # a constructor read as a kind
     | App(Kind, Kind) | Function(Kind, Kind) | Variable(KindVarId)
     | KindApplication(Kind, Kind)
     | ForAll { variable, visible, kind: Kind, body: Kind }
     | Constrained { constraints: [KindConstraint], body: Kind }
     | SymbolLiteral(String) | IntegerLiteral(IntegerLiteral)
     | RowEmpty | RowExtend { label, field: Kind, tail: Kind }
KindScheme = { variables, kind, binders: [KindBinder] }
KindBinder = { variable, kind }
KindConstraint = { class_id: TypeId, arguments: [Kind], span }
KindedType = { ty: Kind, kind: Kind }
CheckedKindEnv = { kind_schemes: TypeId -> KindScheme, roles: TypeId -> [Role],
                   declaring_module: TypeId -> ModuleId,
                   synonym_templates: TypeId -> { parameters, body } }
KindDiagnostic = { code, span, message, origin: ModuleId }
CheckedTypeConstructor = { id, kind_scheme, arity, roles, origin }
```

An arrow is application of the function kind constructor. `Row k` admits entries of kind `k`; `Record` consumes `Row Type` and produces `Type`. Class constraints have kind `Constraint`. Kind unknowns and skolems remain private to P5. A declared synonym is a saturated, acyclic abbreviation, never a nominal constructor. Roles of data/newtype parameters constrain representational coercion; they do not change ordinary type equality.

Kinds are types, so a kind is a `TypeExpr` read in a kind position and the two grammars cannot drift apart. Official PureScript resolves a kind the same way: `elaborateKind` looks a constructor up and returns the constructor itself. There is therefore no dedicated kind constant: `Builtin(Type)`, `Builtin(Constraint)`, and `Builtin(Symbol)` are the primitive kinds, `Builtin(Int)` is the kind of a type-level integer, and `Builtin(Row)` is the row kind constructor. One table gives every primitive constructor its kind.

```text
Type | Constraint | Symbol                     :: Type
Row                                          :: Type -> Type
Record                                       :: Row Type -> Type
Function                                     :: Type -> Type -> Type
Array                                        :: Type -> Type
Int | Number | Boolean | String | Char | Unit :: Type
```

The denotation then has no special case at all: a primitive constructor denotes itself, a user declaration denotes its resolved identity, and application, function, `forall`, and type-level literals follow the same spine. `Row k` is `App(Builtin(Row), k)`, a type-level string literal has kind `Builtin(Symbol)`, and a type-level integer literal has kind `Builtin(Int)`. A private head or a reserved constant for one primitive is rejected, because it makes the same kind expression denote two different things depending on which module reads it, and the two readings do not unify.

Roles are ordered from most restrictive to most permissive: `Nominal < Representational < Phantom`. At a nominal parameter, coercion requires type equality; at a representational parameter, it requires a recursive `Coercible` proof; at a phantom parameter, the argument is irrelevant. A role annotation may make an inferred role more restrictive, never more permissive. Role metadata is keyed by resolved type identity in the checked kind environment, including imported declarations.

## Design

The semantic vocabulary represents argument values and their sorts with the
same type language. `KindApplication` consumes a quantified kind binder and is
distinct from ordinary type application. Its argument remains a semantic term,
including exact literals, quantified and constrained types. A parameter's sort
checks the argument; the argument's value substitutes into the dependent result.
An implicit argument survives in the applied term even when the result kind
does not mention that binder. Instantiation returns those arguments so that
generalization and checked interfaces can retain their identities.

`KindedType` carries a term and its inferred or elaborated kind; the pair is not
a certificate that source checking succeeded. The common typed-equation
operation checks the supplied kind and value equations in one graph and rolls
both back on failure. Its error retains whether the kind or value equation
failed, so consumers do not misclassify a value failure as a source kind error.
Argument application likewise rolls back failed sort equations, and malformed
non-quantified heads are errors. The producer still owns input sorting, source
scope formation, generalization and the decision to
instantiate rather than perform directional subsumption. All variable ids in
one operation belong to that solver; imported schemes use the joint closure
before participating. The solver records producer-supplied variable sorts and
transports them through freshening and interface closure. The raw pair-equation
helper trusts input sorting and does not validate every resulting binding
against that registry. It remains an equation primitive.

The separate `validate_kinded` operation checks an alias-free resolved semantic
term, its claimed kind, reachable metadata and every live binding in the current
solver graph. `unify_checked_kinded` checks both inputs before solving the kind
and value equations, then checks resulting bindings. Checked argument application
and instantiation retain and validate synthesized arguments, including unused
ones. These operations roll back the complete solver state on failure. They
check the current state; they do not certify subsequent unchecked mutations or
unrelated unbound cells. Missing explicit kind applications are malformed input,
not invitations to synthesize missing evidence. Constraint kind arguments remain
distinct from ordinary arguments and participate in all shared operations.

Constructor schemas are imported through lexical closure and checked for sort
correctness. Missing or malformed context metadata retains its cause as
`InvalidContext`, without an official source error code. Resolved declaration
identity and class entailment remain producer obligations. Source scope formation,
directional subsumption, generalization and checked-interface publication still
need their own contracts. The declaration-kind producer now checks provisional
normalized kind terms through the same semantic rules before generalization.
This source context synthesizes and retains implicit arguments: local heads
share live solver cells, while imported heads use lexical closure. The checked
input context still requires explicit arguments. Original source checking
retains the separate obligation to reject ill-sorted arguments erased by synonym
expansion. Term inference does not yet produce the full semantic input this
checker requires; declaration-level integration does not establish KN-09.

Quantified equality follows the existing alpha-equivalence contract. The
name-sensitive native observations and their compatibility boundary are recorded
in [DEC-28](../../../decision/DEC-28-alpha-equivalent-quantified-kinds.md).

Every binding entry point poses an equation through the same substitution
owner. Direct binding cannot overwrite an existing solution, solve a rigid
variable, or hide a cycle behind an alias. The solver checks allocated, live
free identities. Binding an older cell promotes flexible dependencies and their
recorded kinds together; a younger rigid dependency rejects the equation.
Promotion changes are planned before any state is written.

Scope entry creates a unique nested lifetime and a complete checkpoint. Scope
exit resolves explicit exports and promotes their flexible dependencies to the
parent. A free local rigid cannot be exported; a binder enclosed in a semantic
`ForAll` remains lexical. Failed exit and aborted scopes restore substitution,
sorts, rigidity, levels, lifetimes and allocation counters. Expired identities
are invalid even inside a later sibling scope at the same depth. The producer
keeps checkpoints in their originating solver, discards child checkpoints
after rollback, and enters/exits scopes at semantic abstraction boundaries.
The solver checks nesting and lifetime within that namespace; raw template
closing and freshening are not certificates of checked scope formation.

Quantified equation comparison alpha-renames both lexical bodies to one fresh
local rigid, after checking binder sorts. The entire comparison rolls back on
failure. It never reads a lexical binder as an equal-numbered solver cell.
Quantified denotation exports the complete `ForAll`, so its bound identities
remain abstracted. A scratch signature check retains newly allocated identity,
sort, rigidity and lifetime facts together when it rolls back old-cell equations.
These are common equation and lifetime operations; source declaration
generalization and directional subsumption still require their own semantic
evidence before checked publication.

Leading `forall` binders in standalone data, newtype and type synonym kind
signatures scope over that declaration's definition, with the sorts recorded
by the signature checker. Definition parameters shadow those names. Nested
quantifiers stay local to their kind expression, and standalone class kind
binders do not introduce source variables into member signatures. A binder
never escapes into a sibling declaration. The source reference check and the
definition kind check use the same declaration-scope rule; retaining a name
without its checked binder identity and sort is insufficient.

The source type context records both a bound type value and its kind. Inferring
the kind of a variable reads the second component; denoting that variable in a
kind annotation reads the first. For `forall (k :: Type) (a :: k)`, `k` is a
rigid value of kind Type, and `a` has kind that value, not Type. A later use
cannot solve `k` to Type merely because an arrow or a monomorphic constructor
requires it. Every annotation uses the same scoped identities, including
nested quantifiers and ascriptions. Source checking restores the outer context
on leaving a quantifier. Declaration parameter annotations are checked in the
outer signature scope before the visible parameters are bound for the body.
The source checker implements this paired context; retaining its semantic
applications through term checking remains an integration obligation.

Every nested quantified binder retains its sort, including when its body does
not mention the binder. The sort is outside the binder's own lexical scope and
may mention earlier binders. Resolution, substitution, occurrence checks,
free-variable collection and checked interface closing preserve both that
scope and the dependent identities. Equality compares binder sorts before
comparing bodies under the same bound identity. An absent source annotation
introduces an inference sort; it does not prescribe Type.

Kind denotation preserves values as well as constructor identities. A string
literal inside `K "foo"` is the symbol value `"foo"`, whose sort is `Symbol`;
it is not the `Symbol` constructor. Mathematical integer literals likewise
retain their exact values, independently of the runtime `Int` range. Distinct
literal arguments make distinct kind applications. The common kind solver,
substitution and quantified-scope operations must preserve these identities.

Transparent synonyms in kind positions use the same capture-avoiding expansion
as type positions, with the program's resolved declaration environment. This
applies to declaration parameters and results, quantified binder annotations,
explicit ascriptions and imported aliases. Normalization does not discharge
source checking: the producer retains the written arguments and checks their
sorts even when substitution discards them. Only surviving synonym applications
owe saturation after substitution. Expansion or malformed-input failures are
diagnostics, never successful default kinds. A failed quantified denotation
restores its enclosing lexical bindings; allocated identities remain fresh.

Implicit kind applications also carry type identity. The source CST has no
kind-application syntax node, but semantic elaboration must retain each use's
implicit arguments through polymorphic instantiation, equality and instance
comparison. A type variable used at two independently instantiated kinds is
not automatically the same applied type. Erasure is valid only after these
obligations have been checked; a substitution over result kinds alone does not
replace the evidence. The current missing per-use applications are an explicit
implementation gap recorded in [kind normal forms](../../../implementation/frontend/kind-normal-forms.md).

Record shorthand and an explicit `Record row` application use the same
primitive kind contract. Infer the row's shared field kind and tail once, then
check that row as an argument to `Record :: Row Type -> Type`. An ordinary
record field therefore has kind `Type`, while a bare row may have kind
`Row Symbol` or another `Row k`. A synonym such as
`type Template col = { bio :: col String }` constrains `col` to `Type -> Type`;
it cannot acquire a polymorphic field-result kind from the shorthand path.

Register primitive kinds and declaration heads before checking bodies. Resolve kind signatures, infer missing parameter kinds, instantiate polymorphic kinds at uses, and skolemize expected `forall` kinds when checking annotations. Ordinary type application consumes an arrow kind, while quantified kind arguments are instantiated implicitly from use, because no source form applies a kind argument to a type constructor. `forall @a b .` supplies a binder's kind explicitly and `t :: k` ascribes one; both are ordinary source forms rather than kind application. Check class heads against `Constraint`, value types against `Type`, row entries against their row parameter, and type-level literals against `Symbol` or `Int`.

A declaration's kind scheme quantifies the kind unknowns its own definition leaves undetermined and keeps the kinds that definition determines. `data Tree m = Tree (m Tree)` determines `m`'s kind through its own field, so generalizing `m` instead of inferring it loses the occurs check that rejects the declaration. Quantification must also be well scoped: an implicitly generalized kind variable that mentions a type variable requires that type variable to be quantified explicitly, which is the official `QuantificationCheckFailureInKind` case. A kind unknown that remains inside a constructor field or a synonym body is not generalized there. Official `checkTypeQuantification` reports `QuantificationCheckFailureInType` when a `forall`, a kind application, or a constrained type still contains one. An unknown that occurs in the declaration's own kind is the variable that declaration quantifies, so it is not one of those leftovers: `type Natural f g = forall a. f a -> g a` has kind `forall k. (k -> Type) -> (k -> Type) -> Type`. Inferred parameter kinds are shared inside one binding group and instantiated at a use in another group, so a field cannot solve a different declaration's parameter, and a monomorphic group can still determine its own.

Kind checking runs once per program and produces one environment. `check_program` registers the primitive table and every declaration head, checks synonyms and cycles, infers and generalizes declaration kinds, infers roles to a fixed point, and returns the environment together with its diagnostics. Each diagnostic records the module that declares the offending type, so a conflict in module A is reported against A's source even though B's use exposed it. A per-module kind check consumes the imported schemes from that environment and re-checks only the module's own declarations, annotations, and instance heads; it never re-derives an imported declaration's kind.

Absence of kind metadata is an error, not freedom. A referenced declaration with no checked scheme means the program is not closed over its type declarations, and official PureScript reports the same way: `elaborateKind` raises `UnknownName` for a constructor it cannot resolve instead of inventing a variable. Fabricating a fresh kind variable for a missing imported type turns absent interface metadata into an inferable parameter, and a later use of that type is then accepted for an unknown reason. A lenient or partial-program mode may still continue past a missing scheme, but it must request that behaviour explicitly and record the affected declaration as unverified.

Every type unknown carries a kind, and binding one maintains it. Kind inference has a single substitution over kinds, one occurs check, and one escape rule, and `bind_type_variable` runs the kind compatibility check for both sides of a binding in addition to the occurs, level, and skolem-escape rules. A record's row has kind `Row Type`, a row-polymorphic variable has kind `Row k` with `k` tracked alongside it, and a `forall` binder's kind annotation is checked against the kind recorded for that variable. Coercion checking therefore adds no kind machinery of its own: it consults this solver, and a binding that would violate a kind invariant is a kind diagnostic rather than a silently accepted type.

An instance head is checked against its class's kind scheme, including a head
whose class another module declares: the scheme is what the declaring module's
run published and what the checking run receives, and a foreign class is read
through the same scheme its argument kinds are checked against. The arity the
rule leaves alone is accordingly read from the declaration itself at home and
from the scheme abroad — one arrow per parameter, ending in `Constraint` — the
two readings describing the same class; a scheme that is not part of this run
leaves its head unguarded rather than inventing an arity for it. A standalone
kind signature on a class is the only way to state its parameter kinds: a class
without one is inferred as its parameters at `Type` returning `Constraint`,
which accepts any argument kind and cannot reject a head, so
`class C :: Constraint -> Constraint` would otherwise accept `instance C Int`.
Each head argument is elaborated against the parameter kind its class declares
rather than read on its own, which is what makes `((->) r)` a higher-kinded
class parameter in `Functor ((->) r)` rather than the partially applied
function synonym it is elsewhere, and a head that applies its class to the
wrong number of arguments is an arity error owned by the class environment,
so the kind check leaves it alone rather than reporting `KindsDoNotUnify`
where `ClassInstanceArityMismatch` is the official code.

Reject cyclic synonyms and unsaturated synonym use that remains after
capture-avoiding substitution of saturated outer aliases. A partially supplied
alias argument is valid when that substitution applies its remaining parameters
or discards it: `Apply (Wrap Int) Boolean` and `Ignore (Wrap Int)` are accepted,
while `Holder (Wrap Int)` still rejects. Infer kinds from the original application
so discarded arguments must satisfy the alias's declared parameter kinds.
Checked environments retain imported synonym templates. Kind saturation, role
analysis and checked signature elaboration consume the same HIR expansion;
term elaboration expands before converting arguments into inference types.
Declaration-cycle guards are distinct from repeated higher-order application of
an acyclic alias. Ordinary data/newtype constructors may be partially applied when the expected kind allows it. Infer data/newtype roles from constructor fields to a fixed point across the resolved module graph, then check explicit annotations. Foreign data has no constructor fields from which to infer roles, so it is nominal by default; an explicit role annotation is its trusted interface contract. Keep source ranges on all kind uses and role annotations.

A `Type | Row(Type) | Arrow` enum is rejected because it cannot express `Symbol` or polymorphic kinds. Eager synonym expansion before cycle checking is rejected because it may diverge. Two kind checkers, one per module, are rejected because a program-level conflict found by one run is not guaranteed to be found again by the other, so the diagnostic that matters depends on which entry point the driver chose.

## Algorithms

```text
check_program(modules):
    register the primitive kind table, every declaration head, and kind signatures
    reject synonym cycles and invalid kind-signature dependencies
    for each declaration dependency component:
        allocate unknown kinds for unannotated parameters
        infer applications, quantified kinds, rows, literals, and constraints
        check annotations by kind subsumption and skolem escape checks
        solve kind equations with occurs checks
        quantify the kind variables the definition leaves undetermined and
            reject a quantification that is not well scoped
        check roles and synonym saturation
    infer_roles(modules):
        initialize data/newtype parameters to Phantom and foreign parameters
            to Nominal unless an explicit role signature is present
        repeat over all modules until no inferred role becomes more restrictive:
            expand saturated type synonyms in every constructor field,
                substituting arguments with capture-avoiding renaming
            walk the expanded field using the current constructor-role map
            standalone free parameters are Representational
            nominal application arguments mark their free parameters Nominal
            representational arguments recurse; phantom arguments stop
            unknown application heads are walked and their arguments are Nominal
        validate role arity and reject annotations more permissive than inference
    zonk and return (CheckedKindEnv, Vec<KindDiagnostic>) with each diagnostic
        attributed to its declaring module

check_module(module, imported: CheckedKindEnv, local: bool):
    reuse the checked scheme of every referenced imported declaration
    re-check only this module's declarations, annotations, and instance heads
    reject a referenced declaration that has no checked scheme unless the
        caller explicitly asked for lenient partial-program checking
    return this module's diagnostics, each attributed to it

bind_type_variable(variable, ty, span):          # the inference-side rule
    occurs check and skolem-escape check on ty
    adjust the levels of ty to the variable's level
    unify kind_of(variable) with kind_of(ty) through the one kind substitution
    report KindsDoNotUnify at the offending application when they differ
```

Kind inference traverses source type applications and constructs the separate `Kind::App` structure used inside kinds. Source CST has no kind-application node. Instantiation must nevertheless retain the synthesized arguments in semantic types until type checking explicitly discharges them; keeping them only in a kind equation loses type identity. The current inference representation does not yet meet this requirement, as recorded under KN-09 in [kind normal forms](../../../implementation/frontend/kind-normal-forms.md). Unification compares constructors by resolved identity and decomposes applications; `forall` comparison uses instantiation or skolemization according to direction. Before role walking, synonym applications are expanded with capture-avoiding substitution: aliases are transparent and cannot add nominality, including when an imported alias occurs inside a data or newtype field. Synonym cycles are rejected by kind checking; role analysis must also terminate conservatively if it is invoked while such an error is present. Role walking respects quantified binders, marks constraint arguments nominal, and consults the current fixed-point role map for known constructors. Missing role metadata on an unknown constructor is treated as nominal by the walker so an absent interface cannot make a coercion more permissive. Errors identify the smallest offending application, binder, or annotation.

The same unifier serves annotations, instance heads, and inference bindings, so a kind that is accepted in one position cannot be rejected in another. `kind_of_type` reads the kind of a resolved inference type through that substitution; it never falls back to a per-module table. Where a primitive is concerned, the denotation and the primitive kind table are read from the same place, which is what keeps `Row`, `Record`, `Array`, and `Function` meaning one thing in an annotation, in a constraint argument, and in a coerced boundary.

## Code map

Kind solving is part of the type checker, because every type unknown it maintains is owned by inference and the kind of a binding is checked at the binding. The kind module sits beside `unify.rs` and the class solvers and exposes:

- `check_program(modules: &[hir::Module]) -> (CheckedKindEnv, Vec<KindDiagnostic>)` owns kind registration, synonym checks, declaration kind inference, role inference, and annotation validation. `KindDiagnostic` carries the declaring `ModuleId`, so the driver attributes it to that module's source.
- `check_module(module: &hir::Module, imported: &CheckedKindEnv) -> Vec<KindDiagnostic>` re-checks one module's own declarations and instance heads against the already checked imported schemes, and reports a missing scheme rather than inventing one.
- `denote_kind(&hir::Type, &mut KindScope) -> Kind` is the only translation from a type expression to a kind, and `primitive_kind(BuiltinType) -> Kind` is the only primitive kind table; both are reachable from every other module in the checker.
- `unify_kind(&mut KindState, Kind, Kind, span)` and `bind_kind_variable` are the only kind equation operations. `KindState` holds the kind substitution, the next kind variable, and the rigid set.
- `kind_of_type(&InferType, &mut KindState) -> Option<Kind>` returns the kind of an inference type for the binding check and for coercion.
- `infer_roles_fixed_point(modules, foreign_role_signatures) -> (RoleEnv, Vec<KindDiagnostic>)` walks constructor fields across modules and validates annotations.
- `CheckedKindEnv::kind_scheme(TypeId) -> Option<&KindScheme>` and `CheckedKindEnv::role_of(TypeId) -> Option<&[Role]>` are the only lookups consumed by inference and class entailment; the solver does not reconstruct roles or kinds from surface syntax.
- HIR owns role annotation names and source ranges. The checked environment owns resolved identities, final roles, kind schemes, and the declaring module of each entry.

Role inference stays a separate submodule because it is a fixed-point analysis over fields rather than an equation solver; it consumes the same synonyms and identities.

Merging the kind crate into the type checker is a packaging consequence of this ownership, not a fix for it. While kind inference runs as a separate program-level pass with no type unknowns to maintain, the type checker has to re-derive kinds for its own variables; the semantic seams above are the ones that matter, and they are closed by the single denotation, the single solver, and the program-level environment rather than by where the code is compiled.

## Invariants and verification

Every checked type has one kind; every value signature ends at `Type`, every class constraint at `Constraint`, and every row at `Row k`. Every type unknown has a recorded kind, and every recorded kind is maintained by the single substitution, so a type and its kind cannot disagree after a binding. One denotation and one primitive table define every kind in the compiler, so no two modules can read the same kind expression differently. No referenced declaration is checked against a fabricated kind: an absent scheme is a diagnostic. Every kind diagnostic names the module that declares the offending type. No unknown kind, escaped skolem, cyclic synonym, or partial synonym crosses into THIR. Every role vector has the declaration's parameter arity; data/newtype roles are no more permissive than their fields allow; foreign role signatures are preserved as trusted metadata; and imported types use the declaring module's roles. Verify role inference through nested and mutually recursive declarations, all three role levels, invalid weakening, foreign defaults/signatures, and source spans against official `purs` cases; verify the program-level environment through a cross-module kind conflict attributed to the declaring module, a kind annotation on an imported type, and a missing scheme.

## Worked example

`Record (x :: Int | r)` has kind `Type` when `r :: Row Type`: the field `x` has kind `Type`, the extended row has kind `Row Type`, and `Record` consumes that row. A type-level label literal has kind `Symbol`; using it as the field's value type is a kind error. A synonym `type R a = { x :: a }` cannot be passed as a bare constructor where `Type -> Type` is expected until its parameter is supplied, matching PureScript's saturation rule.

In a program where `ModuleA` declares `data Box :: Type -> Type` and `ModuleB` uses it, `check_program` records that scheme once. `ModuleB`'s own check reuses it, so `ModuleB`'s use of `Box` at a kind `ModuleA` never declared is rejected against `ModuleA`'s declaration and reported against `ModuleA`'s source. If `ModuleB` were checked first against no environment, the same use would have to invent a kind for `Box`; the two runs would then disagree about which module owns the diagnostic.

## Boundaries and interfaces

Checked constructor kind schemes belong to their producer's solver namespace.
Consumers instantiate them through the kind owner's joint lexical closure,
including quantified parameters, nested binders and binder sorts. Substituting
fresh consumer variables directly into producer-numbered binders can capture
them; reading the producer numbers through consumer substitutions can also
invent solutions. The shared instantiation operation retains the complete
variable and binder metadata and rejects an unquantified free variable before
allocating a consumer instance. The producer must publish zonked schemes;
source quantification and binder-order checks remain the producer's contract.
Consumers report malformed scheme metadata at the original use range before
recovering. Constructor metadata retains its source range for these checks.

Closing kinds for a checked value interface preserves lexical `forall` scopes.
Solver substitutions resolve only free variables, including variable chains;
a lexical binder shadows an equal numeric solver identity. Kind resolution and
interface closing share the kind owner's scoped variable-chain operation, so a
solved template cannot erase its own binder. A joint closed set preserves shared
kind parameters across type binders, while each consumer opens fresh parameters
and fresh rigid explicit binders.


P5 consumes normalized resolved HIR and emits a checked kind environment for term inference. The environment is the only source of kind and role metadata for a declaration that another module uses, and it is not rebuilt per module. THIR retains checked type structure and kind information needed to verify polymorphic uses, but no mutable kind solver state. Core lowering may erase kind abstractions after type checking.

## Open questions and future work

The `Coercible` solver kind-checks a constraint when it picks the constraint up, using the shared denotation and solver above. A representational polykind pair and an expression ascription report `KindsDoNotUnify` at typecheck; a phantom polykind coercion is accepted. `data Wrap :: Box Type -> Type` keeps that application as the parameter kind. A nullary constructor is accepted, and using the parameter where kind `Type` is required is `KindsDoNotUnify`, matching `purs` 0.15.16. Official's CST has no kind-application node — its kind checker synthesizes `KindApp` while instantiating a polymorphic kind — and this compiler currently instantiates in the kind solver while dropping the semantic application evidence. This is an implementation gap under KN-09, even though the source CST correctly has no kind-application node. The source forms that do name a kind or type explicitly, `forall @a b .`, `t :: k`, and the visible type application `e @T`, are separate nodes with their own lowering. The type checker checks `e @T` against the quantifier's kind. This kind pass names an undefined type variable in that argument and does not solve the argument against kind `Type`. A `Symbol` argument, a higher-kinded argument, and a leading quantified kind such as `forall a. a -> a` are checked by that equation, and a mismatch is `KindsDoNotUnify`. A visible binder that the result type does not mention stays quantified, so the local forms `identityCheck @Id` and `constCheck @(Const Int)` type-check. Each use of a polykinded constructor instantiates its kind variable, and the parameters of one use share that variable. The [Phase 4 acceptance review](../../../implementation/frontend/phase-4-acceptance.md) now checks `passing/4500.purs` and `passing/4535.purs` against the locked library: both compile, validate and execute with exit 0. Their public library dependencies are included in that evidence. `passing/VTAsClassHeads.purs` type-checks. The kind requirements of the `Prim.RowList`, `Prim.Symbol`, `Prim.Int`, and `Prim.TypeError` members are specified in [primitives](prim.md) and are checked here from the registry. Where the current type language reaches a form the shared model already defines, the model stays as the target and the gap is recorded as implementation coverage. Role implementation coverage belongs in [DEC-04](../../../decision/DEC-04-official-test-suite-roadmap.md) and the [roles and coercions acceptance record](../../../implementation/frontend/roles-and-coercions.md); `Coercible` constraint solving and evidence are specified in [classes and evidence](classes-and-evidence.md).

## References

- [PureScript `Types.hs`](https://github.com/purescript/purescript/blob/master/src/Language/PureScript/Types.hs), [`Kinds.hs`](https://github.com/purescript/purescript/blob/master/src/Language/PureScript/TypeChecker/Kinds.hs), and [`Environment.hs`](https://github.com/purescript/purescript/blob/master/src/Language/PureScript/Environment.hs). `primTypes` is the reference for the primitive kind table, `elaborateKind` for kind denotation, `generalizeUnknowns` and `checkQuantification` for declaration kind quantification, `checkTypeQuantification` for a kind unknown left in a constructor field or synonym body, `checkVisibleTypeQuantification` for a type variable left in a synonym kind, and `UnknownName` for missing kind metadata.
- [PureScript role inference](https://github.com/purescript/purescript/blob/master/src/Language/PureScript/TypeChecker/Roles.hs).
- [PureScript synonym checking](https://github.com/purescript/purescript/blob/master/src/Language/PureScript/TypeChecker/Synonyms.hs).

## Implementation notes

Kind checking runs once per program now. `psrs_kind::check_program` registers the
primitive table and every declaration head, rejects synonym and kind-declaration
cycles, infers and generalizes declaration kinds, infers roles to a fixed point, and
returns one zonked `CheckedKindEnv` together with its diagnostics. The driver reports
those diagnostics against the module each names and hands the same environment to
every module's type check, so the program-wide conflict a use in one module exposes
in another is found by the run that owns the declaration. `psrs_kind::check_module`
re-checks one module's own declarations, annotations, and instance heads against the
schemes that environment published, and reports a referenced declaration with no
checked scheme instead of giving it a fresh kind variable. Roles are expanded and
walked as specified, with nominal as the conservative fallback when synonym expansion
meets a cycle.

`Kind` has no reserved constant and no dedicated `Row` head: a primitive read as a
kind is `Builtin`, `Row k` is `App(Builtin(Row), k)`, and `primitive_kind` is the one
table of what kind a primitive has when it is used as a type. `denote_kind`,
`primitive_kind`, `unify_kind`, `bind_kind_variable`, and `KindState` are exported from
`psrs-kind` so a module cannot reach for a private table or a private unifier.

Inference reads those operations through one module,
`crates/psrs-typecheck/src/typecheck/kind.rs`. `kind_of_type` is the one reading of an
`InferType`'s kind, `kind_from_hir` is a thin owner over `denote_kind` that reports an
unlowered operator chain against its own range, and `unify_kind` is the only way
inference solves a kind equation. The kind state is a single `psrs_kind::KindState` in
`InferState` beside the type substitutions, with the recorded kind of each inference
type variable in `variable_kinds` next to it, so `speculate` rolls a kind binding back
with the type binding that produced it. The coercion module's private denotation,
primitive table, substitution, and unifier are gone; `coercion_kinds_trial` reads both kinds
through `kind_of_type` and each pair's kind equation is solved speculatively by
the `Coercible` rule, which re-reports a `KindsDoNotUnify` verdict where official
solving raises it — when the rule picks a constraint up, including a pair its
role decomposition dissolves into — so the proof that turns out not to hold
leaves no kind binding behind. `bind_variable` runs the kind check alongside the occurs, escape, and level rules, and a row tail
solved during row unification keeps the kind its row admits through that same
binding.

### Annotation positions follow the official check-site diagnostics

The pass separates the two diagnostic origins kind checking has. An application's
arrow kind, a row's element kind, an instance head, and a synonym body against its
declared kind all fail through the kind unifier and report `KindsDoNotUnify`. A
*written type at a type-annotation position* — a value signature, an `x :: t`
ascription in an expression, a typed binder pattern, and a `where`/`let` binding's
signature — must have kind `Type`, and official `TypeChecker/Kinds.hs` solves that
one equation through `checkTypeKind`, whose failure handler reports `ExpectedType`
rather than the unifier's mismatch. The pass runs the same equation with the same
state at those positions only, so the two codes do not drift: `failing/1570.purs`
(a typed lambda binder with a partially applied constructor) and
`failing/KindStar.purs` (a value signature ending in an unsaturated constructor)
report `ExpectedType`, while `failing/TypeWildcards1.purs`-shaped kind equations
between two non-`Type` kinds still report `KindsDoNotUnify`.

A local annotation's written type variables are also scoped here. The binders the
enclosing declaration's signature quantifies *as written* are in scope, as are a
local signature's own `forall` binders and, for instance members, the free
variables written in the instance head and its context; synonym expansion never
brings a binder into scope, which is the official `withScopedTypeVars` scoping and
the recorded #2542 rule. Any other named variable is `UndefinedTypeVariable`
before the kind is read, so `failing/2542.purs` (`bar :: Array a` under
`foo :: T`, with `T = forall a. Array a`) reports the code against the `a` the
synonym's expansion hid. A visible type application's argument keeps that
scope check. The argument's kind equation is solved later, against the
quantifier it instantiates, so this pass does not also solve the argument
against kind `Type`.

What remains, and what the next wave owns:

- Well-scoped quantification is checked. A scheme's `binders` list implicit unknowns
  before the explicit `forall` binders. `variables` is still the set substituted into
  the published kind spine. An implicit unknown whose sort mentions a binder that is
  not yet in scope makes a later dependent binder report
  `QuantificationCheckFailureInKind`. `failing/QuantificationCheckFailure.purs`
  reports that code (1/1; the later type-quantification remeasure is L3 50/50). A declaration still quantifies only
  the kind unknowns its own definition leaves undetermined, and
  `data Branch m = Branch (m Branch)` is rejected by the occurs check rather than
  generalized. A signature whose elaboration cannot instantiate a polykinded
  constructor falls back to the explicit binders and does not invent the diagnostic.
- A kind unknown left in a data-constructor field or a synonym body is
  `QuantificationCheckFailureInType`. `failing/QuantificationCheckFailure2.purs`
  reports it: `forall a. Proxy a` still contains the unknown kind `Proxy` was
  instantiated at. A field whose kinds are solved, including `forall a. a -> a`
  and `forall (a :: Type). Proxy a`, is accepted. Inferred parameter kinds are
  shared inside one binding group and instantiated in another, so
  `data Branch m = Branch (m Branch)` still fails the occurs check and
  `failing/MonoKindDataBindingGroup.purs` reports `KindsDoNotUnify`. A kind
  variable that appears in the declaration's resolved kind is the one that
  declaration quantifies and is not reported, so
  `type Natural f g = forall a. f a -> g a` is accepted. Measured
  2026-10-22, that code is 1/1 and L3 is 50/50. A later remeasure the same
  day, after that generalization, stayed L3 50/50, L4 59/59, and L5 101/101.
- Cross-module instance heads agree now: a head is checked against its class's
  checked kind scheme whether the class is declared in the checking module or
  imported, with the arity read from the scheme for a foreign class. After
  the declaration bodies are checked, each scheme quantifies the kind
  unknowns its definition left free, and each instance head instantiates
  that scheme. `failing/PolykindGeneralizationLet.purs` reports
  `TypesDoNotUnify` (measured 2026-10-22 in the quantified-kinds run, when L4 was 44/50; the hole measurement the same day was L4 53/59, and the later coercion measurement is L4 59/59; the infinite-coercion run the same day kept L4 at 59/59).
  A method or value signature solves the kinds its body forces onto its
  binders before a use instantiates them, so
  `failing/PolykindInstantiatedInstance.purs` and `failing/3077.purs`
  report `KindsDoNotUnify`. The L3 board reads those typecheck diagnostics
  as well as the kind pass, which is why `CoercibleKindMismatch` agrees.
  Measured 2026-10-22, L3 is 50/50 (`QuantificationCheckFailureInKind` 1/1,
  `QuantificationCheckFailureInType` 1/1).
  A row literal read as a kind keeps its labels, so `failing/3765-kinds.purs`
  reports `KindsDoNotUnify`.
- `data Wrap :: Box Type -> Type` reads `Box Type` as the kind "`Box` applied to
  `Type`". A nullary constructor is accepted, and a field of the parameter is
  `KindsDoNotUnify`, because that parameter kind is not `Type`. `purs` 0.15.16
  reports the same pair: it keeps `Box Type` rather than reducing the
  application through `elaborateKind`. Measured 2026-10-22.
- A type-position kind annotation `(t :: k)` is a `Kinded` type on AST and HIR.
  The annotation is the kind of the type, and the inner type is checked against
  it. A type variable in that annotation stays a type variable, so it is not
  generalized away. `failing/QuantificationCheckFailure3.purs` reports
  `VisibleQuantificationCheckFailureInType` and does not report
  `QuantificationCheckFailureInType`. `(Int :: Type)` and
  `(Proxy :: Type -> Type)` are accepted. `(Int :: Type -> Type)` is
  `KindsDoNotUnify`. The corpus file contains `foreign import`, so the L3 board
  does not count it. Remeasured 2026-10-22: L3 stayed 50/50, L4 stayed 59/59,
  and L5 stayed 101/101.
- Three signatures in the code map above differ from what is exported.
  `denote_kind` returns `Result<Kind, KindDenotationError>` so an unlowered type operator chain is a
  reported error rather than a fabricated kind; `infer_roles_fixed_point` takes no
  separate foreign-role-signature argument, because a foreign declaration's roles
  come from its own `type role` annotation; and `check_module` has no `local` flag,
  because every caller is checking one module against an environment its declaring
  modules produced. `kind_of_type` over an `InferType` is not implemented in
  `psrs-kind`, because an inference type is not HIR: it lives in the type checker's
  `kind.rs` and reads the same solver.
- A quantified kind stays a quantifier. `forall k. k -> Type` in a kind
  annotation is not collapsed to `Type -> Type`. Applying a constructor
  instantiates a leading kind quantifier. A `forall` that remains in a
  negative position, and is passed to an inferred kind parameter inside a
  type synonym, is the official `checkEscapedSkolems` case:
  `failing/SkolemEscapeKinds.purs` reports `EscapedSkolem` (the quantified-kinds
  measurement on 2026-10-22, when L4 was 44/50; the hole measurement was L4
  53/59, and the later coercion measurement is L4 59/59; the infinite-coercion run the same day kept L4 at 59/59). `failing/PolykindGeneralizationLet.purs` used to be rejected
  in the kind pass, because a declaration's parameter kinds were shared raw
  variables across later uses, so `data F f a = F (f a)`'s field equation
  was solved against a use the declaration never checked. Declaration bodies
  are now checked first and the scheme quantifies the unknowns they leave
  free; each signature and annotation instantiates that scheme. The kind
  pass accepts the file, and term checking reports `TypesDoNotUnify`. The
  2026-10-18 measurement on this tree was L3 40/48 (`UndefinedTypeVariable`
  4/4, `KindsDoNotUnify` 16/24) and L4 41/50 (`ExpectedType` 2/2,
  `EscapedSkolem` 1/2), with L2 failing unchanged at 72/72. The L3 gate row
  was 44/48, then 47/48 after signature kinds, 48/48 after row kinds, and
  49/49 after well-scoped quantification, and 50/50 after type quantification.

Consolidating `psrs-kind` into the type checker is now a consequence of packaging
alone: kind checking's main consumer is still P5, and the crate split is not what
caused the drift. The single denotation, the single solver, and the program-level
environment are what close the ownership, and they are now the only readers.
