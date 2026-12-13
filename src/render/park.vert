#version 330 core
layout(location=0) in vec3 position;
layout(location=1) in vec3 rgb;
uniform mat4 view_proj;
uniform mat4 light;
uniform int pass;
out vec3 world;
out vec3 color;
out vec2 screen;
out vec3 shadow_uv;
void main(){
    color=rgb*1.25;
    world=position;
    shadow_uv=(light*vec4(position,1.)).xyz*.5+.5;
    if(pass==0){
        gl_Position=light*vec4(position,1.);
    }else if(pass==1){
        screen=vec2(gl_VertexID==1?3.:-1.,gl_VertexID==2?3.:-1.);
        gl_Position=vec4(screen,1.,1.);
    }else{
        gl_Position=view_proj*vec4(position,1.);
    }
}
