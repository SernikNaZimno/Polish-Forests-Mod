//! A real "Poland" world (gameplay scale, a fixed seed): the chunk plan's block runs give the same blocks as the
//! surface plan block by block, and the quart biome is the classifier's biome at the quart centre.

use pf_core::habitat::Habitat;
use pf_core::surface::Material;
use pf_horizon_place::biomes::{self, BiomeIds};
use pf_horizon_place::columns::{column_materials, column_runs, surface_column};
use pf_horizon_place::settings::PolandSettings;
use pf_horizon_place::world::PolandWorld;

#[test]
fn runs_match_the_surface_plan_and_quarts_match_the_classifier() {
    let world = PolandWorld::new(20_261_209, PolandSettings::PRESET_GAMEPLAY);
    // The vanilla overworld's build range: what a world without the tall-world data pack has.
    let (min_y, max_y) = (-64, 319);
    for (cx, cz) in [(0, 0), (37, -12), (-250, 410)] {
        let plan = world.chunk(cx, cz, min_y, max_y);
        let bounds = plan.surface.rock_bounds();
        for i in [0usize, 17, 136, 255] {
            let runs = column_runs(&plan.surface, &bounds, i, min_y, max_y);
            let mut expanded: Vec<(i32, Material)> = Vec::new();
            for r in &runs {
                assert!(r.len > 0 && r.material != Material::AIR);
                for y in (r.bottom()..=r.top).rev() {
                    expanded.push((y, r.material));
                }
            }
            let plain: Vec<(i32, Material)> =
                column_materials(&plan.surface, i, min_y, max_y).into_iter().filter(|(_, m)| *m != Material::AIR).collect();
            assert_eq!(expanded, plain, "chunk {cx},{cz} column {i}");
            let s = surface_column(&plan.surface, i, max_y);
            assert_eq!(s.height, plan.surface.top(i).min(max_y) + 1);
            assert_ne!(s.top, Material::AIR);
        }
        let (qx, qz) = (cx * 4 + 1, cz * 4 + 2);
        let (x, z) = (biomes::quart_center(qx), biomes::quart_center(qz));
        let code = world.code(&world.sample(x, z), x, z);
        assert_eq!(world.quart_biome(qx, qz), Habitat::biome(code));
        assert_eq!(world.quart_biome(qx, qz), Habitat::biome(code), "cached answer");
        assert!(biomes::possible(BiomeIds::VanillaStandIn).contains(&biomes::of_code(code, BiomeIds::VanillaStandIn)));
    }
}
