//! OpenGL compiles these two GLSL stages together for the park and shadow passes.
use super::{HasContext, gl};

/// The caller owns the current GL context for the duration of the link.
pub(super) unsafe fn program(gl: &gl::Context) -> Result<gl::Program, String> {
    unsafe {
        let program = gl.create_program()?;
        for (stage, kind, src) in [
            ("vertex", gl::VERTEX_SHADER, VERTEX),
            ("fragment", gl::FRAGMENT_SHADER, FRAGMENT),
        ] {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(shader, src);
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                let log = gl.get_shader_info_log(shader);
                gl.delete_shader(shader);
                gl.delete_program(program);
                return Err(format!(
                    "OpenGL 3.3 {stage} shader failed to compile: {log}"
                ));
            }
            gl.attach_shader(program, shader);
            gl.delete_shader(shader);
        }
        gl.link_program(program);
        if !gl.get_program_link_status(program) {
            let log = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(format!("Could not link the park shaders: {log}"));
        }
        Ok(program)
    }
}

const VERTEX: &str = r"#version 330 core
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
";

const FRAGMENT: &str = r"#version 330 core
uniform mat4 inverse_vp;
uniform sampler2DShadow depth_tex;
uniform bool walk;
uniform vec3 eye;
uniform float water_time;
uniform mat4 light;
uniform float coverage;
uniform bool laptop;
uniform bool grid;
uniform vec2 site;
uniform float grid_step;
uniform int pass;
uniform int season; // Southern spring through winter
in vec3 world;
in vec3 color;
in vec2 screen;
in vec3 shadow_uv;
out vec4 frag;

float hash(vec2 p){
    vec3 a=fract(vec3(p.xyx)*.1031);
    a+=dot(a,a.yzx+33.33);
    return fract((a.x+a.y)*a.z);
}
float noise(vec2 p){
    vec2 i=floor(p), f=fract(p);
    f=f*f*(3.-2.*f);
    return mix(mix(hash(i),hash(i+vec2(1.,0.)),f.x),
               mix(hash(i+vec2(0.,1.)),hash(i+vec2(1.)),f.x),f.y);
}
vec3 zenithColor(){
    return season==3?vec3(.48,.62,.75):season==2?vec3(.51,.68,.82):vec3(.34,.69,.90);
}
vec3 horizonColor(){
    return season==3?vec3(.93,.95,.97):season==2?vec3(1.,.88,.72):vec3(.96,.96,.88);
}
float ridgeHeight(vec2 ridge,float layer){
    return .10+.14*noise(ridge*4.+layer)+.055*noise(13.*ridge+layer)-.070*layer;
}
vec3 environment(){
    vec4 a=inverse_vp*vec4(screen,-1.,1.);
    vec4 b=inverse_vp*vec4(screen,1.,1.);
    vec3 p=a.xyz/a.w;
    vec3 d=normalize(b.xyz/b.w-p);
    if(walk){
        vec3 zenith=zenithColor();
        vec3 horizon=horizonColor();
        vec3 sky=mix(horizon,zenith,smoothstep(-.07,.72,d.y));
        vec2 cloud=d.xz/(max(.03,d.y)+.08);
        float haze=noise(cloud*1.25)*.66+noise(cloud*3.4)*.24+noise(cloud*8.)*.1;
        sky=mix(sky,vec3(1.),smoothstep(.42,.78,haze)*(season==3?.57:.28));
        if(d.y>.33) return sky;
        vec2 ridge=d.zx/max(length(d.zx),.00001);
        for(int i=0;i<3;i++){
            float s=float(i);
            float h=ridgeHeight(ridge,s)+.025*noise(40.*ridge);
            if(!laptop) h+=.015*noise(91.*ridge+s)+.006*noise(ridge*196.);
            if(d.y>=h) continue;
            vec3 mountain=mix(vec3(.67,.77,.81),vec3(.35,.52,.46),s*.5);
            float fold=noise(34.*ridge+vec2(12.,-8.)*d.y);
            mountain+=.07*(fold-.36);
            float snowline=(season==3?.177:.278)+noise(19.*ridge)*.05+noise(72.*ridge)*.028;
            if(i==0 && d.y>snowline+.022*noise(184.*ridge+22.*d.y))
                mountain=mix(vec3(.77,.83,.88),vec3(1.,.99,.96),smoothstep(.21,.76,fold));
            sky=mix(mountain,horizon,.27*(1.-smoothstep(.0,.13,d.y)));
        }
        float forest=.052*noise(11.*ridge)+.018*noise(110.*ridge)+.008*noise(291.*ridge);
        if(d.y<forest) sky=mix(vec3(.32,.44,.38),vec3(.49,.59,.48),noise(ridge*68.+d.y*9.));
        float meadow=d.y+.024*noise(ridge*6.);
        if(meadow<0.) {
            vec3 moss=season==3?vec3(.48,.60,.45):season==2?vec3(.64,.62,.34):vec3(.58,.68,.37);
            sky=mix(vec3(.66,.73,.60),moss,smoothstep(.0,.14,-meadow));
            sky+=.037*noise(d.xz/min(-.01,d.y));
        }
        return sky;
    }
    vec2 q=(p-d*(p.y+.86)/d.y).xz;
    vec2 ext=max(abs(q-vec2(.45,-.26))-site,vec2(0.));
    float dist=length(ext);
    vec3 bg=mix(vec3(.855,.902,.904),vec3(.954,.967,.958),.5-screen.y*.43);
    if(season==2) bg+=vec3(.052,.006,-.039);
    if(season==3) bg+=vec3(-.022,-.007,.028);
    float shadow=.17*exp(-dist*1.7)+.09*exp(-dist*.42);
    bg-=vec3(1.,.89,.8)*shadow;
    return bg;
}

// Approximate the reflected tree line from the same world directions as
// the sky. A depth comparison along the reflected ray picks up local shade.
vec3 reflectedSky(vec3 ray, float swell){
    vec3 sky=mix(horizonColor(),zenithColor(),smoothstep(-.07,.72,ray.y));
    sky+=.12*(swell-.38);
    if(ray.y<.34){
        vec2 ridge=ray.zx/max(length(ray.xz),.001);
        // Share the two broad skyline layers. Wave roughness obscures the
        // finer rock and foliage details, so leave those out of reflections.
        float mountain=ridgeHeight(ridge,0.)+.012;
        float hill=laptop?mountain*.61:ridgeHeight(ridge,1.)+.012;
        float forest=.026+.12*hill;
        vec3 slopes=mix(vec3(.31,.44,.38),vec3(.49,.65,.59),
                        smoothstep(forest-.04,forest+.04,ray.y));
        slopes=mix(slopes,vec3(.68,.79,.84),smoothstep(hill-.036,hill+.036,ray.y));
        slopes+=.062*(swell-.5);
        sky=mix(slopes,sky,smoothstep(mountain-.04,mountain+.035,ray.y));
    }
    vec3 q=shadow_uv+(mat3(light)*ray)*1.6;
    if(all(lessThan(abs(q-.5),vec3(.49)))){
        float shade=1.-texture(depth_tex,q);
        sky=mix(sky,vec3(.13,.30,.23),shade*.66);
    }
    return sky;
}

vec3 lake(vec2 p,float footprint,float shore){
    // Filter each wavelength by the ground each pixel covers. The fine
    // ripples subside first and the broad swell lasts to the far bank.
    float t=water_time;
    float swell=noise(.22*p+vec2(.043,.023)*t);
    vec2 wind=vec2(dot(p,vec2(.80,-.60)),dot(p,vec2(.60,.80)));
    float roll=noise(wind*vec2(1.28,1.48)+vec2(-.18,.32)*t+swell);
    vec2 slope=vec2(swell-.5,roll-.5)*vec2(.39,.58)
              *(1.-smoothstep(vec2(.35,.14),vec2(3.2,1.02),vec2(footprint)));
    float resolved=1.-smoothstep(.05,.38,footprint);
    if(resolved>0.){
        vec2 wave=wind*vec2(2.7,5.8)+vec2(.24,-.84)*t+swell*1.6;
        slope+=resolved*(vec2(noise(wave),noise(p*vec2(4.5,2.4)+vec2(-.56,.21)*t+roll))-.5);
    }
    if(!laptop && footprint<.09){
        vec2 capillary=wind*vec2(7.,18.)+vec2(-.45,1.26)*t;
        slope+=vec2(.35,.52)*(noise(capillary+2.*slope)-.5)*(1.-smoothstep(.013,.09,footprint));
    }
    vec3 normal=normalize(vec3(.18*slope.y+.095*slope.x,1.,.20*slope.x-.10*slope.y));
    vec3 view=walk?normalize(eye-world):normalize(-inverse_vp[2].xyz);
    vec3 ray=reflect(-view,normal);
    vec3 deep=mix(vec3(.045,.315,.38),vec3(.08,.51,.55),
                  .65*noise(p*.035)+.35*swell);
    float bank=smoothstep(.0,1.,shore);
    vec3 water=mix(deep,vec3(.27,.73,.64),bank);
    water=mix(water,vec3(.64,.74,.52),smoothstep(.70,1.,shore)*.74);
    water+=(slope.x*.11+slope.y*.058)*vec3(.6,.9,1.);
    float grazing=1.-clamp(dot(view,normal),0.,1.);
    float fresnel=.14+.74*grazing*grazing*grazing;
    water=mix(water,reflectedSky(ray,swell),fresnel);
    // Sun direction follows Season::sun. A narrow flash over a broad glow.
    float elevation=season==0?.93:season==1?1.15:season==2?.73:.54;
    vec3 sun=vec3(-.824*cos(elevation),sin(elevation),.567*cos(elevation));
    float glint=max(dot(ray,sun),0.);
    float silver=smoothstep(.44,.72,slope.x+.45*slope.y);
    water+=vec3(1.,.96,.83)*(.16*pow(glint,26.)+.82*pow(glint,410.)*resolved+.32*silver);
    return water;
}

void main(){
    if(pass==0) return;
    if(pass==1){frag=vec4(environment(),1.);return;}
    if(pass==6){
        float alpha=.52;
        frag=vec4(vec3(.03,.78,1.)*(.76+.55*color.g)*alpha,alpha);
        return;
    }
    if(pass==3 && walk){
        // Complementary ordered coverage keeps depth writes and silhouettes
        // intact. The pattern stays fixed while the camera is stationary.
        float sampleId=fract(52.9829189*fract(dot(floor(gl_FragCoord.xy),vec2(.06711056,.00583715))));
        if(coverage<0. ? sampleId < -coverage : sampleId >= coverage) discard;
        if(distance(world.xz,eye.xz)>76. && sampleId<smoothstep(76.,95.,distance(world.xz,eye.xz))) discard;
    }
    vec3 c=color;
    if(pass==2 && world.y>=-.0005 && world.y<.018){
        vec2 p=world.xz;
        float footprint=length(fwidth(p));
        float close=1.-smoothstep(.05,.95,footprint);
        // See terrain::garden::water_quad for the packed material channels.
        if(color.r>1.20 && color.b==0.) {
            c=lake(p,footprint,color.g*.8);
        }else{
            c+=close*(.046*(noise(p*1.1)-.5)+.028*(noise(p*6.)-.5)+.038*(hash(floor(p*70.))-.5));
        }
        if(world.y<.005) {
            c+=vec3(.085,.04,-.04)*(noise(p*.43)-.5)*close;
            if(site.x>12. || site.y>9.){
                float grain=noise(p*.034)*.55+noise(p*.107)*.27+noise(p*.23)*.18;
                c=mix(c,vec3(.81,.8,.58),.26*(1.-close));
                c+=vec3(.14,.11,.08)*(grain-.5);
            }
        }
        if(grid){
            p/=grid_step;
            vec2 g=abs(fract(p-.5)-.5)/max(fwidth(p),vec2(.0001));
            c=mix(c,vec3(.96,1.,.84),.5*(1.-smoothstep(.2,1.1,min(g.x,g.y))));
        }
    }
    float illumination=0.;
    float radius=pass==2?1.9:1.;
    if(laptop){
        illumination=texture(depth_tex,shadow_uv-vec3(0.,0.,.001));
    }else for(int i=-1;i<=1;i++) for(int j=-1;j<=1;j++){
        illumination+=texture(depth_tex,shadow_uv+vec3(vec2(i,j)*radius/2048.,-.00063))/9.;
    }
    vec2 edge=abs(shadow_uv.xy-.5);
    if(walk) illumination=mix(illumination,1.,smoothstep(.41,.49,max(edge.x,edge.y)));
    else if(any(greaterThan(edge,vec2(.499)))) illumination=1.;
    c*=mix(season==3?vec3(.69,.77,.86):vec3(.62,.71,.78),vec3(1.),illumination);
    if(season==2) c*=vec3(1.06,1.,.94);
    if(season==3) c=mix(c*vec3(.96,1.,1.04),vec3(.66,.79,.88),.045);
    if(pass==3) c*=mix(.84,1.,smoothstep(0.,.26,world.y));
    if(pass==3 && walk) c=mix(c,vec3(.64,.74,.72),.46*smoothstep(22.,90.,distance(world.xz,eye.xz)));
    if(pass==4) c=mix(c,vec3(.94,1.,.59),.28);
    if(pass==5){
        if(mod(floor(gl_FragCoord.x)+floor(gl_FragCoord.y),3.)<1.) discard;
        c=mix(c,vec3(.84,1.,.85),.32);
    }
    frag=vec4(c,1.);
}
";
