struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) shape: vec4<f32>,
    @location(1) @interpolate(flat) fade: vec4<f32>,
    @location(2) @interpolate(flat) clip: vec4<f32>,
};
@group(0) @binding(0) var group_image: texture_2d<f32>;
@vertex fn vs_main(
    @location(0) shape: vec4<f32>,
    @location(1) fade: vec4<f32>,
    @location(2) clip: vec4<f32>,
    @location(3) unused: vec2<f32>,
    @builtin(vertex_index) index: u32,
) -> VertexOutput {
    let positions = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    return VertexOutput(vec4(positions[index], 0.0, 1.0), shape, fade, clip);
}
fn box_distance(pixel: vec2<f32>, bounds: vec4<f32>) -> f32 {
    let half_bounds = bounds.zw * 0.5;
    let relative = abs(pixel - (bounds.xy + half_bounds)) - half_bounds;
    return length(max(relative, vec2(0.0))) + min(max(relative.x, relative.y), 0.0);
}
@fragment fn fs_main(vertex: VertexOutput) -> @location(0) vec4<f32> {
    let p = vertex.position.xy;
    let clip_mask = 1.0 - smoothstep(-0.5, 0.5, max(box_distance(p, vertex.shape), box_distance(p, vertex.clip)));
    let ml = select(1.0, clamp((p.x - vertex.shape.x) / vertex.fade.x, 0.0, 1.0), vertex.fade.x > 0.0);
    let mr = select(1.0, clamp((vertex.shape.x + vertex.shape.z - p.x) / vertex.fade.y, 0.0, 1.0), vertex.fade.y > 0.0);
    let mt = select(1.0, clamp((p.y - vertex.shape.y) / vertex.fade.z, 0.0, 1.0), vertex.fade.z > 0.0);
    let mb = select(1.0, clamp((vertex.shape.y + vertex.shape.w - p.y) / vertex.fade.w, 0.0, 1.0), vertex.fade.w > 0.0);
    let mask = clip_mask * ml * mr * mt * mb;
    return textureLoad(group_image, vec2<i32>(vertex.position.xy), 0) * mask;
}
