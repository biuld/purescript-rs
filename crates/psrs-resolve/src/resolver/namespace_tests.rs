use super::*;

fn name(text: &str) -> ast::Name {
    ast::Name {
        text: text.into(),
        span: TextRange::new(0, text.len() as u32),
    }
}

fn data(type_name: &str, constructor: &str) -> ast::TypeDeclaration {
    ast::TypeDeclaration::Data(ast::DataDeclaration {
        name: name(type_name),
        parameters: Vec::new(),
        constructors: vec![ast::DataConstructor {
            name: name(constructor),
            fields: Vec::new(),
            span: TextRange::new(0, 10),
        }],
        kind_signature: None,
        span: TextRange::new(0, 10),
    })
}

fn class(class_name: &str) -> ast::TypeDeclaration {
    ast::TypeDeclaration::Class(ast::ClassDeclaration {
        name: name(class_name),
        parameters: Vec::new(),
        superclasses: Vec::new(),
        fundeps: Vec::new(),
        members: Vec::new(),
        kind_signature: None,
        span: TextRange::new(0, 10),
    })
}

#[test]
fn a_constructor_and_another_type_keep_distinct_identities_in_both_orders() {
    for reverse in [false, true] {
        let mut declarations = vec![data("First", "Shared"), data("Shared", "Other")];
        if reverse {
            declarations.reverse();
        }
        let mut globals = HashMap::new();
        let mut errors = Vec::new();
        let (plans, types, _, _) =
            plan_type_declarations(ModuleId(7), &declarations, 20, &mut globals, &mut errors);
        assert!(errors.is_empty(), "{errors:?}");
        let first = usize::from(reverse);
        let shared = 1 - first;
        assert_eq!(globals["Shared"], plans[first].constructors[0]);
        assert_eq!(
            types[&ScopedName::unqualified(Namespace::Type, "Shared")],
            plans[shared].id
        );
        assert_eq!(plans[first].constructors[0].module, ModuleId(7));
        assert_eq!(plans[shared].id.module, ModuleId(7));
    }
}

#[test]
fn classes_still_conflict_with_types_and_constructors_in_both_orders() {
    for other in [
        data("Shared", "Other"),
        data("Other", "Shared"),
        class("Shared"),
    ] {
        for reverse in [false, true] {
            let duplicate_class = matches!(other, ast::TypeDeclaration::Class(_));
            let mut declarations = vec![class("Shared"), other.clone()];
            if reverse {
                declarations.reverse();
            }
            let mut errors = Vec::new();
            plan_type_declarations(
                ModuleId(7),
                &declarations,
                0,
                &mut HashMap::new(),
                &mut errors,
            );
            let expected = if duplicate_class {
                ResolveErrorKind::DuplicateTypeClass
            } else {
                ResolveErrorKind::DeclConflict
            };
            assert_eq!(errors.len(), 1, "{errors:?}");
            assert_eq!(errors[0].kind, expected);
            assert_eq!(errors[0].span, name("Shared").span);
        }
    }
}
