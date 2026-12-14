#version 330 core
uniform mat4 inverse_vp;
uniform sampler2DShadow depth_tex;
uniform bool walk;
uniform vec3 eye;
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
vec3 environment(){
    vec4 a=inverse_vp*vec4(screen,-1.,1.);
    vec4 b=inverse_vp*vec4(screen,1.,1.);
    vec3 p=a.xyz/a.w;
    vec3 d=normalize(b.xyz/b.w-p);
    if(walk){
        vec3 zenith=season==3?vec3(.48,.62,.75):season==2?vec3(.51,.68,.82):vec3(.34,.69,.90);
        vec3 horizon=season==3?vec3(.93,.95,.97):season==2?vec3(1.,.88,.72):vec3(.96,.96,.88);
        vec3 sky=mix(horizon,zenith,smoothstep(-.07,.72,d.y));
        vec2 cloud=d.xz/(max(.03,d.y)+.08);
        float haze=noise(cloud*1.25)*.66+noise(cloud*3.4)*.24+noise(cloud*8.)*.1;
        sky=mix(sky,vec3(1.),smoothstep(.42,.78,haze)*(season==3?.57:.28));
        if(d.y>.33) return sky;
        vec2 ridge=d.zx/max(length(d.zx),.00001);
        for(int i=0;i<3;i++){
            float s=float(i);
            float h=.10+.14*noise(ridge*4.+s)+.055*noise(13.*ridge+s)+.025*noise(40.*ridge)-.070*s;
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
        c+=close*(.046*(noise(p*1.1)-.5)+.028*(noise(p*6.)-.5)+.038*(hash(floor(p*70.))-.5));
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
    float light=0.;
    float radius=pass==2?1.9:1.;
    if(laptop){
        light=texture(depth_tex,shadow_uv-vec3(0.,0.,.001));
    }else for(int i=-1;i<=1;i++) for(int j=-1;j<=1;j++){
        light+=texture(depth_tex,shadow_uv+vec3(vec2(i,j)*radius/2048.,-.00063))/9.;
    }
    vec2 edge=abs(shadow_uv.xy-.5);
    if(walk) light=mix(light,1.,smoothstep(.41,.49,max(edge.x,edge.y)));
    else if(any(greaterThan(edge,vec2(.499)))) light=1.;
    c*=mix(season==3?vec3(.69,.77,.86):vec3(.62,.71,.78),vec3(1.),light);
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
