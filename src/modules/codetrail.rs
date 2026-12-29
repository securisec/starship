use super::{Context, Module, RootModuleConfig};

use crate::configs::codetrail::CodetrailConfig;

/// Displays a symbol if the current directory contains a `.codetrail` directory
pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let is_codetrail_project = context
        .try_begin_scan()?
        .set_folders(&[".codetrail"])
        .is_match();

    if !is_codetrail_project {
        return None;
    }

    let mut module = context.new_module("codetrail");
    let config: CodetrailConfig = CodetrailConfig::try_load(module.config);

    module.set_style(config.style);
    module.create_segment("symbol", &config.symbol);

    Some(module)
}
