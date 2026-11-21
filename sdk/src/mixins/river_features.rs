fn river_features(
    data: &Arc<GeneratorData>,
    seed: i64,
    region: &mut [ProtoChunk; 9],
) -> std::ops::ControlFlow<Result<(), GeneratorError>> {
    std::ops::ControlFlow::Break(tectonic_decoration::decorate(data, seed, region))
}
