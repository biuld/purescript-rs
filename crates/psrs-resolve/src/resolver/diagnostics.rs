use psrs_span::TextRange;

/// A warning produced by P3 name selection. Its span belongs to the implicit
/// import being shadowed; it is emitted for each actual use or reexport.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolveWarning {
    pub span: TextRange,
    pub name: String,
    pub selected_from: String,
    pub shadowed_from: Vec<String>,
}

impl ResolveWarning {
    pub fn error_code(&self) -> &'static str {
        "ScopeShadowing"
    }
    pub fn message(&self) -> String {
        format!(
            "open imports from {} are shadowed for `{}`; the declaration from {} is selected",
            self.shadowed_from.join(", "),
            self.name,
            self.selected_from
        )
    }
}

pub(crate) struct ModuleResolution {
    pub module: Option<psrs_hir::Module>,
    pub errors: Vec<super::ResolveError>,
    pub warnings: Vec<ResolveWarning>,
}

impl ModuleResolution {
    pub fn into_result(self) -> Result<psrs_hir::Module, Vec<super::ResolveError>> {
        match self.module {
            Some(module) if self.errors.is_empty() => Ok(module),
            _ => Err(self.errors),
        }
    }
}
