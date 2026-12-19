# Modules and Name Resolution

**Feature:** F-01, F-02

**Status:** Draft

**Prerequisites:** [AST lowering](../syntax/ast-lowering.md),
[frontend boundaries](../00-ir-boundaries.md), lexical scope, and module
systems.

**Summary:** P3 resolves a complete program's module graph, imports, exports,
fixities, and references into stable HIR identities. Compiler-provided `Prim`
interfaces expose existing built-in type identities without source modules or
duplicate type equations. P3 keeps source spans and WIT binding declarations
as metadata, while leaving kinds and types for P5; no unresolved source name
crosses the P3 boundary.

## Scope

This document owns module loading order, namespace lookup, import/export
resolution, local scope, stable IDs, compiler-provided `Prim` interfaces, and
HIR construction. P4 owns operator and term desugaring; [type
checking](../type-system/type-inference.md) owns type validity; backend WIT
validation owns target signatures.

## Background

Textual names are meaningful only within a module environment and lexical
scope. A value name can coincide with a type name, while constructors and
classes have their own declaration rules. Value and type operators occupy
their respective namespaces; aliases resolve to the same declaration identity
as their target and carry associativity and precedence into HIR. Imports may be
qualified, selective, or hidden, and exports can re-export imported
declarations. Stable identities let later passes refer to declarations
without repeating name lookup.

Type names and data-constructor names occupy separate namespaces: a
constructor of one data type may share the name of another data or newtype
declaration, in either declaration order. A class name conflicts with both a
type name and a constructor name. Duplicate constructors, duplicate type
names and duplicate class names remain errors; classes retain the specific
`DuplicateTypeClass` code. Declaration planning owns these collision checks,
and imports and exports retain the distinct type and constructor identities.

The function arrow `(->)` is builtin. `(~>)` is an ordinary type-operator alias:
bare and infix uses require a declaration or visible import, including the
alias's target identity. Missing or hidden aliases report `UnknownName`; neither
spelling silently becomes the builtin arrow.

## Model

```text
ModuleKey = canonical module name
SymbolId = stable value declaration identity within a linked program
TypeId | ConstructorId | ClassId | LocalId = disjoint identity spaces
TypeReference = Builtin(BuiltinType) | Named(TypeId)
ResolveEnv = { modules, imports, value_ns, type_ns, ctor_ns, class_ns, fixities }
HIR = { declarations, resolved references, imports, exports, spans }
```

An ID is stable across passes and a deterministic build of the same program;
it is not promised to survive arbitrary source edits. A local ID is scoped to
its owning declaration. A reference records both its resolved ID and its
source range. The module environment records exported visibility separately
from declarations, so re-exports do not clone identities.

## Design

The driver loads the transitive source graph, checks duplicate module names and
cycles according to the source language's module rules, then resolves modules
in dependency order. P3 first registers declarations and their namespaces,
then resolves bodies so same-module references and recursive groups can name
their final IDs. Qualified lookup combines the selected names from all imports
under that qualifier. Several imports may share an explicit alias. A member is
ambiguous only when its namespace contains distinct declaration identities;
multiple paths to the same declaration remain one member. Merely declaring a
shared qualifier is not an error. A `module X` re-export checks each member of
the combined scope by the same qualified lookup relation and reports
`ScopeConflict` for an ambiguous member, while disjoint members form a union.

Unqualified lookup combines local declarations and permitted imports and
rejects ambiguity.

HIR retains the original import form as `ImportKind` (`Implicit`, `Explicit`,
or `Hiding`), independently of qualification and the selected member set. The
source import list owns this fact. Two imports can enumerate identical members
and still have different introductions; repeated explicit imports must remain
separate records. A hiding import keeps the hiding form even though its
remaining members participate as implicit introductions in conflict selection.

The shared selection relation groups introductions by their canonical defining
origin, independently of alias target identity. With one defining origin the
name is unique. With several origins, exactly one nonimplicit introduction can
win and produce `ScopeShadowing`; otherwise selection reports `ScopeConflict`.
Multiplicity is retained before this decision. Local and explicit introductions
do not form a priority ranking. Qualification selects a scope key, and value,
constructor, ordinary type, class and both operator namespaces remain distinct.
The relation rejects a namespace mismatch or inconsistent targets for the same
canonical definition without changing prior scope state. Operator introductions
retain their fixity payload; the relation checks its target, namespace and
origin and rejects inconsistent attributes for one canonical alias, including
introductions through different qualifiers. An invalid insertion leaves both
qualified selections and canonical-definition validation state unchanged. Consumers
use the selected payload rather than looking up attributes by target or
spelling again. Producers still own
the correctness of defining-origin and source-location metadata.

A failed selection publishes its diagnostic at the current use. Independent
declarations and namespaces retain their separate conflicts; a module-wide
name cache must not suppress a later failure's diagnostic. Expression traversal
may stop at its first failure, but every failed declaration must retain an
explanation before the stage reports it as rejected.

Concrete class export syntax remains distinct from ordinary type export syntax
through CST and AST. CST retains the `class` keyword range; AST retains the
unresolved class name and its category. P3 filters the local class declaration
interface for an explicit class reference.

Explicit name exports filter locally declared members; they do not select from
import scope. An imported value, type, class or operator must be reexported by a
module reference. A locally declared alias of an imported target is local and
can be exported. Filtering a local export does not itself emit scope-shadowing
warnings. The compiler-owned `Unit`/`unit` facade retains its explicit target
primitive boundary.

Module references use the shared scope relation to select names and fixity
metadata, retaining introduction multiplicity. An unaliased module reference
extracts from unqualified scope, so a local value can replace an open import in
the reexport. Constructors remain attached to their selected parent type:
shadowing the type or its constructor removes unrelated constructor exports.
Repeated import filters merge the surviving constructor sets.

Namespace lookup and export assembly are distinct contracts. Native reexport
assembly rejects adding an ordinary type after a same-spelling class, while
adding a class has no inverse check. One module reference assembles types, type
operators, then classes; successive module references retain source order.
Self unions bypass this cross-category check. This is the official `ReExport`
versus self-union boundary, not a collapse of type and class namespaces. It
allows the valid local/imported coexistence forms while retaining the official
`ExportConflictClassAndType` rejection.

A `module Current` export referring to the current module exposes the complete
local declaration interface, using the same interface builder as an implicit
export list. It includes local values, foreign values, types and constructors,
classes and methods, and locally declared value/type operator aliases. The
alias belongs to this interface even when its target is imported or builtin;
ownership is determined by the alias declaration, not by the target ID. Other
imported names remain hidden unless independently exported. Self exports
are elaborated after explicit name references have filtered the interface.
Within each namespace they use a left-biased union: an existing explicit or
earlier module export keeps its entry. An explicit constructor filter therefore
survives a self export in either source order. Repeated explicit type exports
combine their constructor sets before module elaboration. Imported module
exports retain their ordinary conflict checks, so reversing two module exports
can change whether a conflict is reported. All forms retain transitive-export
checks and introduce no graph edge for a self reference.

Constructor completeness is checked on the merged export interface: a nonempty
constructor set must expose all constructors of its local type. Separate
references such as `T(A), T(B)` can satisfy this jointly. Resolving one reference
checks that its named constructors exist; it does not require that reference
alone to expose the complete set. Empty constructor filters remain valid.

Import metadata preserves every member's namespace and canonical defining
origin independently of its target identity. The interface producer owns these
facts; downstream reexports copy them without guessing from a name or target ID.
Primitive interfaces may expose one identity in both the type and class
namespaces; importing one entry does not import the other.

P3 publishes warnings in its pass output, separately from checked modules and
errors. Partial resolution retains warnings even when a later name prevents a
module from being published as checked. Each actual shadowing use or reexport
emits `ScopeShadowing` at the first implicit introduction span, including an
implicit facade path to the winning canonical declaration. Merely declaring a
local member or filtering its explicit export emits no such warning. Driver
warning-aware resolution, checking, lenient checks, compilation and diagnosis
carry the P3 code/stage and source identity; trusted-prefix conversion rebases
caller warnings and hides library warnings at the existing public boundary.

Instance dictionary names follow the module's declared-identifier conflict
rules: a named instance may not reuse another instance name, and a named
instance may not collide with an ordinary value (`DuplicateInstance` and
`RedefinedIdent`, respectively). Generated dictionary names avoid both
spaces. Instance methods remain fields of their dictionary and do not enter
the ordinary value namespace. Importing a class does not import its methods as
ordinary values; a method used by name must also be imported from the class's
module.

An import brings the dependency's visible instances even when its import list
selects no values. Visibility is determined at the declaring module: an implicitly
exported module exposes its instances, while an explicit export list exposes
each instance branch only when its class and every locally owned type in its
head and context are exported. External class/type owners are already visible.
Filter branches independently while retaining their original chain identity
and positions, so a hidden branch cannot leak through a facade and a later
public branch remains usable.

`Prim` is a virtual module family. The root interface maps built-in type names
to their existing `BuiltinType` identities. Official child-module types and
classes are declared once in a primitive registry with stable `TypeId`s, kinds,
roles, and class functional dependencies; the resolver, kind checker, and class
environment consume those declarations. The interfaces do
not assign separate identities to aliases of the same primitive. In
particular, `Number` is exported from `Prim`, not a `Prim.Number` child module.
The official `Prim.*` module registry is derived from the shared declarations,
so a recognized child module always has the member metadata it advertises.
Import and export interfaces carry a `TypeReference`, preserving built-in and
declared identities through qualification and re-exports, and carry a
`SymbolId` for the root `undefined` value, so an alias and a re-export of it
reach the same compiler-owned identity. A source module named `Prim` or
beginning with `Prim.` is rejected; source cannot replace a compiler interface.
The root `undefined` value reaches source only through this interface, not as a
free name. The compiler-provided set is not limited to `Prim`. Compiler-provided modules
export primitive values, and `Safe.Coerce` and `Unsafe.Coerce` are two of them:
`coerce` is the checked coercion intrinsic with `Coercible` as the shared
declared class, and `unsafeCoerce` is the unchecked representation cast, the
`unsafeCoerce#` analogue. Both are compiler-owned primitive values, not the
bodies a faithful vendored source must carry. A module the compiler provides is
never shadowed by an on-disk file: the loader omits such a module and an import
of it resolves through the virtual interface, so the vendored source can stay
faithful to upstream without its uncompilable body taking effect. `unsafeCoerce`
is the unchecked `unsafeCoerce#` analogue: the compiler lowers it to a
representation-preserving cast at the value's erased boundary, so a program that
reaches it compiles and runs through the same compiler-owned value path
`coerce` uses.

This document owns that interface: which names exist, which identity each carries,
and that nothing in source can replace one. What a member *means* — which of them
the compiler solves, what a rule decides, and how a report-only member reaches a
diagnostic — belongs to [primitives](../type-system/prim.md), which also owns
the member inventory this registry must satisfy.

P3 resolves every value and type fixity target in its own namespace, binds the
operator alias to its target `SymbolId` or `TypeReference`, and stores
associativity and precedence on the resolved module. Expression,
constructor-pattern, and type operator chains keep source order through P3; P4
consumes their identities and fixities. Imports and exports preserve aliases as
aliases of their original declaration, including through module re-exports.
Unqualified fixity targets use the same ambiguity checks as ordinary
references, and qualified targets resolve through the named import and alias.
Builtin `Prim.Function` and `Prim.Int` references stay builtins through the
same interface path and are not assigned declaration `TypeId`s.

Raw symbolic bootstrap operators obtain complete fixity metadata from the
intrinsic registry. Source aliases retain their own declared attributes;
backticked identifier applications use the syntax's associativity and
precedence. Missing symbolic fixity metadata is an error rather than a
spelling-based default.

An explicit export of a value operator alias requires the alias's target to be
exported too, but only when that target is declared in the exporting module.
`purs` checks exactly that (`Sugar/Operators.hs` `checkFixityExports` gathers an
alias only when its target is also declared in the module), so a module may
re-export an imported alias without the target's name: the official `Prelude`
re-exports `$` from `Data.Function` and not `Data.Function.apply`. A local,
unexported target is still a `TransitiveExportError`, which is what
`failing/OperatorAliasNoExport.purs` requires. Type operator aliases follow the
same distinction.

Primitive class declarations make names, kinds, and fundeps available to
resolution and kind checking. Import support does not imply entailment or
runtime support for their rules: the `Prim.Row`, `Prim.RowList`, `Prim.Symbol`,
`Prim.Int`, and `Prim.TypeError` relations still need the compiler-owned rules
specified in [primitives](../type-system/prim.md), and a resolved member with no
rule is a recorded state rather than a supported one.

`foreign import` WIT binding text stays attached to the resolved declaration.
The quoted binding is a source string value: a Unicode scalar sequence
([DEC-16](../../../decision/DEC-16-scalar-strings-and-utf8-storage.md)). P3
accepts it only when that sequence matches the WIT `<interface>#<function>`
grammar, then stores the validated interface and function names on the
resolved external. An unpaired surrogate or any other malformed binding is
rejected; the compiler does not replace it or invent a different external
name. The declared value name remains an identifier, not a source string
value. P3 validates binding syntax and identity, but not the canonical ABI or
target capability. Type names are resolved even though kinds and type
applications remain unchecked.

Rejected alternatives: source strings in HIR would force later passes to
repeat lookup; one global namespace would mis-handle same-spelled value and
type names; and target ABI resolution in P3 would leak a backend profile into
the frontend.

## Algorithms

```text
resolve_program(ast_modules):
    reject source modules in the reserved Prim namespace
    index each module by canonical name; reject duplicates
    construct import graph; report missing modules and illegal cycles
    for each module in dependency order:
        register local declarations in disjoint namespaces
        combine source interfaces with virtual compiler interfaces
        compute the visible import environment and exports
        resolve fixity targets and bind value/type operator aliases
        resolve declaration bodies with lexical scope stacks
        attach resolved fixities and validated external binding names
    verify_hir(program)
```

For each binder, allocate one `LocalId` before resolving its scope. A use
checks the innermost local scope, then the permitted module environment.
Duplicate exports, hidden-name uses, and ambiguous imports point to the use or
declaration span and list the competing origins. Modules have implicit
unqualified and qualified access to the root `Prim` interface. Any explicit
`Prim` import suppresses the implicit unqualified access: a selective import
provides only its listed names, and an aliased import is qualified-only. The
implicit `Prim` qualifier remains available unless the source explicitly binds
that qualifier to its own import.

## Code map

`crates/psrs-hir/src/` defines disjoint IDs, `TypeReference`, declarations,
expressions, resolved fixities, and `verify::verify_program`.
`crates/psrs-resolve/src/resolver/` owns
`resolve_program(modules: &[ast::Module]) -> Result<hir::Program,
Vec<Diagnostic>>`. `program.rs` handles graph planning,
`program/interface.rs` builds source and virtual interfaces, `exports/` resolves
visibility and transitive exports, `names/` handles lexical and qualified
lookup, `fixities.rs` resolves operator targets, and `type_resolution.rs`
resolves type references. Source string values and quoted row labels stay
scalar sequences; identifier text and `TextRange` remain separate
representations.
`psrs-resolve` converts a WIT binding to interface and function names only
after that validation. `psrs-driver` supplies source modules and displays
diagnostics.

## Invariants and verification

Every reference points to a declaration or existing built-in identity in the
correct namespace, every imported name is exported by its source or virtual
interface, every export is unambiguous, and local uses are in scope. HIR carries
no checked type or runtime layout. Source ranges remain in bounds and refer to
the originating source module. The verifier runs before P4 and P5;
official-suite comparison checks resolution accept/reject and diagnostic
categories.

## Worked example

With `import Lib (value)` and `f x = value x`, P3 resolves `value` to Lib's
`SymbolId`, both occurrences of `x` to one `LocalId`, and `f` to its own
`SymbolId`. Exporting `f` exposes that same ID; it does not copy its body or
assign a backend function index.

With `import Prim as P` and `value :: P.Number`, P3 resolves `P.Number` to the
existing `BuiltinType::Number`. Re-exporting `module P` carries that same
reference through the facade interface.

## Boundaries and interfaces

P3 consumes verified AST modules and yields resolved HIR to P4. The driver
passes the complete module graph, not just the file under inspection. `psrs
hir` prints IDs and source ranges. P5 trusts the reference identities but
still checks kind, type, and class constraints.

## Open questions and future work

Package-qualified identity and incremental cache keys need a durable module
key policy. Orphan and overlapping instance visibility is specified with
[classes and evidence](../type-system/classes-and-evidence.md), not by value
lookup alone.

P3 checks explicit public signatures and declaration dependencies while their
resolved type references are available. A fully applied local type synonym in
an explicit value signature is expanded first, and each in-module type
constructor or class that remains is a dependency. The synonym's own name is
not a dependency of that value. An exported data type, synonym, or class still
requires the in-module names written in its synonym body, superclasses, and
kinds. A data constructor's field types are dependencies only when that
constructor is part of the export. P3 does not infer a public value's type from
expression syntax. After generalization, P5 traverses the checked scheme by
stable `TypeId` and reports hidden local types in inferred results, function
parameters, aliases, record fields, and constraints. The L2 export scoreboard
runs annotated transitive-export cases through the lenient typed pipeline so
each check is measured at its owning stage.

## References

- [Frontend boundaries](../00-ir-boundaries.md),
  [AST lowering](../syntax/ast-lowering.md), and
  [D-01](../../D-01-frontend-and-ir-boundaries.md).
