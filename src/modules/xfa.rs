use super::{Context, Module, RootModuleConfig};

use crate::configs::xfa::XfaConfig;

/// Displays a symbol if the current directory contains a `.xfa` directory
pub fn module<'a>(context: &'a Context) -> Option<Module<'a>> {
    let is_xfa_project = context
        .try_begin_scan()?
        .set_folders(&[".xfa"])
        .is_match();

    if !is_xfa_project {
        return None;
    }

    let mut module = context.new_module("xfa");
    let config: XfaConfig = XfaConfig::try_load(module.config);

    module.set_style(config.style);
    module.create_segment("symbol", &config.symbol);

    Some(module)
}
