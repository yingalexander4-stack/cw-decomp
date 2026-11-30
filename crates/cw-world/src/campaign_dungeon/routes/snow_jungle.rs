//! Route boundaries for the snow forts, jungle temples and flood works.
use super::Style;

pub(super) fn style(site: usize, variant: usize) -> Option<Style> {
    Some(match (site, variant) {
        // The mountain road uses frostbound retaining walls. At the other pass
        // sites, the open ice crossing, village lanes and log roads stay open.
        (6, 0) => Style::Ice,
        // Timber screens carry the main hall into the wings. The burnt hall
        // survives in fragments, and the prison has its own barred runs.
        (7, 0) => Style::Timber,
        (7, 2) => Style::Rubble,
        (7, 3) => Style::Iron,
        // Ice parapets on the high spans, stone curtain walls at the keep
        // and a stone balustrade on the approach to the observatory.
        (8, 0 | 1) => Style::Ice,
        (8, 2 | 3) => Style::Masonry,
        // The headgates already have timber piles and shutter boards.
        (9, 3) => Style::Timber,
        // Retain the ceremonial approach at the temple and raised causeway.
        // The cenote galleries instead follow a broken limestone rim.
        (10, 0 | 2) => Style::Masonry,
        (10, 1) => Style::Rubble,
        // The palace terraces and elephant court share the local golden stone.
        // Market City keeps its converging avenues and open side streets.
        (11, 0 | 2 | 3) => Style::Sandstone,
        _ => return None,
    })
}
