use crate::Expr;

/// A resolved applicative block. Each form contains exactly the operations
/// it needs; a singleton has no `apply`, and an empty block has only `pure`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ado {
    Pure {
        pure: Expr,
        value: Expr,
    },
    Map {
        map: Expr,
        function: Expr,
        first: Expr,
        /// Source-ordered apply operations paired with their independent arguments.
        rest: Vec<(Expr, Expr)>,
    },
}

impl Ado {
    /// Visits operations, the result abstraction and independent arguments.
    /// Scope belongs to each ordinary expression, including its lambda/let nodes.
    pub fn visit(&self, mut visitor: impl FnMut(&Expr)) {
        match self {
            Self::Pure { pure, value } => {
                visitor(pure);
                visitor(value);
            }
            Self::Map {
                map,
                function,
                first,
                rest,
            } => {
                visitor(map);
                visitor(function);
                visitor(first);
                for (apply, argument) in rest {
                    visitor(apply);
                    visitor(argument);
                }
            }
        }
    }

    /// Converts every child through the caller's common expression operation.
    pub fn map(self, mut transform: impl FnMut(Expr) -> Expr) -> Self {
        match self {
            Self::Pure { pure, value } => Self::Pure {
                pure: transform(pure),
                value: transform(value),
            },
            Self::Map {
                map,
                function,
                first,
                rest,
            } => Self::Map {
                map: transform(map),
                function: transform(function),
                first: transform(first),
                rest: rest
                    .into_iter()
                    .map(|(apply, value)| (transform(apply), transform(value)))
                    .collect(),
            },
        }
    }
}
