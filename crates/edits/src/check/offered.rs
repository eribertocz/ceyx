//! What this Ceyx has of what a definition may use (CON-2.9, CON-12.12).

use ceyx_contracts::generated::PanelType;

/// What this Ceyx has: what `ceyx.capabilities` lists, and the design defaults of CON-36.8.
#[derive(Clone, Copy, Debug)]
pub(super) struct Offered {
    /// The types of panel (`panel_types`).
    pub(super) panel_types: &'static [PanelType],
    /// The newest set of design defaults; every set from 1 to it is available.
    pub(super) design_defaults: i64,
    /// The palettes (`palettes`).
    pub(super) palettes: &'static [&'static str],
    /// The typefaces (`typefaces`).
    pub(super) typefaces: &'static [&'static str],
}

impl Default for Offered {
    /// What 0.5.0 has: the KPI card and set 1 of the design defaults. The palettes enter with 0.6.0
    /// and the typefaces with 0.7.0. The administrator's list of link hosts, empty until 0.10.0,
    /// is not here: every link to an address is off it.
    fn default() -> Self {
        Self {
            panel_types: &[PanelType::Kpi],
            design_defaults: 1,
            palettes: &[],
            typefaces: &[],
        }
    }
}
