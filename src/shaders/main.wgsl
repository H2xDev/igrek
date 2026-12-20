// Hello triangle

struct ObjectData {
	model: mat4x4<f32>,
}

// @group(0) @binding(0) var<storage, read> object_data: ObjectData;

const vertices: array<vec2<f32>, 3> = array<vec2<f32>, 3>(
	vec2<f32>(0.0, 0.5),
	vec2<f32>(-0.5, -0.5),
	vec2<f32>(0.5, -0.5)
);

const colors: array<vec3<f32>, 3> = array<vec3<f32>, 3>(
	vec3<f32>(1.0, 0.0, 0.0), // Red
	vec3<f32>(0.0, 1.0, 0.0), // Green
	vec3<f32>(0.0, 0.0, 1.0)  // Blue
);

struct VertexOutput {
	@builtin(position) position: vec4<f32>,
	@location(0) color: vec3<f32>,
}

@vertex
fn vertex_main(
	@builtin(vertex_index) vertex_index: u32,
	@location(0) position: vec3<f32>,
) -> VertexOutput {
	let triangle_position = vertices[vertex_index];
	return VertexOutput(
		vec4<f32>(triangle_position, 0.0, 1.0),
		colors[vertex_index]
	);
}

@fragment
fn fragment_main(
	@builtin(position) pos: vec4<f32>, 
	@location(0) color: vec3<f32>
) -> @location(0) vec4<f32> {
	return vec4<f32>(color, 1.0);
}

