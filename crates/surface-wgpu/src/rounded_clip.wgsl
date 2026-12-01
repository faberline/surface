struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) shape: vec4<f32>,
    @location(1) @interpolate(flat) clip: vec4<f32>,
    @location(2) @interpolate(flat) radius: f32,
};
@group(0) @binding(0) var group_image: texture_2d<f32>;
@vertex fn vs_main(@location(0) shape: vec4<f32>, @location(1) unused: vec4<f32>, @location(2) clip: vec4<f32>, @location(3) radius_opacity: vec2<f32>, @builtin(vertex_index) index: u32) -> VertexOutput {
    let positions = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    return VertexOutput(vec4(positions[index], 0.0, 1.0), shape, clip, radius_opacity.x);
}
fn distance(pixel: vec2<f32>, bounds: vec4<f32>, radius: f32) -> f32 {
    let half_bounds = bounds.zw * 0.5;
    let relative = abs(pixel - (bounds.xy + half_bounds)) - half_bounds + vec2(radius);
    return length(max(relative, vec2(0.0))) + min(max(relative.x, relative.y), 0.0) - radius;
}
@fragment fn fs_main(vertex: VertexOutput) -> @location(0) vec4<f32> {
    let mask = 1.0 - smoothstep(-0.5, 0.5, max(distance(vertex.position.xy, vertex.shape, vertex.radius), distance(vertex.position.xy, vertex.clip, 0.0)));
    return textureLoad(group_image, vec2<i32>(vertex.position.xy), 0) * mask;
}
