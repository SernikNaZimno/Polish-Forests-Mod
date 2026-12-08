//! `Species`: tree and shrub species (placed feature identifiers and range rules). Four species have a flag in the
//! habitat code: beech, fir, native spruce and hornbeam. New constants only at the end.

crate::landscape::types::java_enum!(
    /// Tree or shrub species.
    Species {
        SCOTS_PINE,
        SPRUCE,
        FIR,
        BIRCH,
        OAK,
        BEECH,
        HORNBEAM,
        LINDEN,
        ASH,
        ELM,
        NORWAY_MAPLE,
        SYCAMORE_MAPLE,
        BLACK_ALDER,
        GRAY_ALDER,
        WHITE_WILLOW,
        POPLAR,
        ROWAN,
        // Sessile oak (range separate from pedunculate oak).
        SESSILE_OAK,
        LARCH,
        YEW,
        DWARF_MOUNTAIN_PINE,
        OSIER,
        HAZEL,
        JUNIPER,
        IVY,
        // Alder buckthorn, Frangula alnus (step V9).
        ALDER_BUCKTHORN,
        // Bird cherry, Prunus padus (step F2).
        BIRD_CHERRY,
        // Swiss stone pine, Pinus cembra (step TT4).
        STONE_PINE,
    }
);

impl Species {
    /// Species flags in the habitat code: bit 0 beech, 1 fir, 2 native spruce, 3 hornbeam.
    pub const FLAG_BEECH: i32 = 1;
    pub const FLAG_FIR: i32 = 1 << 1;
    pub const FLAG_SPRUCE: i32 = 1 << 2;
    pub const FLAG_HORNBEAM: i32 = 1 << 3;

    /// (id, shrub, flag bit) as in the Java constructor.
    fn data(self) -> (&'static str, bool, i32) {
        use Species::*;
        match self {
            SCOTS_PINE => ("scots_pine", false, -1),
            SPRUCE => ("spruce", false, 2),
            FIR => ("fir", false, 1),
            BIRCH => ("birch", false, -1),
            OAK => ("oak", false, -1),
            BEECH => ("beech", false, 0),
            HORNBEAM => ("hornbeam", false, 3),
            LINDEN => ("linden", false, -1),
            ASH => ("ash", false, -1),
            ELM => ("elm", false, -1),
            NORWAY_MAPLE => ("norway_maple", false, -1),
            SYCAMORE_MAPLE => ("sycamore_maple", false, -1),
            BLACK_ALDER => ("black_alder", false, -1),
            GRAY_ALDER => ("gray_alder", false, -1),
            WHITE_WILLOW => ("white_willow", false, -1),
            POPLAR => ("poplar", false, -1),
            ROWAN => ("rowan", false, -1),
            SESSILE_OAK => ("sessile_oak", false, -1),
            LARCH => ("larch", false, -1),
            YEW => ("yew", false, -1),
            DWARF_MOUNTAIN_PINE => ("dwarf_mountain_pine", true, -1),
            OSIER => ("osier", true, -1),
            HAZEL => ("hazel", true, -1),
            JUNIPER => ("juniper", true, -1),
            IVY => ("ivy", true, -1),
            ALDER_BUCKTHORN => ("alder_buckthorn", true, -1),
            BIRD_CHERRY => ("bird_cherry", true, -1),
            STONE_PINE => ("stone_pine", false, -1),
        }
    }

    pub fn id(self) -> &'static str {
        self.data().0
    }

    /// Path of the placeholder tree of M2 (decision PW-3): `tree_substitute/<id>`; for a shrub its [`Species::path`].
    pub fn substitute_path(self) -> String {
        if self.shrub() { self.path() } else { format!("tree_substitute/{}", self.id()) }
    }

    /// Whether the species is a shrub (`shrub/<id>`).
    pub fn shrub(self) -> bool {
        self.data().1
    }

    /// Placed feature path: `tree/<id>` or `shrub/<id>`.
    pub fn path(self) -> String {
        format!("{}{}", if self.shrub() { "shrub/" } else { "tree/" }, self.id())
    }

    /// Flag mask in the habitat code, or 0 when the species has no flag.
    pub fn flag(self) -> i32 {
        let bit = self.data().2;
        if bit < 0 { 0 } else { 1 << bit }
    }
}
