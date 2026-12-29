use crate::config::{ModuleConfig, RootModuleConfig, SegmentConfig};

use ansi_term::{Color, Style};
use starship_module_config_derive::ModuleConfig;

#[derive(Clone, ModuleConfig)]
pub struct CodetrailConfig<'a> {
    pub symbol: SegmentConfig<'a>,
    pub style: Style,
    pub disabled: bool,
}

impl<'a> RootModuleConfig<'a> for CodetrailConfig<'a> {
    fn new() -> Self {
        CodetrailConfig {
            symbol: SegmentConfig::new("ct"),
            style: Color::Yellow.bold(),
            disabled: false,
        }
    }
}
