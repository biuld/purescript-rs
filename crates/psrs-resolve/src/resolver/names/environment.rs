use super::*;

impl Resolver {
    #[allow(clippy::too_many_arguments)]
    pub(in crate::resolver) fn new(
        globals: HashMap<String, SymbolId>,
        external_globals: HashMap<String, SymbolId>,
        type_names: HashMap<ScopedName, TypeId>,
        externals: Vec<ExternalSymbol>,
        imports: Vec<hir::Import>,
        export_items: Option<ast::ExportList>,
        errors: Vec<ResolveError>,
    ) -> Self {
        let mut resolver = Self {
            module_scope: crate::scope::Scope::default(),
            globals,
            external_globals,
            type_names,
            opaque_types: HashSet::new(),
            externals,
            imports,
            export_items,
            scopes: Vec::new(),
            next_local: 0,
            errors,
            warnings: Vec::new(),
        };
        resolver.install_import_scope();
        resolver
    }
}
