use super::*;

#[test]
fn shared_quantified_row_fields_have_independent_instantiations() {
    let variable = TypeVariableId(43);
    let mut types = vec![
        Type::Constructor(TypeConstructor::Int),
        Type::Constructor(TypeConstructor::Boolean),
        Type::RowEmpty,
        Type::Variable(variable),
        Type::Constructor(TypeConstructor::Record),
    ];
    let generic = apply(&mut types, TypeId(4), TypeId(3));
    let poly = forall(&mut types, vec![variable], generic);
    let source_row = row(&mut types, &[("first", poly), ("second", poly)], TypeId(2));
    let source = apply(&mut types, TypeId(4), source_row);
    let first_row = row(&mut types, &[("a", TypeId(0))], TypeId(2));
    let first = apply(&mut types, TypeId(4), first_row);
    let second_row = row(&mut types, &[("b", TypeId(1))], TypeId(2));
    let second = apply(&mut types, TypeId(4), second_row);
    let target_row = row(
        &mut types,
        &[("first", first), ("second", second)],
        TypeId(2),
    );
    let target = apply(&mut types, TypeId(4), target_row);
    let module = bare(types);
    let evidence = module
        .checked_instantiation(source, &[], target)
        .expect("each shared forall occurrence opens an independent row scope");
    assert!(
        evidence.row(variable).is_none(),
        "the bound row must not escape"
    );
}

#[test]
fn row_evidence_agrees_with_or_without_an_existing_residual_node() {
    let variable = TypeVariableId(44);
    for existing_node in [false, true] {
        let mut types = vec![
            Type::Constructor(TypeConstructor::Int),
            Type::Constructor(TypeConstructor::Boolean),
            Type::RowEmpty,
            Type::Variable(variable),
            Type::Constructor(TypeConstructor::Record),
        ];
        let generic_row = row(&mut types, &[("middle", TypeId(0))], TypeId(3));
        let generic = apply(&mut types, TypeId(4), generic_row);
        let concrete_row = row(
            &mut types,
            &[("a", TypeId(1)), ("middle", TypeId(0)), ("z", TypeId(0))],
            TypeId(2),
        );
        let concrete = apply(&mut types, TypeId(4), concrete_row);
        if existing_node {
            row(&mut types, &[("z", TypeId(0)), ("a", TypeId(1))], TypeId(2));
        }
        let module = bare(types);
        let evidence = module
            .checked_instantiation(generic, &[variable], concrete)
            .unwrap();
        let mut residual = evidence.row(variable).unwrap();
        residual.fields.sort_by(|left, right| left.0.cmp(&right.0));
        assert_eq!(
            residual.fields,
            vec![("a".into(), TypeId(1)), ("z".into(), TypeId(0))]
        );
        assert_eq!(residual.tail, None);
    }
}
