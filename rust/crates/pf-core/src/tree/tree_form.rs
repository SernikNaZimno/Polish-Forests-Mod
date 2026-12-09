//! `TreeForm` (the growth form of a tree by its site, step F4) and `TreeSize` (the size factors of step S1): the data
//! and logic of the Java records without their Mojang codecs.

crate::landscape::types::java_enum!(
    /// The growth forms; their lower-case names stand in the configured features, so new forms only at the end.
    TreeFormKind { NORMAL, STUNTED, SLENDER, WINDSWEPT, MULTI_STEM, MONTANE, DWARF, SOLITARY }
);

/// Factors of a form: height, dbh, crown, ratio, split, lean, wobble, stool, windward.
const KIND: [[f32; 9]; 8] = [
    [1.0, 1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
    [0.52, 0.55, 0.8, 0.22, 0.52, 1.3, 0.4, 0.0, 0.0],
    [0.72, 0.62, 0.72, 0.0, 0.72, 0.0, 0.0, 0.0, 0.0],
    [0.5, 0.75, 1.0, 0.18, 0.5, 1.4, 0.15, 0.0, 0.3],
    [0.78, 0.6, 0.85, 0.08, 0.78, 0.5, 0.2, 0.7, 0.0],
    [0.82, 0.86, 0.62, 0.12, 0.82, 0.0, 0.0, 0.0, 0.0],
    [0.36, 0.5, 0.72, 0.3, 0.36, 0.7, 0.3, 0.0, 0.0],
    [0.9, 1.2, 1.2, 0.25, 0.5, 0.0, 0.0, 0.0, 0.0],
];

impl TreeFormKind {
    /// Factor of the height.
    pub fn height(self) -> f32 {
        KIND[self.ordinal()][0]
    }

    /// Factor of the breast-height diameter.
    pub fn dbh(self) -> f32 {
        KIND[self.ordinal()][1]
    }

    /// Factor of the crown radius.
    pub fn crown(self) -> f32 {
        KIND[self.ordinal()][2]
    }

    /// Crown ratio added.
    pub fn ratio(self) -> f32 {
        KIND[self.ordinal()][3]
    }

    /// Factor of the height of the layer split surfaces of a stand of trees of this form.
    pub fn split(self) -> f32 {
        KIND[self.ordinal()][4]
    }

    /// Least lean of the trunk top (blocks; 0: the species' own).
    pub fn lean(self) -> f32 {
        KIND[self.ordinal()][5]
    }

    /// Wobble of the trunk (blocks; 0: the species' own).
    pub fn wobble(self) -> f32 {
        KIND[self.ordinal()][6]
    }

    /// Least chance of a stool of two or three stems (0: the species' own).
    pub fn stool(self) -> f32 {
        KIND[self.ordinal()][7]
    }

    /// Crown envelope on the windward side as a share of the lee side (0: no banner crown).
    pub fn windward(self) -> f32 {
        KIND[self.ordinal()][8]
    }

    /// The lower-case name of the configured features.
    pub fn id(self) -> String {
        self.name().to_lowercase()
    }

    /// The form of a lower-case name (`TreeForm.KIND_CODEC`).
    pub fn from_id(id: &str) -> Option<TreeFormKind> {
        Self::ALL.iter().copied().find(|k| k.id() == id)
    }
}

/// The growth form of a tree: the kind and, for [`TreeFormKind::WINDSWEPT`], the azimuth of the lee side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreeForm {
    kind: TreeFormKind,
    lee_azimuth: f32,
}

impl TreeForm {
    /// The planner's own tree.
    pub const NORMAL: TreeForm = TreeForm { kind: TreeFormKind::NORMAL, lee_azimuth: 0.0 };

    /// A form (the lee azimuth is kept for the windswept form only, as the Java record's constructor does).
    pub fn new(kind: TreeFormKind, lee_azimuth: f32) -> Self {
        TreeForm { kind, lee_azimuth: if kind == TreeFormKind::WINDSWEPT { lee_azimuth } else { 0.0 } }
    }

    /// The form of a kind (the lee of a windswept tree: east until [`TreeForm::toward`]).
    pub fn of(kind: TreeFormKind) -> Self {
        TreeForm::new(kind, 0.0)
    }

    pub fn kind(&self) -> TreeFormKind {
        self.kind
    }

    pub fn lee_azimuth(&self) -> f32 {
        self.lee_azimuth
    }

    /// Whether this is the planner's own tree.
    pub fn normal(&self) -> bool {
        self.kind == TreeFormKind::NORMAL
    }

    /// This form with the lee side towards an azimuth (radians); the same form for the forms without a lee side.
    pub fn toward(&self, azimuth: f64) -> Self {
        if self.kind == TreeFormKind::WINDSWEPT { TreeForm::new(self.kind, azimuth as f32) } else { *self }
    }
}

/// Factors of the planner's size of a tree (step S1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreeSize {
    pub height: f32,
    pub dbh: f32,
    pub crown: f32,
}

impl TreeSize {
    /// The planner's own size.
    pub const ONE: TreeSize = TreeSize { height: 1.0, dbh: 1.0, crown: 1.0 };

    /// Factors (panics unless all are positive, as the Java record throws).
    pub fn new(height: f32, dbh: f32, crown: f32) -> Self {
        assert!(height > 0.0 && dbh > 0.0 && crown > 0.0, "tree size factors must be positive: {height}, {dbh}, {crown}");
        TreeSize { height, dbh, crown }
    }

    /// Whether this is the planner's own size.
    pub fn one(&self) -> bool {
        *self == Self::ONE
    }
}
