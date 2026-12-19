use super::{Associativity, LocalId, SymbolId, Type};
use psrs_span::TextRange;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    pub symbol: SymbolId,
    pub name: String,
    pub name_span: TextRange,
    pub value: Expr,
    pub signature: Option<Type>,
    pub span: TextRange,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalBinder {
    pub id: LocalId,
    pub name: String,
    pub span: TextRange,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalBinding {
    pub binder: LocalBinder,
    pub value: Expr,
    pub span: TextRange,
}

#[derive(Debug, Eq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: TextRange,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExprKind {
    Local(LocalId),
    Global(SymbolId),
    Integer(String),
    Number(String),
    String(String),
    Char(char),
    Array(Vec<Expr>),
    Record(Vec<(String, Expr)>),
    /// An ordered product of independent match scrutinees. Unlike a source
    /// record literal, its fields retain polymorphism until pattern checking.
    /// P5 checks the fields and converts the product to an ordinary typed record.
    MatchProduct(Vec<(String, Expr)>),
    RecordUpdate {
        expression: Box<Expr>,
        fields: Vec<(String, Expr)>,
    },
    FieldAccess {
        expression: Box<Expr>,
        field: String,
    },
    Application(Box<Expr>, Box<Expr>),
    /// A resolved sequencing step; P4 constructs the ordinary calls.
    Do {
        function: Box<Expr>,
        value: Box<Expr>,
        continuation: Box<Expr>,
    },
    /// Applicative operations and independent argument scopes, eliminated by P4.
    Ado(Box<crate::Ado>),
    /// A type ascription `e :: T`, with the written type already resolved. The
    /// checker elaborates it and keeps the expression with its checked type, so
    /// the node does not survive into Typed Core.
    Typed {
        expression: Box<Expr>,
        ty: Type,
    },
    /// A visible type application `e @T`, with the written type already
    /// resolved. The checker substitutes it for the quantifier the expression
    /// binds at this position, so like `Typed` the node does not survive into
    /// Typed Core.
    TypeApplication {
        expression: Box<Expr>,
        ty: Type,
    },
    Operator {
        operator: SymbolId,
        operator_span: TextRange,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    /// Unary minus after P3 has resolved its ordinary `negate` name.
    Negate {
        function: Box<Expr>,
        minus_span: TextRange,
        expression: Box<Expr>,
    },
    OperatorChain {
        operands: Vec<Expr>,
        operators: Vec<ResolvedValueOperator>,
    },
    OperatorSection {
        operator: ResolvedValueOperator,
        operand: Box<Expr>,
        binder: LocalBinder,
        side: SectionSide,
    },
    Lambda {
        binder: LocalBinder,
        body: Box<Expr>,
    },
    Let {
        bindings: Vec<LocalBinding>,
        body: Box<Expr>,
    },
    If {
        condition: Box<Expr>,
        then_branch: Box<Expr>,
        else_branch: Box<Expr>,
    },
    Case {
        scrutinee: Box<Expr>,
        branches: Vec<CaseBranch>,
    },
    /// Guarded RHS form retained through name resolution and eliminated by P4.
    Guarded(Vec<GuardedExpr>),
    /// A typed hole `?name`. Inference gives it a fresh type of kind `Type`.
    Hole(String),
}

impl Clone for Expr {
    fn clone(&self) -> Self {
        psrs_span::with_sufficient_stack(|| clone_expr(self))
    }
}

impl PartialEq for Expr {
    fn eq(&self, other: &Self) -> bool {
        psrs_span::with_sufficient_stack(|| expr_eq(self, other))
    }
}

#[inline(never)]
fn clone_expr(expression: &Expr) -> Expr {
    Expr {
        kind: expression.kind.clone(),
        span: expression.span,
    }
}

#[inline(never)]
fn expr_eq(left: &Expr, right: &Expr) -> bool {
    left.span == right.span && left.kind == right.kind
}

/// A resolved expression used as an infix function. P4 consumes the function
/// and fixity together; patterns/type operators keep their own named heads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedValueOperator {
    pub function: Box<Expr>,
    pub operator_span: TextRange,
    pub associativity: Associativity,
    pub precedence: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedOperator {
    pub symbol: SymbolId,
    pub operator_span: TextRange,
    pub associativity: Associativity,
    pub precedence: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionSide {
    Left,
    Right,
}

/// One alternative of a `case` expression. The pattern binds locals that are in
/// scope only in the branch value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaseBranch {
    pub pattern: Pattern,
    pub value: Expr,
    pub span: TextRange,
    pub coverage: CaseBranchCoverage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseBranchCoverage {
    /// An unguarded source alternative contributes to coverage.
    Source,
    /// A source alternative whose guard may fail does not cover its pattern.
    Guarded,
    /// A generated fallthrough or guard test is excluded from diagnostics.
    Generated,
    /// A checked explicit `Partial` scope authorizes this generated trap
    /// fallback. Source syntax and desugaring never produce this marker.
    PartialFallback,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuardedExpr {
    pub guards: Vec<Guard>,
    pub value: Expr,
    pub where_bindings: Vec<LocalBinding>,
    pub span: TextRange,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Guard {
    Boolean(Expr),
    Pattern {
        pattern: Pattern,
        value: Expr,
    },
    Let {
        bindings: Vec<LocalBinding>,
        span: TextRange,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    pub kind: PatternKind,
    pub span: TextRange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordPatternMode {
    Partial,
    Exact,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatternKind {
    Wildcard,
    Boolean(bool),
    Integer(String),
    Number(String),
    String(String),
    Char(char),
    Array(Vec<Pattern>),
    Var(LocalBinder),
    /// A data constructor pattern, resolved to the constructor's value symbol.
    Constructor {
        symbol: SymbolId,
        name_span: TextRange,
        arguments: Vec<Pattern>,
    },
    OperatorChain {
        operands: Vec<Pattern>,
        operators: Vec<ResolvedOperator>,
    },
    Record {
        fields: Vec<(String, Pattern)>,
        mode: RecordPatternMode,
    },
    Named {
        binder: LocalBinder,
        pattern: Box<Pattern>,
    },
    Typed {
        pattern: Box<Pattern>,
        ty: Type,
    },
}
