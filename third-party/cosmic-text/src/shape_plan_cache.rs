#[cfg(not(feature = "std"))]
use hashbrown::hash_map::Entry;
#[cfg(feature = "std")]
use std::collections::hash_map::Entry;

use crate::{Font, HashMap};

/// Key for caching shape plans.
#[derive(Debug, Hash, PartialEq, Eq)]
struct ShapePlanKey {
    font_id: fontdb::ID,
    direction: rustybuzz::Direction,
    script: rustybuzz::Script,
    language: Option<rustybuzz::Language>,
    tracked: bool,
    no_ligatures: bool,
}

/// A helper structure for caching rustybuzz shape plans.
#[derive(Default)]
pub struct ShapePlanCache(HashMap<ShapePlanKey, rustybuzz::ShapePlan>);

impl ShapePlanCache {
    pub(crate) fn get_for_spacing(
        &mut self,
        font: &Font,
        buffer: &rustybuzz::UnicodeBuffer,
        tracked: bool,
        no_ligatures: bool,
    ) -> &rustybuzz::ShapePlan {
        let key = ShapePlanKey {
            font_id: font.id(),
            direction: buffer.direction(),
            script: buffer.script(),
            language: buffer.language(),
            tracked,
            no_ligatures,
        };
        match self.0.entry(key) {
            Entry::Occupied(occ) => occ.into_mut(),
            Entry::Vacant(vac) => {
                let ShapePlanKey {
                    direction,
                    script,
                    language,
                    ..
                } = vac.key();
                // Required shaping features stay enabled. Optional ligatures would
                // prevent even spacing between their constituent letters.
                let no_optional_ligatures = [*b"liga", *b"clig", *b"dlig", *b"hlig"].map(|tag| {
                    rustybuzz::Feature::new(rustybuzz::ttf_parser::Tag::from_bytes(&tag), 0, ..)
                });
                // Disabling ligatures explicitly also disables contextual alternates
                // (`calt`) used by coding fonts such as JetBrains Mono / Fira Code.
                let no_all_ligatures =
                    [*b"liga", *b"clig", *b"dlig", *b"hlig", *b"calt"].map(|tag| {
                        rustybuzz::Feature::new(rustybuzz::ttf_parser::Tag::from_bytes(&tag), 0, ..)
                    });
                let features = if no_ligatures {
                    no_all_ligatures.as_slice()
                } else if tracked {
                    no_optional_ligatures.as_slice()
                } else {
                    &[]
                };
                let plan = rustybuzz::ShapePlan::new(
                    font.rustybuzz(),
                    *direction,
                    Some(*script),
                    language.as_ref(),
                    features,
                );
                vac.insert(plan)
            }
        }
    }
}

impl core::fmt::Debug for ShapePlanCache {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("ShapePlanCache").finish()
    }
}
