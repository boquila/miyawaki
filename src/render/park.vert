#version 330 core
layout(location=0) in vec3 position;
layout(location=1) in vec4 rgb;
uniform mat4 view_proj;
uniform mat4 light;
uniform int pass;
uniform vec3 eye;
uniform float breeze;
uniform int season;
uniform int ground_cover;
uniform vec3 sun;
uniform bool walk;
uniform bool shadows;
out vec3 world;
out vec3 rest_position;
out vec3 color;
out vec2 screen;
out vec3 shadow_uv;
flat out float plant;
out vec2 panel_uv;
flat out float panel;

#ifdef STATIC_PLANTS
#define pass 3
#define walk true
#define shadows false
#define breeze 0.
#endif

// GRASS

void main() {
    if (pass == 7) {
        grassVertex();
        return;
    }
    if (pass == 1) {
        screen = vec2(gl_VertexID == 1 ? 3. : -1., gl_VertexID == 2 ? 3. : -1.);
        gl_Position = vec4(screen, 1., 1.);
        return;
    }
    color = rgb.rgb * 1.25;
    // See mesh::Material. Packed red retains nine color bits.
    plant = rgb.a > .5 ? 1. + mod(round(rgb.r * 1023.), 2.) : 0.;
    world = position;
    rest_position = position;
    if (pass == 2) {
        // Paths precede the loose triangles in terrain::build. Each quad
        // is ABC, CDA. Carry local coordinates around curved boardwalks.
        int k = gl_VertexID % 6;
        panel_uv = vec2(k >= 1 && k <= 3, k >= 2 && k <= 4);
        panel = float(gl_VertexID / 6);
    }
    if ((pass == 3 || pass == 4) && walk && plant > .5 && breeze != 0.) {
        // One continuous displacement field keeps branch junctions together.
        // Taper to zero at the roots and in the distant LOD transition.
        float h = max(0., world.y);
        float gust = sin(dot(world.xz, vec2(.52, .31)) - 1.3 * breeze + h * .31);
        float wave = sin(dot(world.xz, vec2(1.7,-.8)) - 2.3 * breeze + h * .67);
        float flex = (.006 * min(h, 6.) + .009 * smoothstep(0., .6, h))
                   * (1. - smoothstep(22., 44., distance(eye.xz, world.xz)));
        world.xz += vec2(gust + .34 * wave, .44 * gust - .41 * wave) * flex;
    }
    // Sample the cached shadow in the same rest pose that produced it.
    // A swaying leaf then carries its self-shadow without a new sun pass.
    vec4 projected = shadows ? light * vec4(rest_position, 1.) : vec4(0.);
    shadow_uv = projected.xyz * .5 + .5;
    gl_Position = pass == 0 ? projected : view_proj * vec4(world, 1.);
}
