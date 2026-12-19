use psrs_span::TextRange;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeCheckErrorKind {
    InvalidHir,
    /// Retains the common kind owner's cause without reclassifying it as a
    /// different type error or discarding its internal diagnostic identity.
    KindDenotation(psrs_kind::KindDenotationError),
    /// Keeps internal solver ownership/scope failures distinct from source
    /// kind mismatches, while preserving the owning equation's exact cause.
    KindSolver(psrs_kind::KindError),
    TypeMismatch,
    /// A record literal or update repeats a field label. Type rows and record
    /// patterns have their own occurrence semantics and do not use this error.
    DuplicateLabel,
    /// A binding would give a type a kind its recorded kind does not admit, so
    /// the kind equation `bind_type_variable` solves has no solution.
    KindsDoNotUnify,
    OccursCheck,
    SkolemEscape,
    UnconstrainedType,
    IntegerOutOfRange,
    /// A constructor pattern has a different number of arguments than the
    /// constructor's type. `purs` raises this in `TypeChecker.Types.inferBinder`
    /// for a `ConstructorBinder`; see `failing/1169.purs`.
    IncorrectConstructorArity,
    /// A closed record lacks a label the expected row requires. `purs` raises
    /// this from record subsumption; see `failing/Object.purs`.
    PropertyIsMissing,
    /// A record has a label the expected closed row does not allow. `purs`
    /// raises this from record subsumption; see `failing/ExtraRecordField.purs`.
    AdditionalProperty,
    NumberOutOfRange,
    UnsupportedExpression,
    UnsupportedType,
    UnsupportedIntrinsic,
    UnloweredOperator,
    UnsupportedClass,
    NoInstance,
    MissingInstanceMethod,
    /// A functional dependency's determined positions disagree, so no single
    /// type can satisfy the constraint.
    FundepConflict,
    /// More than one unrelated visible instance proves the same constraint.
    OverlappingInstances,
    /// A local instance declares neither its class nor a type constructor that
    /// covers one of the class's functional-dependency covering sets. `purs`
    /// raises this in `TypeChecker.typeCheckAll` through
    /// `findNonOrphanModules` and `checkOrphanInstance`.
    OrphanInstance,
    /// A constraint still mentions variables that neither the result type nor
    /// the class's functional dependencies determine.
    AmbiguousConstraint,
    /// A recursive declaration has constraints it cannot discharge, and
    /// generalizing them would admit polymorphic recursion over a constraint the
    /// recursive uses never proved. `purs` raises this in
    /// `TypeChecker.Types.typesOf`, where it is the counterpart of retaining a
    /// non-recursive group's residual constraints.
    CannotGeneralizeRecursiveFunction,
    InvalidCoercibleInstanceDeclaration,
    /// An instance head the solver cannot match against, such as one that
    /// contains a type wildcard. `purs` raises this in
    /// `TypeChecker.checkTypeClassInstance`; see `failing/TypeWildcards3.purs`.
    InvalidInstanceHead,
    /// An instance search that never terminates because the selected instance's
    /// own context contains the very constraint being solved, at a growing or
    /// unchanging shape. `purs` raises this in `Entailment`'s `go` when the
    /// subgoal chain exceeds its work bound; see `failing/438.purs`.
    PossiblyInfiniteInstance,
    /// A `Coercible` wanted that unwraps a newtype and decomposes back into
    /// itself. `purs` raises this from `solveWanteds` when that work queue
    /// crosses its bound; see `failing/PossiblyInfiniteCoercibleInstance.purs`.
    /// A newtype that wraps itself directly is not this case: unwrapping is
    /// declined and ordinary decomposition still runs.
    PossiblyInfiniteCoercibleInstance,
    /// A class's superclasses form a cycle, so the class environment is
    /// unsatisfiable and dictionary construction would not terminate. `purs`
    /// raises this for the class declaration that reintroduces an ancestor; see
    /// `failing/Superclasses2.purs` and
    /// `failing/SelfCycleInTypeClassDeclaration.purs`.
    CycleInTypeClassDeclaration,
    /// An inferred public value mentions a local type omitted from exports.
    TransitiveExport,
    /// A class has no compiler-supported deriving rule. Official
    /// `TypeChecker/Deriving.hs` raises `CannotDerive` in the same position.
    CannotDerive,
    /// A deriving head is not the local type constructor the rule expects.
    ExpectedTypeConstructor,
    /// A structural deriving head has the wrong number of type arguments.
    InvalidDerivedInstance,
    ClassInstanceArityMismatch,
    /// A `derive newtype` head is not a locally declared newtype.
    InvalidNewtypeInstance,
    /// `derive newtype` was applied to a plain data type.
    CannotDeriveNewtypeForData,
    /// A constructor field cannot be mapped under the deriving class's
    /// variance, the official `CannotDeriveInvalidConstructorArg`.
    CannotDeriveInvalidConstructorArg,
    /// The type a derivation refers to cannot be found.
    CannotFindDerivingType,
    /// A `Newtype` or `Generic` derivation is missing its trailing type
    /// wildcard, the official `ExpectedWildcard`.
    ExpectedWildcard,
    /// `e @T` where `e`'s type has no quantifier left to apply `T` to.
    /// `purs` raises this in `TypeChecker.Types.infer'` for
    /// `VisibleTypeApp`, where the operand's type is reported against the
    /// written argument.
    CannotApplyExpressionOfTypeOnType,
    /// `e @_` where `e`'s type has no quantifier left to skip.
    CannotSkipTypeApplication,
    /// A typed hole whose inference variable was solved. `purs` records this
    /// while inferring the hole (`TypeChecker/Types.hs`) and while replacing a
    /// named type wildcard (`replaceTypeWildcards`), then substitutes the
    /// solved type into the message.
    HoleInferredType,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeCheckError {
    pub kind: TypeCheckErrorKind,
    pub span: TextRange,
    message: String,
}

/// A warning produced while checking a module. Warnings are kept separate from
/// errors so a successful typecheck can return both its checked module and the
/// reports that callers must surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeCheckWarning {
    pub span: TextRange,
    pub message: String,
    /// Official `errorCode`. `Prim.Warn` stays `UserDefinedWarning`. A solved
    /// type wildcard is `WildcardInferredType`.
    pub code: &'static str,
}

impl TypeCheckWarning {
    /// The official PureScript `errorCode` for this warning.
    pub fn error_code(&self) -> &'static str {
        self.code
    }
}

impl TypeCheckError {
    pub(super) fn from_kind_denotation(error: psrs_kind::KindDenotationError) -> Self {
        Self::new(
            TypeCheckErrorKind::KindDenotation(error),
            error.span,
            error.message,
        )
    }
    pub(super) fn new(
        kind: TypeCheckErrorKind,
        span: TextRange,
        message: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            span,
            message: message.into(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    /// The official PureScript `errorCode` for this diagnostic, when it maps to
    /// one.
    pub fn error_code(&self) -> Option<&'static str> {
        self.kind.error_code()
    }
}

impl TypeCheckErrorKind {
    /// Whether this error already reports why one wanted constraint failed to
    /// resolve. Callers must not add a second `NoInstanceFound` at an enclosing
    /// instance or deferral boundary.
    ///
    /// `KindsDoNotUnify` belongs here through the `Coercible` rule: official
    /// solving reports a constraint's argument kinds when it picks the
    /// constraint up, and that verdict *is* the resolution's answer, not a
    /// side finding, so the bare `no instance` message would only say the same
    /// failure again.
    pub(in crate::typecheck) fn reports_constraint_failure(self) -> bool {
        matches!(
            self,
            TypeCheckErrorKind::NoInstance
                | TypeCheckErrorKind::OverlappingInstances
                | TypeCheckErrorKind::PossiblyInfiniteInstance
                | TypeCheckErrorKind::PossiblyInfiniteCoercibleInstance
                | TypeCheckErrorKind::TypeMismatch
                | TypeCheckErrorKind::KindsDoNotUnify
                | TypeCheckErrorKind::KindDenotation(_)
                | TypeCheckErrorKind::KindSolver(_)
        )
    }

    /// The official PureScript `errorCode` this kind raises, when it maps to one.
    ///
    /// The mappings follow `purs`' `ErrorCode` in
    /// `src/Language/PureScript/Errors.hs`. Three kinds deliberately have no
    /// code, and each for a reason read from `purs` rather than guessed:
    ///
    /// - `UnconstrainedType` is our "a monomorphic type variable was never
    ///   determined". `purs` does not have an error for it: it either
    ///   generalizes the variable or reports the mismatch that left it
    ///   unsolved, so the honest code is whichever `TypeMismatch` or
    ///   `UndefinedTypeVariable` applies. Mapping it to `WildcardInferredType`
    ///   would be wrong twice over — that is a *warning* about a wildcard, not
    ///   an error about a determined variable, and it fires on `purs`' side
    ///   while the variable is still solvable.
    /// - `FundepConflict` is our "a fundep's determined positions disagree".
    ///   `purs` reports the consequence, not the conflict: the corpus files
    ///   `RowInInstanceNotDetermined0/1` expect `InvalidInstanceHead`, which
    ///   `purs` raises in `TypeChecker.checkTypeClassInstance` for exactly this
    ///   situation, and there is no `FunctionalDependencyError` in
    ///   `Errors.hs` at all.
    /// - `AmbiguousConstraint` is our "a constraint mentions variables that
    ///   neither the result type nor a fundep determines". That is
    ///   `purs`' `AmbiguousTypeVariables`, which `TypeChecker/Types.hs` throws
    ///   with a set of variable names — but `purs` raises it while generalizing
    ///   a declaration, whereas we raise it while solving a goal, and only one
    ///   corpus case (`ConstraintInference.purs`) expects it. The mapping is
    ///   right and the stage differs, so it is recorded here rather than left
    ///   unmapped.
    pub fn error_code(&self) -> Option<&'static str> {
        Some(match self {
            TypeCheckErrorKind::KindDenotation(error) => return error.official_error_code(),
            TypeCheckErrorKind::KindSolver(error) => return error.official_error_code(),
            TypeCheckErrorKind::TypeMismatch => "TypesDoNotUnify",
            TypeCheckErrorKind::DuplicateLabel => "DuplicateLabel",
            TypeCheckErrorKind::KindsDoNotUnify => "KindsDoNotUnify",
            TypeCheckErrorKind::OccursCheck => "InfiniteType",
            TypeCheckErrorKind::SkolemEscape => "EscapedSkolem",
            TypeCheckErrorKind::IntegerOutOfRange => "IntOutOfRange",
            TypeCheckErrorKind::IncorrectConstructorArity => "IncorrectConstructorArity",
            TypeCheckErrorKind::PropertyIsMissing => "PropertyIsMissing",
            TypeCheckErrorKind::AdditionalProperty => "AdditionalProperty",
            TypeCheckErrorKind::NoInstance => "NoInstanceFound",
            TypeCheckErrorKind::MissingInstanceMethod => "MissingClassMember",
            TypeCheckErrorKind::OverlappingInstances => "OverlappingInstances",
            TypeCheckErrorKind::OrphanInstance => "OrphanInstance",
            TypeCheckErrorKind::AmbiguousConstraint => "AmbiguousTypeVariables",
            TypeCheckErrorKind::CannotGeneralizeRecursiveFunction => {
                "CannotGeneralizeRecursiveFunction"
            }
            TypeCheckErrorKind::InvalidCoercibleInstanceDeclaration => {
                "InvalidCoercibleInstanceDeclaration"
            }
            TypeCheckErrorKind::InvalidInstanceHead => "InvalidInstanceHead",
            TypeCheckErrorKind::PossiblyInfiniteInstance => "PossiblyInfiniteInstance",
            TypeCheckErrorKind::PossiblyInfiniteCoercibleInstance => {
                "PossiblyInfiniteCoercibleInstance"
            }
            TypeCheckErrorKind::CycleInTypeClassDeclaration => "CycleInTypeClassDeclaration",
            TypeCheckErrorKind::TransitiveExport => "TransitiveExportError",
            TypeCheckErrorKind::CannotDerive => "CannotDerive",
            TypeCheckErrorKind::ExpectedTypeConstructor => "ExpectedTypeConstructor",
            TypeCheckErrorKind::InvalidDerivedInstance => "InvalidDerivedInstance",
            TypeCheckErrorKind::ClassInstanceArityMismatch => "ClassInstanceArityMismatch",
            TypeCheckErrorKind::InvalidNewtypeInstance => "InvalidNewtypeInstance",
            TypeCheckErrorKind::CannotDeriveNewtypeForData => "CannotDeriveNewtypeForData",
            TypeCheckErrorKind::CannotDeriveInvalidConstructorArg => {
                "CannotDeriveInvalidConstructorArg"
            }
            TypeCheckErrorKind::CannotFindDerivingType => "CannotFindDerivingType",
            TypeCheckErrorKind::ExpectedWildcard => "ExpectedWildcard",
            TypeCheckErrorKind::CannotApplyExpressionOfTypeOnType => {
                "CannotApplyExpressionOfTypeOnType"
            }
            TypeCheckErrorKind::CannotSkipTypeApplication => "CannotSkipTypeApplication",
            TypeCheckErrorKind::HoleInferredType => "HoleInferredType",
            TypeCheckErrorKind::InvalidHir
            | TypeCheckErrorKind::UnconstrainedType
            | TypeCheckErrorKind::NumberOutOfRange
            | TypeCheckErrorKind::UnsupportedExpression
            | TypeCheckErrorKind::UnsupportedType
            | TypeCheckErrorKind::UnsupportedIntrinsic
            | TypeCheckErrorKind::UnloweredOperator
            | TypeCheckErrorKind::UnsupportedClass
            | TypeCheckErrorKind::FundepConflict => return None,
        })
    }
}
