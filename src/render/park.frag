uniform sampler2D blockers;
uniform bool hdr;
uniform bool multisampled;
uniform bool grid;
uniform float grid_step;
uniform float coverage;
uniform vec2 shadow_origin;
uniform float sample_phase;
in vec3 world;
in vec3 rest_position;
in vec3 color;
flat in float plant;

// On a still, single-sample Walk draw only these varyings survive linking:
// world, color and plant. No wind means world is exactly the rest position.
#ifdef STATIC_PLANTS
#define pass 3
#define walk true
#define shadows false
#define multisampled false
#define hdr false
#define rest_position world
#endif

float sunlight(vec3 normal, vec2 slope) {
    vec3 edge = abs(shadow_uv - .5);
    float bound = max(edge.x, max(edge.y, edge.z));
    if (bound >= .5) return 1.;
    float texel = 1. / float(textureSize(depth_tex, 0).x);
    float grazing = 1. - abs(dot(normal, sun));
    // The ground is not itself a caster. Keep contact under narrow stems.
    float bias = pass == 2 || pass == 7 ? .095 : .34 + .88 * grazing;
    float reference = shadow_uv.z - texel * bias;
    float visibility;
    if (laptop || pass == 8 || pass == 7) {
        visibility = textureLod(depth_tex, vec3(shadow_uv.xy, reference), 0.);
    } else {
        // Estimate caster distance from the same depth map using a separate
        // unfiltered sampler. Nearby leaves keep crisp contacts. The shadow
        // of a high crown has a wider penumbra on the ground.
        const vec2 taps[12] = vec2[](
            vec2(.00,.00), vec2(-.26,.24), vec2(.04,-.46), vec2(.34,.44),
            vec2(-.60,-.11), vec2(.57,-.36), vec2(-.19,.71), vec2(-.37,-.70),
            vec2(.81,.29), vec2(-.84,.35), vec2(.40,-.85), vec2(.29,.94)
        );
        float gap = 0., count = 0.;
        for (int i = 0; i < 6; ++i) {
            vec2 offset = taps[i] * (5. * texel);
            float z = textureLod(blockers, shadow_uv.xy + offset, 0.).r;
            float distanceZ = reference + dot(slope,offset) - z;
            if (distanceZ > 0.) {
                gap += distanceZ;
                count += 1.;
            }
        }
        // A fully lit receiver only needs the hardware bilinear comparison.
        // Preserve the fade to sunlight at the edge of the local shadow map.
        if (count < .5) {
            float lit = textureLod(depth_tex, vec3(shadow_uv.xy, reference), 0.);
            return mix(lit, 1., smoothstep(walk ? .409 : .48, .5, bound));
        }
        float radius = texel * .71 + min(5. * texel, .035 * gap / max(count, 1.));
        visibility = 0.;
        for (int i = 0; i < 12; ++i) {
            vec2 offset = taps[i] * radius;
            float z = reference + dot(slope,offset);
            visibility += textureLod(depth_tex, vec3(shadow_uv.xy + offset, z), 0.);
        }
        visibility *= 1. / 12.;
    }
    return mix(visibility, 1., smoothstep(walk ? .409 : .48, .5, bound));
}

vec3 illuminate(vec3 base, vec3 n, vec3 view, float direct, float leaf) {
    // Hemispherical skylight and a warmer upward bounce keep the shadowed
    // side of the crown distinct from shaded bark.
    vec3 sky = mix(vec3(.336,.437,.625), vec3(.262,.312,.493), warmth);
    if (season == 3) sky *= vec3(1.,1.04,1.15);
    vec3 bounce = mix(vec3(.375,.345,.216), vec3(.412,.233,.126), warmth);
    vec3 diffuse = mix(bounce, sky, saturate(.62 + .38 * n.y));
    diffuse *= .915 + .085 * smoothstep(.0, .66, world.y);
    float facing = dot(n, sun);
    float lambert = saturate(facing);
    float through = saturate(-facing) * leaf;
    float rim = pow(1. - saturate(dot(n,view)), 3.);
    float forward = pow(saturate(-dot(sun,view)), 5.);
    float highlight = pow(saturate(dot(n, normalize(sun + view))), mix(28., 52., leaf));
    vec3 key = sunTint() * direct * (1.32 + .43 * warmth);
    vec3 energy = key * (.095 + .91 * lambert);
    energy += key * (through * (.65 + 1.6 * forward) + rim * leaf * .31) * vec3(1.27,1.09,.61);
    vec3 c = linearColor(base) * (diffuse + energy);
    c += key * (.034 + .085 * leaf) * highlight * lambert;
    return c;
}

// Four corners of one XY slice, evaluated together. Integer lattice keys
// keep the field stable at either end of a kilometre-wide site.
vec4 canopySlice(uint key) {
    uvec4 n = uvec4(key) + uvec4(0u, 137u, 727u, 864u);
    n = (n ^ (n >> 16u)) * 0x7feb352du;
    n = (n ^ (n >> 15u)) * 0x846ca68bu;
    return vec4(n) * (1. / 4294967296.);
}

float canopyNoise(vec3 p) {
    uvec3 i = uvec3(ivec3(floor(p)));
    uint key = 137u * i.x + 727u * i.y + 104729u * i.z;
    vec3 f = smoothstep(vec3(0.), vec3(1.), fract(p));
    vec4 xy = mix(canopySlice(key), canopySlice(key + 104729u), f.z);
    vec2 y = mix(xy.xz, xy.yw, f.x);
    return mix(y.x, y.y, f.y);
}

// Cut small gaps through the paired faces of distant crown geometry.
// Shadow maps are cached independently of camera motion. Mirror and main
// passes fade high frequencies before small leaves reach subpixel size.
float canopyDetail(float footprint, inout float opacity) {
    float d = pass == 0 ? 20. : walk ? distance(world,eye) : 2. * length(inverse_vp[1].xyz);
    float visible = 1. - smoothstep(25., 68., d);
    if (visible <= 0.) return 1.;
    // Sample in the still canopy so wind moves the gaps with the leaves.
    float cluster = canopyNoise(rest_position * 4.65);
    float fine = 1. - smoothstep(15., 39., d);
    float blade = fine > 0. ? canopyNoise(rest_position * 19.8) : .5;
    float mask = mix(cluster, blade, .62 * fine);
    float distanceToEdge = mask - .444 * visible;
    if (footprint > 0.) {
        // A procedural hole can cover part of a pixel even when the triangle
        // covers all its samples. Convert the edge to sample coverage over a
        // width proportional to the projected noise frequency.
        float width = clamp(footprint * mix(2.2, 6.8, fine), .006, .21);
        opacity = smoothstep(-width, width, distanceToEdge);
        if (opacity <= 0.) discard;
    } else if (distanceToEdge < 0.) discard;
    return 1. + visible * clamp((cluster-.60)*.51 + (blade-.60)*.45*fine, -.33,.28);
}

// A signed split chooses disjoint samples for the two meshes. Round the
// fractional sample independently at each pixel so moving through a band
// never changes a whole crown by 1/4 at once on a four-sample surface.
void lodSplit(float share, float rank) {
    if (share == 1.) return;
    if (share == 0.) discard;
#if defined(GL_ARB_sample_shading) && !defined(STATIC_PLANTS)
    if (multisampled && (pass == 3 || pass == 4)) {
        int n = min(gl_NumSamples, 16);
        int count = int(abs(share) * float(n) + rank);
        int bits = (1 << count) - 1;
        // Rotate the mask to avoid favoring one edge of a leaf or the
        // same samples as alpha-to-coverage in a perforated canopy.
        int shift = int(fract(rank * 17.) * float(n));
        int mask = (bits | (bits << n)) >> shift;
        gl_SampleMask[0] &= share < 0. ? ~mask : mask;
        return;
    }
#endif
    if (share < 0. ? rank < -share : rank >= share) discard;
}

void main() {
#if defined(GL_ARB_sample_shading) && !defined(STATIC_PLANTS)
    gl_SampleMask[0] = -1;
#endif
    float opacity = 1.;
    if (pass == 1) {
        vec3 env = environment();
        frag = vec4(hdr ? env : displayColor(env), 1.);
        return;
    }
    if (pass == 0 || pass == 6) {
        // Only the cutout matters for depth and design overlays.
        if (pass == 0 && coverage != 1.) {
            // Anchor the mask to the light's texel lattice as the map scrolls.
            vec2 cell = floor(gl_FragCoord.xy) - shadow_origin;
            lodSplit(coverage, fract(52.9829189 * fract(dot(cell, vec2(.06711056,.00583715)))));
        }
        if (plant > 1.5) canopyDetail(0., opacity);
        if (pass == 0) return;
        float alpha = .52;
        frag = vec4(vec3(.03,.78,1.) * (.76 + .55 * color.g) * alpha, alpha);
        return;
    }

    // The branches above depend only on the uniform pass. Take gradients
    // with all lanes active, before any canopy, LOD or preview discards.
    vec3 dx = dFdx(world), dy = dFdy(world);
    vec3 receiver = vec3(0.);
    if (shadows && !laptop && pass != 7 && pass != 8)
        receiver = cross(dFdx(shadow_uv), dFdy(shadow_uv));
    vec2 groundWidth = abs(dx.xz) + abs(dy.xz);
    vec2 panelWidth = pass == 2 ? fwidth(panel_uv) : vec2(0.);
    // Reject covered samples before evaluating the two scales of leaf noise.
    if ((walk || coverage != 1.) && (pass == 3 || pass == 4 || pass == 8)) {
        float sampleId = fract(interleavedNoise() + (pass == 8 ? 0. : sample_phase));
        lodSplit(coverage, sampleId);
        float fade = walk ? smoothstep(76.,95.,distance(world.xz,eye.xz)) : 0.;
        if (walk && pass != 8) {
            // Walking is unconstrained. Fade through a scale figure or
            // foliage brushing the lens before the near plane clips it.
            // Leave sufficient room to inspect a small flower up close.
            float front = smoothstep(.055, plant > .5 ? .23 : .65, distance(world,eye));
            fade = max(fade, 1. - front);
        }
        // Use an independent ordering for the near and far cutoffs.
        if (fade > 0.) lodSplit(1. - fade, fract(7. * sampleId + .37));
        if (!multisampled && hdr && pass == 3 && (fade > 0. || coverage != 1.)) opacity = 0.;
    }
    float detail = 1.;
    if (plant > 1.5) {
        float width = pass == 3 && walk && multisampled ? max(length(dx),length(dy)) : 0.;
        detail = canopyDetail(width, opacity);
    }
    vec3 normal = cross(dx,dy);
    normal *= inversesqrt(max(dot(normal,normal), 1.e-24));
    if (pass == 7) normal = normalize(mix(normal, vec3(0.,1.,0.), .64));
    vec3 view = walk ? normalize(eye-world) : normalize(-inverse_vp[2].xyz);
    if (pass == 8) {
        normal.y = -abs(normal.y);
        view.y = -abs(view.y);
    }

    vec3 base = color * detail;
    // Offset each soft-shadow tap along the receiver plane. This avoids
    // self-shadowing on boards and on sunlit leaves at grazing angles.
    vec2 slope = -receiver.xy * sign(receiver.z) / max(abs(receiver.z), 1.e-24);
    float direct = shadows ? sunlight(normal, clamp(slope,vec2(-2.4),vec2(2.4))) : 1.;
    float footprint = length(groundWidth);
    bool water = pass == 2 && color.r > 1.20 && color.b == 0.;
    vec3 c;
    if (water) {
        c = lake(world.xz, view, footprint, color.g * .8, direct);
    } else {
        if (pass == 2) {
            if (walk && any(greaterThan(abs(world.xz),site))) {
                // Continue the same surface over the rolling ground beyond
                // the plot. Broad changes in cover replace individual blades.
                base = groundColor(base, vec3(world.x,0.,world.z), footprint, panelWidth);
                float dist = length(max(abs(world.xz) - site, vec2(0.)));
                vec2 patchUV = world.xz * vec2(.15,.23);
                float growth = .54 * noise(patchUV) + .46 * noise(.39 * patchUV + .7);
                float bands = smoothstep(.5,.71,growth) * smoothstep(1.,13.,dist);
                vec3 tint = ground_cover == 2 ? vec3(.79,.66,.59) : vec3(.58,.68,.44);
                base *= mix(vec3(1.), tint, bands);
            } else if (world.y >= -.0005 && world.y < .026) {
                base = groundColor(base, world, footprint, panelWidth);
            }
        }
        // Keep woody branches opaque, including on tagged vegetation.
        float leaf = pass == 7 ? 1. : plant > 1.5 ? .81 : plant * smoothstep(-.075,.055,base.g - base.r);
        c = illuminate(base, normal, view, direct, leaf);
    }

    if (walk) {
        float dist = distance(eye,world);
        float air = 1. - exp(-.0083 * max(0., dist-2.));
        vec3 mist = mix(vec3(.42,.75,1.08),vec3(1.25,.62,.345),warmth);
        if (ground_cover == 2) mist = mix(mist, vec3(1.,.72,.47), .53);
        c = mix(c, mist, air * (season == 3 ? .94 : .74));
    }
    if (pass == 2 && grid && world.y >= -.0005 && world.y < .026) {
        vec2 p = world.xz / grid_step;
        vec2 g = abs(fract(p - .5) - .5) / max(groundWidth / grid_step,vec2(.0001));
        c = mix(c, vec3(1.6,1.9,1.1), .54 * (1. - smoothstep(.2,1.1,min(g.x,g.y))));
    }
    if (pass == 4) c = mix(c,vec3(1.25,1.56,.46),.28);
    if (pass == 5) {
        if (mod(floor(gl_FragCoord.x) + floor(gl_FragCoord.y), 3.) < 1.) discard;
        c = mix(c,vec3(.91,1.49,.97),.32);
    }
    // Pond reflections are always mixed with the sky in linear space.
    frag = vec4((hdr || pass == 8) ? c : displayColor(c), opacity);
}
