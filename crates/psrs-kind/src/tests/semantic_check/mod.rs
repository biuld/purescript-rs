use crate::{
    CheckedKindEnv, Kind, KindBinder, KindConstraint, KindScheme, KindState, KindedType,
    KindedUnificationError, SemanticKindError, type_kind,
};
use psrs_hir::{BuiltinType, ModuleId, TypeId};
use psrs_span::{SourceId, TextRange};

const SPAN: TextRange = TextRange::new(10, 20);
fn nominal(index: u32) -> TypeId {
    TypeId::new(ModuleId(0), index)
}
fn builtin(kind: BuiltinType) -> Kind {
    Kind::Builtin(kind)
}
fn kind_app(function: Kind, argument: Kind) -> Kind {
    Kind::KindApplication(Box::new(function), Box::new(argument))
}
fn pair(ty: Kind, kind: Kind) -> KindedType {
    KindedType { ty, kind }
}
fn forall(id: u32, kind: Kind, body: Kind) -> Kind {
    Kind::ForAll {
        variable: id,
        visible: false,
        kind: Box::new(kind),
        body: Box::new(body),
    }
}

fn environment() -> CheckedKindEnv {
    let mut env = CheckedKindEnv::default();
    for (id, result) in [(0, type_kind()), (1, crate::constraint_kind())] {
        env.kinds.insert(
            nominal(id),
            KindScheme {
                variables: vec![0],
                binders: vec![KindBinder {
                    variable: 0,
                    kind: type_kind(),
                }],
                kind: Kind::Function(Box::new(Kind::Variable(0)), Box::new(result)),
            },
        );
    }
    env
}

fn qualified(kind_argument: Kind, argument: Kind) -> KindedType {
    pair(
        Kind::Constrained {
            constraints: vec![KindConstraint {
                class_id: nominal(1),
                kind_arguments: vec![kind_argument.clone()],
                arguments: vec![argument.clone()],
                span: SPAN.in_source(SourceId(4)),
            }],
            body: Box::new(Kind::app(
                kind_app(Kind::Named(nominal(0)), kind_argument),
                argument,
            )),
        },
        type_kind(),
    )
}

mod arguments;
mod context;
mod predicates;
mod values;
