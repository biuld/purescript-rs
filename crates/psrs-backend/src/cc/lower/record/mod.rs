use super::super::{
    Assignment, AssignmentKind, ReprId, Representation, RepresentationTable, ValueId, ValueShape,
};
use super::FunctionLowerer;
use crate::BackendError;
use psrs_core::{Expr, dictionary::ClassLayout};

mod open;
#[cfg(test)]
mod tests;

impl FunctionLowerer<'_> {
    pub(super) fn lower_record(
        &mut self,
        expression: &Expr,
        fields: &[(String, Expr)],
        layout: &ClassLayout,
        ty: ValueShape,
        assignments: &mut Vec<Assignment>,
    ) -> Result<ValueId, Vec<BackendError>> {
        let Some(representation) = self.record_types.get(&layout.dictionary_type()).copied() else {
            return Err(vec![BackendError::new(
                "P8 closure conversion",
                expression.span,
                "record expression has no representation requirement",
            )]);
        };
        let labels = record_labels(self.representations, representation, expression.span)?;
        let mut lowered_fields = vec![None; labels.len()];
        for (label, expression_value) in fields {
            let Some(index) = labels.iter().position(|canonical| canonical == label) else {
                return Err(record_error(
                    expression.span,
                    "typed record field has no canonical product index",
                ));
            };
            if lowered_fields[index].is_some() {
                return Err(record_error(
                    expression.span,
                    "typed record expression contains a duplicate field",
                ));
            }
            let Some(field_layout) = layout.field(label) else {
                return Err(record_error(
                    expression.span,
                    "canonical record field is missing from its checked class layout",
                ));
            };
            let value = self.lower_value(expression_value, assignments)?;
            let stored = product_field_shape(
                self.representations.representation(representation),
                index,
                expression.span,
            )?;
            let source_shape = self.value_shape(expression_value.ty, expression_value.span)?;
            let template_shape = self.value_shape(field_layout.ty, expression.span)?;
            if template_shape != stored {
                return Err(record_error(
                    expression.span,
                    "record field storage does not match its canonical generic layout",
                ));
            }
            let conversion = self.typed_conversion(
                expression_value.ty,
                field_layout.ty,
                source_shape,
                template_shape,
                expression.span,
            )?;
            let converted = self.emit_conversion(
                value,
                source_shape,
                stored,
                conversion,
                expression.span,
                assignments,
            );
            lowered_fields[index] = Some(converted);
        }
        let arguments = lowered_fields
            .into_iter()
            .map(|value| {
                value.ok_or_else(|| {
                    record_error(
                        expression.span,
                        "record expression is missing a typed field",
                    )
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let destination = self.fresh(ty);
        assignments.push(Assignment {
            destination,
            kind: AssignmentKind::ProductNew {
                destination,
                representation,
                arguments,
            },
            span: expression.span,
        });
        Ok(destination)
    }

    pub(super) fn lower_record_update(
        &mut self,
        expression: &Expr,
        record: &Expr,
        fields: &[(String, Expr)],
        ty: ValueShape,
        assignments: &mut Vec<Assignment>,
    ) -> Result<ValueId, Vec<BackendError>> {
        let Some(source_representation) = self.record_types.get(&record.ty).copied() else {
            return Err(record_error(
                expression.span,
                "record update has no source representation",
            ));
        };
        if self
            .representations
            .record_storage()
            .is_some_and(|storage| storage.representation() == source_representation)
        {
            return self.lower_open_record_update(expression, record, fields, ty, assignments);
        }
        let Some(representation) = self.record_types.get(&expression.ty).copied() else {
            return Err(record_error(
                expression.span,
                "record update has no result representation",
            ));
        };
        let source_labels =
            record_labels(self.representations, source_representation, expression.span)?;
        let canonical_labels =
            record_labels(self.representations, representation, expression.span)?;
        if source_labels != canonical_labels {
            return Err(record_error(
                expression.span,
                "record update changes its projected label set",
            ));
        }
        // The base and updates evaluate once in source order. An update may
        // change a field's type, so result construction uses the result layout
        // while untouched fields are read from the original layout.
        let base = self.lower_value(record, assignments)?;
        let mut updates = Vec::with_capacity(fields.len());
        for (label, value) in fields {
            if self.module.record_field(record.ty, label).is_none() {
                return Err(record_error(
                    expression.span,
                    "updated source field is absent",
                ));
            }
            let Some(field_type) = self.module.record_field(expression.ty, label) else {
                return Err(record_error(
                    expression.span,
                    "updated result field is absent",
                ));
            };
            let value_id = self.lower_value(value, assignments)?;
            let source_shape = self.value_shape(value.ty, value.span)?;
            let target_shape = self.value_shape(field_type, expression.span)?;
            updates.push((label, value_id, value.ty, source_shape, target_shape));
        }
        let mut arguments = Vec::with_capacity(canonical_labels.len());
        for (field_index, label) in canonical_labels.iter().enumerate() {
            let Some(field_type) = self.module.record_field(expression.ty, label) else {
                return Err(record_error(
                    expression.span,
                    "result layout field has no checked type",
                ));
            };
            let stored = product_field_shape(
                self.representations.representation(representation),
                field_index,
                expression.span,
            )?;
            if let Some((_, value, source_type, source_shape, target_shape)) =
                updates.iter().find(|(name, ..)| *name == label)
            {
                if *target_shape != stored {
                    return Err(record_error(
                        expression.span,
                        "updated field disagrees with result storage",
                    ));
                }
                let conversion = self.typed_conversion(
                    *source_type,
                    field_type,
                    *source_shape,
                    stored,
                    expression.span,
                )?;
                arguments.push(self.emit_conversion(
                    *value,
                    *source_shape,
                    stored,
                    conversion,
                    expression.span,
                    assignments,
                ));
                continue;
            }
            let Some(source_type) = self.module.record_field(record.ty, label) else {
                return Err(record_error(
                    expression.span,
                    "source layout field has no checked type",
                ));
            };
            let source_shape = product_field_shape(
                self.representations.representation(source_representation),
                field_index,
                expression.span,
            )?;
            let value = self.fresh(source_shape);
            assignments.push(Assignment {
                destination: value,
                kind: AssignmentKind::ProductGet {
                    destination: value,
                    representation: source_representation,
                    field: field_index as u32,
                    value: base,
                },
                span: expression.span,
            });
            let conversion = self.typed_conversion(
                source_type,
                field_type,
                source_shape,
                stored,
                expression.span,
            )?;
            arguments.push(self.emit_conversion(
                value,
                source_shape,
                stored,
                conversion,
                expression.span,
                assignments,
            ));
        }
        let destination = self.fresh(ty);
        assignments.push(Assignment {
            destination,
            kind: AssignmentKind::ProductNew {
                destination,
                representation,
                arguments,
            },
            span: expression.span,
        });
        Ok(destination)
    }

    pub(super) fn lower_field_access(
        &mut self,
        expression: &Expr,
        record: &Expr,
        field: &str,
        ty: ValueShape,
        assignments: &mut Vec<Assignment>,
    ) -> Result<ValueId, Vec<BackendError>> {
        // A local may be used at an instantiated type while its runtime value
        // still has the layout fixed by its binder (notably a class dictionary
        // passed through a higher-kinded method). Project using that stored
        // layout, then convert the selected field to the use-site type below.
        let source_type = match &record.kind {
            psrs_core::ExprKind::Local(local) => self.local_types.get(local).copied(),
            _ => None,
        }
        .unwrap_or(record.ty);
        let Some(representation) = self.record_types.get(&source_type).copied() else {
            return Err(vec![BackendError::new(
                "P8 closure conversion",
                expression.span,
                "record field access has no representation requirement",
            )]);
        };
        if self
            .representations
            .record_storage()
            .is_some_and(|storage| storage.representation() == representation)
        {
            return self.lower_open_record_field(expression, record, field, ty, assignments);
        }
        let Some(field_type) = self.module.record_field(record.ty, field) else {
            return Err(vec![BackendError::new(
                "P8 closure conversion",
                expression.span,
                "record field is not present in its type",
            )]);
        };
        let labels = record_labels(self.representations, representation, expression.span)?;
        let Some(field_index) = labels.iter().position(|label| label == field) else {
            return Err(vec![BackendError::new(
                "P8 closure conversion",
                expression.span,
                "record field has no canonical product index",
            )]);
        };
        let stored = product_field_shape(
            self.representations.representation(representation),
            field_index,
            expression.span,
        )?;
        let record = self.lower_value(record, assignments)?;
        let projected = self.fresh(stored);
        assignments.push(Assignment {
            destination: projected,
            kind: AssignmentKind::ProductGet {
                destination: projected,
                representation,
                field: field_index as u32,
                value: record,
            },
            span: expression.span,
        });
        let target_type = expression.ty;
        let target_shape = self.value_shape(target_type, expression.span)?;
        // The stored field keeps the dictionary method's scheme. Its use type
        // is the checked instance, including a constructor such as Effect.
        // The source module still has that relation after representation
        // rewriting replaces applications at the same type ids.
        let evidence = self.boundary.instantiation_at(field_type, target_type);
        let conversion = self.typed_conversion_with_instantiation(
            field_type,
            target_type,
            stored,
            target_shape,
            expression.span,
            evidence.as_ref(),
        )?;
        Ok(self.emit_conversion(
            projected,
            stored,
            ty,
            conversion,
            expression.span,
            assignments,
        ))
    }
}

fn record_labels(
    representations: &RepresentationTable,
    representation: ReprId,
    span: psrs_span::TextRange,
) -> Result<Vec<String>, Vec<BackendError>> {
    representations
        .product_labels(representation)
        .map(<[String]>::to_vec)
        .ok_or_else(|| {
            vec![BackendError::new(
                "P8 closure conversion",
                span,
                "record representation has no canonical field labels",
            )]
        })
}

fn product_field_shape(
    representation: Option<&Representation>,
    field: usize,
    span: psrs_span::TextRange,
) -> Result<ValueShape, Vec<BackendError>> {
    let Some(Representation::Product { fields }) = representation else {
        return Err(vec![BackendError::new(
            "P8 closure conversion",
            span,
            "record has no product representation",
        )]);
    };
    fields.get(field).copied().ok_or_else(|| {
        vec![BackendError::new(
            "P8 closure conversion",
            span,
            "record field has no storage shape",
        )]
    })
}

fn record_error(span: psrs_span::TextRange, message: &'static str) -> Vec<BackendError> {
    vec![BackendError::new("P8 closure conversion", span, message)]
}
