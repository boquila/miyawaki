#version 330 core
#ifdef GL_ARB_sample_shading
#extension GL_ARB_sample_shading : enable
#endif
uniform mat4 inverse_vp;
uniform mat4 light;
uniform sampler2DShadow depth_tex;
uniform bool walk;
uniform vec3 eye;
uniform vec3 sun;
uniform float warmth;
uniform int season; // Southern spring through winter
uniform int pass;
out vec4 frag;

// All render targets have a single level. Use textureLod at level 0 so
// samples inside masks and depth-dependent branches need no derivatives.
float saturate(float x) { return clamp(x, 0., 1.); }
float luminance(vec3 c) { return dot(c, vec3(.2126, .7152, .0722)); }
float interleavedNoise() {
    return fract(52.9829189 * fract(dot(floor(gl_FragCoord.xy), vec2(.06711056,.00583715))));
}
vec3 sunTint() {
    vec3 noon = season == 3 ? vec3(1.,.98,.93) :
                season == 2 ? vec3(1.,.89,.72) : vec3(1.,.96,.85);
    return mix(noon, vec3(1.,.54,.20), warmth);
}

// The meshes store display-referred colors. Decode once, light and resolve in
// linear space, then apply the same film curve for both graphics presets.
vec3 linearColor(vec3 c) {
    return pow(max(c, vec3(0.)), vec3(2.2));
}
vec3 displayColor(vec3 c) {
    vec3 x = max(c, vec3(0.)) * (.61 + .08 * warmth);
    vec3 film = (x * (2.51 * x + .03)) / (x * (2.43 * x + .59) + .14);
    return pow(clamp(film, vec3(0.), vec3(1.)), vec3(1. / 2.2));
}
