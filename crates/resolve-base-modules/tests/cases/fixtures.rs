use resolve_base_modules::PythonModuleIndex;
use resolve_base_modules::build_python_module_index;
use resolve_base_model::context::MemoryContext;
/// The Python module index of indexed (empty) files plus on-disk build configs that are not indexed.
pub(crate) fn python_index(files: &[&str], configs: &[&str]) -> PythonModuleIndex {
    let mut ctx = MemoryContext::default();
    for file in files {
        ctx.add_file(file, "");
    }
    for config in configs {
        ctx.add_disk_file(config, "");
    }
    build_python_module_index(&ctx)
}
