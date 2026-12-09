// HEAD helper of [[injection]] "generator" (cancellable): Break(result) returns our generator (or the error of a
// "Poland" world whose settings or blocks are wrong) from OverworldGenerator::for_world_with_settings; Continue runs
// the vanilla body. The helper's exact return contract for a cancellable HEAD on a value-returning target is
// horizon-mixins' (assumed: ControlFlow<return type>); stage-check.sh compiles the same call inline.
fn generator(
    data: &std::sync::Arc<crate::worldgen::generator::GeneratorData>,
    seed: i64,
    preset: &str,
    dimension: &str,
    with_structures: bool,
    saved_stem: Option<&serde_json::Value>,
) -> std::ops::ControlFlow<
    Result<crate::worldgen::generator::OverworldGenerator, crate::worldgen::generator::GeneratorError>,
> {
    crate::worldgen::generator::polish_forests::hook(data, seed, preset, dimension, with_structures, saved_stem)
}
