use crate::config::{ModuleConfig, RootModuleConfig, SegmentConfig};

use ansi_term::{Color, Style};
use starship_module_config_derive::ModuleConfig;

#[derive(Clone, ModuleConfig)]
pub struct XfaConfig<'a> {
    pub symbol: SegmentConfig<'a>,
    pub style: Style,
    pub disabled: bool,
}

impl<'a> RootModuleConfig<'a> for XfaConfig<'a> {
    fn new() -> Self {
        XfaConfig {
            symbol: SegmentConfig::new("xfa"),
            style: Color::Yellow.bold(),
            disabled: false,
        }
    }
}
