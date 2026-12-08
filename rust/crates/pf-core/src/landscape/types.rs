//! Landscape enums. The variant order is frozen: it equals the Java `ordinal()` (bits, packed codes, golden files).

macro_rules! java_enum {
    ($(#[$m:meta])* $name:ident { $($v:ident),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[allow(non_camel_case_types)]
        #[repr(u8)]
        pub enum $name { $($v),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$v),+];

            #[inline]
            pub fn ordinal(self) -> usize {
                self as usize
            }

            /// Value by ordinal (panics on an invalid one, like `values()[i]`).
            #[inline]
            pub fn of(i: usize) -> $name {
                Self::ALL[i]
            }

            /// Java constant name.
            pub fn name(self) -> &'static str {
                match self { $($name::$v => stringify!($v)),+ }
            }

            /// Value by Java constant name.
            pub fn from_name(s: &str) -> Option<$name> {
                match s { $(stringify!($v) => Some($name::$v),)+ _ => None }
            }
        }
    };
}
pub(crate) use java_enum;

java_enum!(
    /// Landscape type.
    LandscapeType { OUTWASH_PLAIN, MORAINE_PLATEAU, OLD_GLACIAL_PLAIN, FOOTHILLS, BESKIDS, COASTLAND, SEA, TATRA, PODHALE }
);

java_enum!(
    /// Belt of a landscape type.
    Belt { SEA, LOWLAND, FOOTHILLS, MOUNTAINS }
);

impl LandscapeType {
    pub fn belt(self) -> Belt {
        use LandscapeType::*;
        match self {
            OUTWASH_PLAIN | MORAINE_PLATEAU | OLD_GLACIAL_PLAIN | COASTLAND => Belt::LOWLAND,
            FOOTHILLS | PODHALE => Belt::FOOTHILLS,
            BESKIDS | TATRA => Belt::MOUNTAINS,
            SEA => Belt::SEA,
        }
    }

    pub fn default_substrate(self) -> Substrate {
        use LandscapeType::*;
        match self {
            OUTWASH_PLAIN | COASTLAND | SEA => Substrate::SAND,
            MORAINE_PLATEAU | OLD_GLACIAL_PLAIN => Substrate::GLACIAL_TILL,
            FOOTHILLS | BESKIDS | TATRA | PODHALE => Substrate::FLYSCH,
        }
    }

    pub fn is_lowland(self) -> bool {
        self.belt() == Belt::LOWLAND
    }

    pub fn is_young_glacial(self) -> bool {
        matches!(self, LandscapeType::OUTWASH_PLAIN | LandscapeType::MORAINE_PLATEAU)
    }

    pub fn is_region_type(self) -> bool {
        !matches!(self, LandscapeType::COASTLAND | LandscapeType::SEA) && !self.is_tatra()
    }

    pub fn is_tatra(self) -> bool {
        matches!(self, LandscapeType::TATRA | LandscapeType::PODHALE)
    }
}

java_enum!(
    /// Surface deposit.
    Substrate { SAND, BEACH_SAND, GLACIAL_TILL, ALLUVIUM, RIVERBED, LAKE_MUD, PEAT, FLYSCH, GRANITE, CRYSTALLINE, LIMESTONE, DOLOMITE }
);

impl Substrate {
    pub fn is_tatra_rock(self) -> bool {
        matches!(self, Substrate::GRANITE | Substrate::CRYSTALLINE | Substrate::LIMESTONE | Substrate::DOLOMITE)
    }
}

java_enum!(
    /// Kind of water in a column.
    WaterKind { NONE, RIVER, LAKE, KETTLE, OXBOW, SEA, TARN }
);

impl WaterKind {
    pub fn is_lake(self) -> bool {
        matches!(self, WaterKind::LAKE | WaterKind::KETTLE | WaterKind::OXBOW | WaterKind::TARN)
    }
}

java_enum!(
    /// Landforms.
    Landform {
        INLAND_DUNES, END_MORAINE, TUNNEL_VALLEY, TUNNEL_VALLEY_LAKE, KETTLE_POND, KETTLE_BOG, RIVER, VALLEY_FLOOR,
        VALLEY_SLOPE, RIDGE, SUMMIT, MOUNTAIN_PASS, MOUNTAIN_VALLEY, LOWER_MONTANE, UPPER_MONTANE, STREAM, HEADWATERS,
        OXBOW_LAKE, RIVER_MOUTH, BEACH, CLIFF, COASTAL_DUNES, LAGOON, CIRQUE, U_VALLEY, TARN, PINNACLE, GULLY, SCREE,
        MORAINE,
    }
);

impl Landform {
    /// Landforms recognised in `LandscapeModel.sample`, in a fixed order.
    pub const FROM_SAMPLE: &'static [Landform] = &[
        Landform::INLAND_DUNES, Landform::END_MORAINE, Landform::RIDGE, Landform::MOUNTAIN_VALLEY, Landform::BEACH,
        Landform::COASTAL_DUNES, Landform::CLIFF, Landform::HEADWATERS, Landform::CIRQUE, Landform::U_VALLEY,
        Landform::TARN, Landform::PINNACLE, Landform::GULLY, Landform::SCREE, Landform::MORAINE,
    ];

    /// Bit of the landform in `Terrain::landform_bits`.
    #[inline]
    pub fn bit(self) -> i32 {
        1 << self.ordinal()
    }
}

java_enum!(
    /// Part of the Tatra complex.
    TatraPart {
        NONE, WESTERN_TATRA, HIGH_TATRA, BELIANSKE_TATRA, REGLE, SUBTATRA_TROUGH, GUBALOWKA_FOOTHILLS, PODHALE_BASIN,
        SOUTH_FOOT, FORELAND,
    }
);

impl TatraPart {
    pub fn massif(self) -> bool {
        matches!(self, TatraPart::WESTERN_TATRA | TatraPart::HIGH_TATRA | TatraPart::BELIANSKE_TATRA | TatraPart::REGLE)
    }

    pub fn high(self) -> bool {
        matches!(self, TatraPart::HIGH_TATRA | TatraPart::BELIANSKE_TATRA)
    }
}
