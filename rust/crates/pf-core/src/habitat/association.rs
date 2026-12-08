//! `Association`: variant within a biome (association, subassociation, form). At most 32 entries; the order is
//! frozen, new ones go at the end only.

crate::landscape::types::java_enum!(
    /// Association of a column, read by the tree stand and ground layer palettes and by fauna.
    Association {
        TYPICAL,
        // White willow riparian forest, Salicetum albae.
        SALICETUM_ALBAE,
        // White poplar riparian forest, Populetum albae.
        POPULETUM_ALBAE,
        // Submontane ash riparian forest, Carici remotae-Fraxinetum.
        CARICI_REMOTAE_FRAXINETUM,
        // Spring-fed riparian forest (cardaminetosum amarae).
        SPRING_FED,
        // Spring fen (Caltho laetae-Alnetum).
        SPRING_FEN,
        // Sycamore ravine forest on steep rubble (Lunario-Aceretum).
        SYCAMORE_RAVINE_FOREST,
        // Tall-herb communities in gullies of the upper montane belt.
        GULLY_TALL_HERBS,
        // Lower montane fir-spruce forest, Abieti-Piceetum.
        ABIETI_PICEETUM,
        // Acidophilous form (beech forests on poor sites).
        ACIDOPHILOUS,
        // Stunted crowberry pine forest (wind belt).
        STUNTED,
        // Shingle beach below a cliff.
        SHINGLE,
        // Windswept forest behind the cliff edge.
        WINDSWEPT,
        // Slope oak-hornbeam forest on a valley side.
        SLOPE,
        // Willow carr and alder carr by an oxbow lake.
        OXBOW_LAKE,
        // Pine forest on a spit or by a lagoon.
        SPIT,
        // Lobelia lake (oligotrophic, outwash plain).
        LOBELIA_LAKE,
        // Backswamp on the floor of a large valley.
        BACKSWAMP,
        // Step TT3: alpine grassland of the Tatra granite and gneiss (Oreochloo distichae-Juncetum trifidi).
        ALPINE_SILICATE,
        // Step TT3: alpine grassland of the Tatra limestone and dolomite (Seslerion tatrae).
        ALPINE_CALCAREOUS,
        // Step TT3: snowbeds in the north-facing hollows of the alpine belt.
        SNOWBED,
        // Step TT3: rock grasslands of the steep slopes and the pinnacles.
        ROCK_GRASSLAND,
        // Step TT3: upper montane spruce forest on the Tatra limestone (Polysticho-Piceetum).
        POLYSTICHO_PICEETUM,
        // Step TT4: the stone pine series of the Tatra granite and gneiss (Pino cembrae-Piceetum).
        PINO_CEMBRAE_PICEETUM,
        // Step TT4: the Tatra regiel on granite and gneiss on sunny slopes, with larch.
        LARCH_SLOPE,
        // Step DR4-lite: a copse of the open land of the world type "Default + Polish Forests".
        FIELD_COPSE,
        // Step DR4-lite: the spruces of the vanilla grove in the world type "Default + Polish Forests".
        GROVE_SPRUCES,
    }
);
