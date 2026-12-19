use super::*;

/// One strongly connected component of the declaration graph: the declarations
/// whose bodies may refer to one another, ordered dependencies first.
#[derive(Clone, Debug)]
pub(super) struct BindingGroup {
    /// The declaration indices in the group, in Tarjan's order.
    pub(super) members: Vec<usize>,
    /// Whether the members refer to one another. Official PureScript draws its
    /// line here: a non-recursive group generalizes over the constraints it could
    /// not discharge, and a recursive one reports them, because generalizing
    /// them would admit polymorphic recursion over a constraint the recursive
    /// uses never proved.
    pub(super) recursive: bool,
}

/// Orders declarations into strongly connected components, dependencies first,
/// so each component can be generalized before the components that use it.
pub(super) fn declaration_order(module: &hir::Module) -> Vec<BindingGroup> {
    let mut index_of = HashMap::new();
    for (index, declaration) in module.declarations.iter().enumerate() {
        index_of.insert(declaration.symbol, index);
    }
    let edges = module
        .declarations
        .iter()
        .map(|declaration| {
            let mut used = Vec::new();
            collect_globals(&declaration.value, &mut used);
            let mut edges = used
                .into_iter()
                .filter_map(|symbol| index_of.get(&symbol).copied())
                .collect::<Vec<_>>();
            edges.sort_unstable();
            edges.dedup();
            edges
        })
        .collect::<Vec<_>>();
    Tarjan::new(&edges)
        .run()
        .into_iter()
        .map(|members| {
            // A component is a cycle when it holds more than one declaration, or
            // when its single member refers to itself.
            let recursive = members.len() > 1 || edges[members[0]].contains(&members[0]);
            BindingGroup { members, recursive }
        })
        .collect()
}

fn collect_globals(expression: &hir::Expr, out: &mut Vec<SymbolId>) {
    psrs_span::with_sufficient_stack(|| collect_globals_inner(expression, out))
}

fn collect_globals_inner(expression: &hir::Expr, out: &mut Vec<SymbolId>) {
    match &expression.kind {
        hir::ExprKind::Do {
            function,
            value,
            continuation,
        } => {
            for child in [function, value, continuation] {
                collect_globals(child, out);
            }
        }
        hir::ExprKind::Ado(plan) => plan.visit(|child| collect_globals(child, out)),
        hir::ExprKind::Local(_)
        | hir::ExprKind::Integer(_)
        | hir::ExprKind::Number(_)
        | hir::ExprKind::String(_)
        | hir::ExprKind::Char(_)
        | hir::ExprKind::Hole(_) => {}
        hir::ExprKind::Array(elements) => {
            for element in elements {
                collect_globals(element, out);
            }
        }
        hir::ExprKind::Record(fields) | hir::ExprKind::MatchProduct(fields) => {
            for (_, value) in fields {
                collect_globals(value, out);
            }
        }
        hir::ExprKind::RecordUpdate { expression, fields } => {
            collect_globals(expression, out);
            for (_, value) in fields {
                collect_globals(value, out);
            }
        }
        hir::ExprKind::FieldAccess { expression, .. } => collect_globals(expression, out),
        hir::ExprKind::Typed { expression, .. }
        | hir::ExprKind::TypeApplication { expression, .. } => collect_globals(expression, out),
        hir::ExprKind::Global(symbol) => out.push(*symbol),
        hir::ExprKind::Operator {
            operator,
            left,
            right,
            ..
        } => {
            out.push(*operator);
            collect_globals(left, out);
            collect_globals(right, out);
        }
        hir::ExprKind::Negate {
            function: function_expr,
            expression,
            ..
        } => {
            collect_globals(function_expr, out);
            collect_globals(expression, out);
        }
        hir::ExprKind::OperatorChain {
            operands,
            operators,
        } => {
            for operator in operators {
                collect_globals(&operator.function, out);
            }
            for operand in operands {
                collect_globals(operand, out);
            }
        }
        hir::ExprKind::OperatorSection {
            operator, operand, ..
        } => {
            collect_globals(&operator.function, out);
            collect_globals(operand, out);
        }
        hir::ExprKind::Application(function, argument) => {
            collect_globals(function, out);
            collect_globals(argument, out);
        }
        hir::ExprKind::Lambda { body, .. } => collect_globals(body, out),
        hir::ExprKind::Let { bindings, body } => {
            for binding in bindings {
                collect_globals(&binding.value, out);
            }
            collect_globals(body, out);
        }
        hir::ExprKind::If {
            condition,
            then_branch,
            else_branch,
        } => {
            collect_globals(condition, out);
            collect_globals(then_branch, out);
            collect_globals(else_branch, out);
        }
        hir::ExprKind::Case {
            scrutinee,
            branches,
        } => {
            collect_globals(scrutinee, out);
            for branch in branches {
                collect_globals(&branch.value, out);
            }
        }
        hir::ExprKind::Guarded(clauses) => {
            for clause in clauses {
                for binding in &clause.where_bindings {
                    collect_globals(&binding.value, out);
                }
                for guard in &clause.guards {
                    match guard {
                        hir::Guard::Boolean(value) => collect_globals(value, out),
                        hir::Guard::Pattern { value, .. } => collect_globals(value, out),
                        hir::Guard::Let { bindings, .. } => {
                            for binding in bindings {
                                collect_globals(&binding.value, out);
                            }
                        }
                    }
                }
                collect_globals(&clause.value, out);
            }
        }
    }
}

struct Tarjan<'a> {
    edges: &'a [Vec<usize>],
    index: Vec<Option<usize>>,
    low: Vec<usize>,
    on_stack: Vec<bool>,
    stack: Vec<usize>,
    next: usize,
    components: Vec<Vec<usize>>,
}

impl<'a> Tarjan<'a> {
    fn new(edges: &'a [Vec<usize>]) -> Self {
        let count = edges.len();
        Self {
            edges,
            index: vec![None; count],
            low: vec![0; count],
            on_stack: vec![false; count],
            stack: Vec::new(),
            next: 0,
            components: Vec::new(),
        }
    }

    fn run(mut self) -> Vec<Vec<usize>> {
        for vertex in 0..self.edges.len() {
            if self.index[vertex].is_none() {
                self.visit(vertex);
            }
        }
        self.components
    }

    fn visit(&mut self, vertex: usize) {
        self.index[vertex] = Some(self.next);
        self.low[vertex] = self.next;
        self.next += 1;
        self.stack.push(vertex);
        self.on_stack[vertex] = true;
        let neighbors = self.edges[vertex].clone();
        for neighbor in neighbors {
            if self.index[neighbor].is_none() {
                self.visit(neighbor);
                self.low[vertex] = self.low[vertex].min(self.low[neighbor]);
            } else if self.on_stack[neighbor] {
                self.low[vertex] = self.low[vertex].min(self.index[neighbor].unwrap());
            }
        }
        if self.low[vertex] == self.index[vertex].unwrap() {
            let mut component = Vec::new();
            loop {
                let member = self.stack.pop().unwrap();
                self.on_stack[member] = false;
                component.push(member);
                if member == vertex {
                    break;
                }
            }
            self.components.push(component);
        }
    }
}
