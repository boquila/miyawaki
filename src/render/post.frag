in vec2 uv;
uniform sampler2D scene_tex;
uniform sampler2D scene_depth;
uniform sampler2D glare_tex;
uniform sampler2D effects_tex;
uniform bool smooth_edges;
uniform bool occlusion;
uniform bool sunbeams;
uniform bool bloom;
uniform float focus_diopters;
uniform float subframe;

vec2 pixel() { return 1. / vec2(textureSize(scene_depth, 0)); }
vec4 unproject(vec2 q) {
    float z = textureLod(scene_depth, q, 0.).r;
    return inverse_vp * vec4(q * 2. - 1., z * 2. - 1., 1.);
}
vec3 worldAt(vec2 q) {
    vec4 p = unproject(q);
    return p.xyz / p.w;
}

// Prefer the shorter difference along each axis. A far mountain or the
// opposite side of a crown must not determine a nearby leaf's normal.
vec3 tangent(vec3 p, vec2 delta) {
    vec3 a = worldAt(uv + delta) - p;
    vec3 b = p - worldAt(uv - delta);
    return dot(a,a) < dot(b,b) ? a : b;
}

float obscurance(vec3 p, float metresPerPixel, float jitter) {
    vec2 stepUV = pixel();
    vec3 dx = tangent(p, vec2(stepUV.x, 0.));
    vec3 dy = tangent(p, vec2(0., stepUV.y));
    vec3 n = cross(dx,dy);
    float len2 = dot(n,n);
    if (len2 < 1.e-20) return 0.;
    n *= inversesqrt(len2);

    // Keep the search in metres for both projection types. Limit its screen
    // footprint close to the camera and fade it out on broad site plans.
    float radius = min(walk ? .53 : .84, 55. * metresPerPixel);
    float extent = radius / metresPerPixel;
    float angle = jitter * 6.2831853;
    vec2 dir = vec2(cos(angle), sin(angle));
    float sum = 0.;
    for (int i = 0; i < 16; ++i) {
        float t = (float(i) + .5) / 16.;
        vec2 delta = round(dir * (1. + extent * t * t)) * stepUV;
        vec3 v = worldAt(uv + delta) - p;
        float d2 = max(1.e-10, dot(v,v));
        float cosAngle = max(0., dot(n,v) * inversesqrt(d2) - .095);
        sum += cosAngle * max(0., 1. - d2 / (radius * radius));
        dir = mat2(-.73737,.67549,-.67549,-.73737) * dir;
    }
    return min(.74, 3.20 * sum / 16.) * smoothstep(1.,5.,extent);
}

// Stratified integration of sunlight between the eye and the first visible
// surface. Shadowed samples contribute no direct scattering.
float shafts(vec3 p, float jitter) {
    vec3 ray = p - eye;
    float lengthM = max(.001, length(ray));
    float span = min(40., lengthM);
    vec3 start = (light * vec4(eye,1.)).xyz * .5 + .5;
    vec3 end = (mat3(light) * ray) * (.5 * span / lengthM);
    float sum = 0.;
    for (int i = 0; i < 12; ++i) {
        vec3 q = start + end * ((float(i) + jitter) / 12.);
        float edge = max(abs(q.x-.5), abs(q.y-.5));
        sum += mix(textureLod(depth_tex,q, 0.), 1., smoothstep(.40,.50,edge));
    }
    return (sum / 12.) * (span / 40.);
}

vec3 bright(vec2 q) {
    if (!walk && textureLod(scene_depth,q, 0.).r >= 1.) return vec3(0.);
    vec3 c = textureLod(scene_tex,q, 0.).rgb;
    float knee = smoothstep(.59,1.52,luminance(c));
    return min(c,vec3(6.)) * knee;
}

vec3 glare() {
    vec2 h = pixel();
    return .25 * (bright(uv + h) + bright(uv - h) +
                  bright(uv + vec2(h.x,-h.y)) + bright(uv + vec2(-h.x,h.y)));
}

vec3 blur(vec2 axis) {
    vec2 stepUV = axis / vec2(textureSize(glare_tex,0));
    vec3 result = textureLod(glare_tex, uv, 0.).rgb * .19648;
    result += .29691 * (textureLod(glare_tex, uv + stepUV * 1.41176, 0.).rgb +
                        textureLod(glare_tex, uv - stepUV * 1.41176, 0.).rgb);
    result += .09447 * (textureLod(glare_tex, uv + stepUV * 3.29412, 0.).rgb +
                        textureLod(glare_tex, uv - stepUV * 3.29412, 0.).rgb);
    result += .01038 * (textureLod(glare_tex, uv + stepUV * 5.17647, 0.).rgb +
                        textureLod(glare_tex, uv - stepUV * 5.17647, 0.).rgb);
    return result;
}

// Shade each depth layer before the lens gathers it. Otherwise a defocused
// tree would leave a sharp cutout in the sunlight scattered by the sky.
vec3 shade(vec3 c, vec2 effects, bool sky, vec2 scatter) {
    c *= 1. - effects.r;
    if (sky) return c * (1. - (1. - effects.g) * scatter.y);
    return c + sunTint() * effects.g * scatter.x;
}

// Optional Walk lens. With a perspective projection, unprojected w is
// reciprocal camera depth. A thin lens' circle of confusion is proportional
// to its distance from the focus plane in this space.
vec3 defocus(vec3 center, float inverseDepth, vec2 scatter) {
    vec2 stepUV = pixel();
    float zoom = .662 / length(inverse_vp[1].xyz);
    float aperture = min(18., .015 / stepUV.y) * zoom;
    float radius = min(10., aperture * abs(inverseDepth - focus_diopters));
    if (radius < .48) return center;
    float weight = 1.;
    vec3 sum = center;
    // Equal-area spiral. Use a fixed pattern while the camera and wind move.
    // Interleave four lens patterns in an exported still.
    float angle = .59999081 * subframe;
    vec2 dir = vec2(cos(angle), sin(angle));
    for (int i = 0; i < 40; ++i) {
        float offset = radius * sqrt((float(i) + .5) / 40.);
        vec2 q = uv + dir * offset * stepUV;
        dir = mat2(-.73737,.67549,-.67549,-.73737) * dir;
        float depth = textureLod(scene_depth,q,0.).r;
        float z = inverse_vp[2].w * (depth * 2. - 1.) + inverse_vp[3].w;
        // A sharp leaf in front must not be smeared into a distant sky.
        // Near defocused edges may gather color from the layer behind them.
        float spread = z > inverseDepth ? aperture * abs(z-focus_diopters) : radius;
        float w = smoothstep(offset - .75,offset + .55,spread);
        vec3 sampleColor = textureLod(scene_tex,q,0.).rgb;
        vec2 fx = (occlusion || sunbeams) ? textureLod(effects_tex,q,0.).rg : vec2(0.);
        sum += shade(sampleColor, fx, depth >= 1., scatter) * w;
        weight += w;
    }
    float amount = smoothstep(.48,1.56,radius);
    return mix(center, sum / weight, amount);
}

// Depth-aware reconstruction keeps the soft light from bleeding through the
// skyline. On non-MSAA contexts, smooth high-contrast color edges here too.
vec3 compose() {
    vec2 stepUV = pixel();
    vec4 center = textureLod(scene_tex,uv, 0.);
    vec3 c = center.rgb;
    float depth = textureLod(scene_depth,uv, 0.).r;
    vec4 point = unproject(uv);
    vec3 p = point.xyz / point.w;
    float pixelSize = 2. * length(inverse_vp[1].xyz) * stepUV.y / point.w;
    bool useEffects = occlusion || sunbeams;
    vec2 effects = useEffects ? textureLod(effects_tex,uv, 0.).rg * 2. : vec2(0.);
    float weight = 2.;
    vec4 neighbors = vec4(0.);
    const vec2 offsets[4] = vec2[](vec2(1.,0.),vec2(0.,1.),vec2(-1.,0.),vec2(0.,-1.));
    for (int i = 0; i < 4; ++i) {
        vec2 q = uv + offsets[i] * stepUV;
        if (useEffects) {
            vec3 v = worldAt(q) - p;
            float w = 1. / (1. + dot(v,v) / (.0004 + 12. * pixelSize * pixelSize));
            effects += textureLod(effects_tex,q, 0.).rg * w;
            weight += w;
        }
        if (smooth_edges) neighbors += textureLod(scene_tex,q, 0.);
    }
    effects /= weight;
    if (smooth_edges) {
        if (center.a + neighbors.a < 5.) {
            // Four bilinear taps implement a 3x3 binomial filter. Only
            // transition pixels and their immediate neighbors need it.
            vec2 h = stepUV * .5;
            c = .25 * (textureLod(scene_tex,uv+h, 0.).rgb + textureLod(scene_tex,uv-h, 0.).rgb +
                       textureLod(scene_tex,uv+vec2(h.x,-h.y), 0.).rgb +
                       textureLod(scene_tex,uv+vec2(-h.x,h.y), 0.).rgb);
        } else {
            neighbors *= .25;
            float edge = smoothstep(.042,.23,abs(luminance(c-neighbors.rgb)));
            c = mix(c,neighbors.rgb, .33 * edge);
        }
    }
    if (walk) {
        vec2 scatter = vec2(0.);
        if (sunbeams) {
            float mu = max(0.,dot(normalize(p-eye),sun));
            float phase = .116 + .023 / max(.023, 1.02 - mu);
            scatter = vec2(phase * (.42 + .79 * warmth), .18 + .44 * pow(mu,3.));
        }
        c = shade(c, effects, depth >= 1., scatter);
        if (focus_diopters > 0.) c = defocus(c,point.w,scatter);
    } else {
        c *= 1. - effects.r;
    }
    if (bloom) c += textureLod(glare_tex, uv, 0.).rgb * (walk ? .074 : .035);
    vec2 edge = uv * 2. - 1.;
    if (walk || depth < 1.) c *= 1. - (walk ? .115 : .047) * dot(edge,edge);
    vec3 graded = displayColor(c);
    // One output code of static dither avoids bands in long, clean skies.
    return graded + (interleavedNoise() - .5) / 255.;
}

void main() {
    if (pass == 0) {
        vec4 pt = unproject(uv);
        vec3 p = pt.xyz / pt.w;
        float scale = 2. * length(inverse_vp[1].xyz) * pixel().y / pt.w;
        float jitter = fract(interleavedNoise() + subframe * .25);
        float ao = occlusion && textureLod(scene_depth,uv, 0.).r < 1. ? obscurance(p, scale, jitter) : 0.;
        frag = vec4(ao, sunbeams ? shafts(p,jitter) : 0., 0., 1.);
    } else if (pass == 1) {
        frag = vec4(glare(), 1.);
    } else if (pass == 2 || pass == 3) {
        frag = vec4(blur(pass == 2 ? vec2(1.,0.) : vec2(0.,1.)), 1.);
    } else {
        frag = vec4(compose(), 1. / (1. + subframe));
    }
}
