use super::functions::canonicalize_signatures;
use super::scalar::scalar_type;
use super::{array_element_type, depends_on_type_variable};
use crate::BackendError;
use crate::cc::{RefShape, ReprId, Representation, RepresentationTable, SignatureId, ValueShape};
use psrs_core::{Module, TypeId};
use psrs_hir::TypeId as HirTypeId;
use psrs_span::TextRange;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum AggregateKey {
    Array(ValueShape),
    Record(Vec<(String, ValueShape)>),
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct AggregateLayouts {
    pub(super) arrays: HashMap<TypeId, ReprId>,
    pub(super) records: HashMap<TypeId, ReprId>,
}

/// Reserves stable handles so function signatures can refer to aggregates
/// before their canonical layouts have been filled.
pub(super) fn reserve_aggregate_layouts(
    module: &Module,
    representations: &mut RepresentationTable,
) -> AggregateLayouts {
    let mut arrays = HashMap::new();
    let mut records = HashMap::new();
    let live_types = super::functions::live_type_ids(module);
    for index in 0..module.types.len() {
        let id = TypeId(index as u32);
        if !live_types.contains(&id) {
            continue;
        }
        if array_element_type(module, id).is_some() {
            arrays.insert(id, representations.reserve());
        } else if module.is_record_type(id) {
            let storage = representations.ensure_record_storage();
            if module.record_is_open(id).unwrap_or(false) {
                records.insert(id, storage.representation());
            } else {
                records.insert(id, representations.reserve());
            }
        }
    }
    AggregateLayouts { arrays, records }
}

/// Fills the reserved handles with canonical array and record layouts.
/// Core IDs select normalization inputs, not runtime layout identities.
#[allow(clippy::too_many_arguments)]
pub(super) fn normalize_aggregate_layouts(
    module: &Module,
    enum_types: &HashSet<HirTypeId>,
    aggregate_types: &HashSet<HirTypeId>,
    newtype_ids: &HashSet<HirTypeId>,
    nominal_types: &HashMap<HirTypeId, ReprId>,
    mut function_types: HashMap<TypeId, SignatureId>,
    mut layouts: AggregateLayouts,
    representations: &mut RepresentationTable,
) -> Result<(AggregateLayouts, HashMap<TypeId, SignatureId>), Vec<BackendError>> {
    // Aggregate keys contain closure signatures, whose keys in turn contain
    // aggregate handles. Intern both until neither identity changes.
    let bound = representations.representations.len() + representations.signatures.len() + 2;
    for _ in 0..bound {
        let previous_layouts = layouts.clone();
        let previous_functions = function_types.clone();
        let previous_table = representations.clone();
        (layouts, function_types) = normalize_pass(
            module,
            enum_types,
            aggregate_types,
            newtype_ids,
            nominal_types,
            function_types,
            layouts,
            representations,
        )?;
        if layouts == previous_layouts
            && function_types == previous_functions
            && *representations == previous_table
        {
            return Ok((layouts, function_types));
        }
    }
    Err(layout_error(
        module.span,
        "aggregate and callable layout normalization did not converge",
    ))
}

#[allow(clippy::too_many_arguments)]
fn normalize_pass(
    module: &Module,
    enum_types: &HashSet<HirTypeId>,
    aggregate_types: &HashSet<HirTypeId>,
    newtype_ids: &HashSet<HirTypeId>,
    nominal_types: &HashMap<HirTypeId, ReprId>,
    mut function_types: HashMap<TypeId, SignatureId>,
    layouts: AggregateLayouts,
    representations: &mut RepresentationTable,
) -> Result<(AggregateLayouts, HashMap<TypeId, SignatureId>), Vec<BackendError>> {
    let reserved = layouts.clone();
    let mut canonical = HashMap::new();
    if let Some(storage) = representations.record_storage() {
        // These arrays already have an owner. Source arrays must reuse the
        // erased-element handle rather than creating an incompatible duplicate.
        canonical.insert(AggregateKey::Array(ValueShape::String), storage.labels());
        canonical.insert(
            AggregateKey::Array(crate::cc::payload::erased_shape()),
            storage.values(),
        );
    }
    let mut builder = Builder {
        module,
        enum_types,
        aggregate_types,
        newtype_ids,
        nominal_types,
        function_types: function_types.clone(),
        representations,
        arrays: layouts.arrays,
        records: layouts.records,
        canonical,
        normalized: HashSet::new(),
        active: HashSet::new(),
    };
    let mut ids = builder
        .arrays
        .keys()
        .chain(builder.records.keys())
        .copied()
        .collect::<Vec<_>>();
    ids.sort_by_key(|id| id.0);
    for id in ids {
        builder.normalize(id, module.span)?;
    }
    let Builder {
        arrays,
        records,
        representations: representations_table,
        ..
    } = builder;
    let layouts = AggregateLayouts { arrays, records };
    let mut remapped = HashMap::new();
    for (id, reserved_repr) in reserved.arrays.iter().chain(&reserved.records) {
        let canonical = layouts
            .arrays
            .get(id)
            .or_else(|| layouts.records.get(id))
            .copied()
            .expect("every reserved aggregate has a normalized representation");
        if *reserved_repr != canonical {
            remapped.insert(*reserved_repr, canonical);
        }
    }
    for signature in &mut representations_table.signatures {
        for parameter in &mut signature.parameters {
            remap_shape(parameter, &remapped);
        }
        remap_shape(&mut signature.result, &remapped);
    }
    for representation in &mut representations_table.representations {
        match representation {
            Representation::Box { value } => remap_shape(value, &remapped),
            Representation::Product { fields } => {
                for field in fields {
                    remap_shape(field, &remapped);
                }
            }
            Representation::Variant { cases } => {
                for case in cases {
                    for field in &mut case.fields {
                        remap_shape(field, &remapped);
                    }
                }
            }
            Representation::Array { element } => remap_shape(element, &remapped),
        }
    }
    canonicalize_signatures(representations_table, &mut function_types);
    Ok((layouts, function_types))
}

struct Builder<'a> {
    module: &'a Module,
    enum_types: &'a HashSet<HirTypeId>,
    aggregate_types: &'a HashSet<HirTypeId>,
    newtype_ids: &'a HashSet<HirTypeId>,
    nominal_types: &'a HashMap<HirTypeId, ReprId>,
    function_types: HashMap<TypeId, SignatureId>,
    representations: &'a mut RepresentationTable,
    arrays: HashMap<TypeId, ReprId>,
    records: HashMap<TypeId, ReprId>,
    canonical: HashMap<AggregateKey, ReprId>,
    normalized: HashSet<TypeId>,
    active: HashSet<TypeId>,
}

impl Builder<'_> {
    fn normalize(&mut self, id: TypeId, span: TextRange) -> Result<ReprId, Vec<BackendError>> {
        if self.module.record_is_open(id) == Some(true) {
            return self.handle(id, span);
        }
        if self.normalized.contains(&id) {
            return self.handle(id, span);
        }
        let handle = self.handle(id, span)?;
        if !self.active.insert(id) {
            return Ok(handle);
        }
        let (key, representation, labels) = if array_element_type(self.module, id).is_some() {
            let shape = crate::cc::payload::erased_shape();
            (
                AggregateKey::Array(shape),
                Representation::Array { element: shape },
                None,
            )
        } else {
            let Some(fields) = self.module.record_projection_fields(id) else {
                self.active.remove(&id);
                return Err(layout_error(
                    span,
                    "aggregate type has no array or record layout",
                ));
            };
            let mut fields = fields
                .iter()
                .map(|(label, ty)| Ok((label.clone(), self.value_shape(*ty, span)?)))
                .collect::<Result<Vec<_>, Vec<BackendError>>>()?;
            fields.sort_by(|left, right| left.0.cmp(&right.0));
            let labels = fields.iter().map(|(label, _)| label.clone()).collect();
            let shapes = fields.iter().map(|(_, shape)| *shape).collect();
            (
                AggregateKey::Record(fields),
                Representation::Product { fields: shapes },
                Some(labels),
            )
        };
        let canonical = if let Some(canonical) = self.canonical.get(&key).copied() {
            canonical
        } else {
            self.representations.set(handle, representation);
            if let Some(labels) = labels {
                self.representations.set_product_labels(handle, labels);
            }
            self.canonical.insert(key, handle);
            handle
        };
        if let Some(array) = self.arrays.get_mut(&id) {
            *array = canonical;
        }
        if let Some(record) = self.records.get_mut(&id) {
            *record = canonical;
        }
        self.active.remove(&id);
        self.normalized.insert(id);
        Ok(canonical)
    }

    fn value_shape(
        &mut self,
        id: TypeId,
        span: TextRange,
    ) -> Result<ValueShape, Vec<BackendError>> {
        if self.arrays.contains_key(&id) || self.records.contains_key(&id) {
            let representation = self.normalize(id, span)?;
            return Ok(ValueShape::Reference(crate::cc::Reference {
                nullable: false,
                heap: crate::cc::RefShape::Repr(representation),
            }));
        }
        scalar_type(
            self.module,
            id,
            span,
            self.enum_types,
            self.aggregate_types,
            self.newtype_ids,
            self.nominal_types,
            &self.arrays,
            &self.records,
            &self.function_types,
        )
    }

    fn handle(&self, id: TypeId, span: TextRange) -> Result<ReprId, Vec<BackendError>> {
        self.arrays
            .get(&id)
            .or_else(|| self.records.get(&id))
            .copied()
            .ok_or_else(|| {
                layout_error(
                    span,
                    if depends_on_type_variable(self.module, id) {
                        "dependent aggregate has no canonical representation handle"
                    } else {
                        "aggregate type has no representation handle"
                    },
                )
            })
    }
}

fn remap_shape(shape: &mut ValueShape, representations: &HashMap<ReprId, ReprId>) {
    let ValueShape::Reference(reference) = shape else {
        return;
    };
    if let RefShape::Repr(id) = reference.heap
        && let Some(canonical) = representations.get(&id)
    {
        reference.heap = RefShape::Repr(*canonical);
    }
}

fn layout_error(span: TextRange, message: &'static str) -> Vec<BackendError> {
    vec![BackendError::new("P8 closure conversion", span, message)]
}
