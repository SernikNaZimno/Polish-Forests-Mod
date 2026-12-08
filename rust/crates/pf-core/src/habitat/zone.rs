//! `Zone`: zones narrower than about 12 m (Z4), a habitat field at block resolution independent of the biome.
//! At most 32 entries (5 bits of the code); the order is frozen, new ones go at the end only.

crate::landscape::types::java_enum!(
    /// Zone of a column (docs/03-m2-biomy.md §4–§5).
    Zone {
        NONE,
        // River or stream channel (water).
        CHANNEL,
        // Pondweeds in water 1.5–5 m deep.
        SUBMERGED_PLANTS,
        // Water lilies and yellow water lilies in water 0.8–3 m deep.
        FLOATING_LEAVED_PLANTS,
        // Reedbed in water up to 1.5 m deep, in a belt narrower than the biome.
        REEDBED,
        // Sedge and reed canary grass reedbed on the shore (h ≤ 0.3).
        SHORE_REEDBED,
        // Point bar on the convex bank of a large river.
        POINT_BAR,
        // Riverside willow scrub.
        WILLOW_SCRUB,
        // Herb fringe behind the willow scrub and in gaps of the riparian forest.
        HERB_FRINGE,
        // Tall herbs on the bank of a small river.
        TALL_HERBS,
        // White and crack willow by a wider small river on sand.
        RIVERSIDE_WILLOWS,
        // Willow carr at the edge of an alder carr.
        WILLOW_CARR,
        // Gravel bar of a mountain stream.
        GRAVEL_BAR,
        // Streamside tall herbs high in the mountains and in narrow valleys.
        MONTANE_TALL_HERBS,
        // Spring area.
        SPRING_AREA,
        // Floating mat of a dystrophic lake.
        FLOATING_MAT,
        // Belt of alder or birch by a lobelia lake.
        SHORE_ALDERS,
        // Strandline on the dry beach.
        STRANDLINE,
        // Embryo dune.
        EMBRYO_DUNE,
        // Active cliff face (bare till).
        CLIFF_FACE,
        // Cliff top: scrub without trees.
        CLIFF_TOP,
        // The last meters below the timberline: stunted spruces.
        TIMBERLINE,
        // PRESENT_DAY mode: a row of alders along a class B watercourse.
        TREE_ROW,
        // Step TT2: bare rock of the Tatra walls, ridges and pinnacles.
        BARE_ROCK,
        // Step TT2: Tatra scree (a scree cone at a gully mouth).
        SCREE,
        // Step TT2: a perennial snow patch in a north-facing gully or cirque high in the Tatras.
        SNOW_PATCH,
    }
);

impl Zone {
    /// Lower-case constant name.
    pub fn id(self) -> String {
        self.name().to_ascii_lowercase()
    }
}
