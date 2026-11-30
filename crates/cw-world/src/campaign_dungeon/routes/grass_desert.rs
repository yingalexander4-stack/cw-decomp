//! Keep the introductory hill watches and exposed quarries freely explorable.
//! Defended compounds and buried sites have approaches their occupants would
//! plausibly have enclosed.
use super::Style;

pub(super) fn style(site: usize, variant: usize) -> Option<Style> {
    Some(match (site, variant) {
        // The stockade and siege works separate their working yards with timber.
        (1, 0 | 3) => Style::Palisade,
        (2, 1) => Style::Timber, // Timber parapets between the bridge islands.
        (2, 0 | 2 | 3) => Style::Masonry, // Castle wards and abbey cloisters.
        (3, 2) => Style::Sandstone, // Caravanserai customs and loading courts.
        (3, 3) => Style::Rubble, // Rock-cut approaches below the cliff chapels.
        (4, 0) => Style::Masonry, // Lined burial passages.
        (4, 3) => Style::Rubble, // Undressed rock between the brood chambers.
        (5, 0..=2) => Style::Sandstone, // The intact pyramid galleries.
        (5, 3) => Style::Rubble, // Collapsed galleries on the exposed face.
        _ => return None,
    })
}
