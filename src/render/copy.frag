#version 330 core
in vec2 uv;
uniform sampler2D scene_tex;
out vec4 frag;

void main() {
    frag = vec4(texture(scene_tex, uv).rgb, 1.);
}
