//! Coastal routes follow the dock or stay inside the ship. The volcanic sites
//! favour cut rock in the outer works and forged iron in the fortified wards.
use super::Style;

pub(super) fn style(site: usize, variant: usize) -> Option<Style> {
    Some(match (site, variant) {
        (12, 0) => Style::Masonry, // lighthouse breakwater
        (13, 0 | 2) => Style::Timber, // bulwarks along the galleon and lashed flotilla
        (13, 3) => Style::Palisade, // corsair boarding walks and stockade
        (14, 0 | 3) => Style::Reef, // sea-worn tidal courts and drowned sanctuary
        (14, 2) => Style::Masonry, // aqueduct parapets and sluices
        (15, 0) | (16, 0) => Style::Basalt, // ash tower terraces and cut mine galleries
        (16, 3) | (17, 0 | 1) => Style::Iron, // furnace bays, citadel wards and chain bridges
        (17, 2) => Style::Basalt, // volcanic arena pit walls
        (17, 3) => Style::Masonry, // cathedral processional aisle and transepts
        // The fishing and forge settlements, exposed wreck, sulfur wells and
        // industrial railway yard are among the sites with freely chosen approaches.
        _ => return None,
    })
}
