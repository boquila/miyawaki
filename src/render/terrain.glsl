uniform float water_time;
uniform bool has_mirror;
uniform bool shadows;
uniform sampler2D mirror_tex;
uniform vec2 resolution;
uniform vec2 viewport_origin;
in vec2 panel_uv;
flat in float panel;
in vec3 shadow_uv;

vec3 reflectedSky(vec3 ray) {
    vec3 sky = skyLight(ray);
    if (ray.y < .34) {
        vec2 ridge = ray.zx / max(length(ray.xz), .001);
        float mountain = ridgeHeight(ridge, 0.) + .012;
        float hill = laptop ? mountain * .61 : ridgeHeight(ridge, 1.) + .012;
        float forest = .026 + .12 * hill;
        vec3 slopes = mix(vec3(.076,.14,.123), vec3(.21,.32,.28),
                          smoothstep(forest-.04, forest+.04, ray.y));
        if (ground_cover == 2) slopes = mix(vec3(.36,.184,.076),vec3(.31,.224,.183),
                                           smoothstep(forest-.04, forest+.04, ray.y));
        slopes = mix(slopes, vec3(.42,.58,.68), smoothstep(hill-.036, hill+.036, ray.y));
        sky = mix(slopes, sky, smoothstep(mountain-.04, mountain+.035, ray.y));
    }
    return sky;
}

vec3 lake(vec2 p, vec3 view, float footprint, float shore, float direct) {
    // Filter each wavelength by the ground each pixel covers. The fine
    // ripples subside first and the broad swell lasts to the far bank.
    float t = water_time;
    float swell = noise(.22 * p + vec2(.043,.023) * t);
    vec2 wind = vec2(dot(p,vec2(.80,-.60)), dot(p,vec2(.60,.80)));
    float roll = noise(wind * vec2(1.28,1.48) + vec2(-.18,.32) * t + swell);
    vec2 slope = vec2(swell-.5, roll-.5) * vec2(.32,.44)
               * (1.-smoothstep(vec2(.35,.14), vec2(3.2,1.02), vec2(footprint)));
    float resolved = 1. - smoothstep(.05,.38,footprint);
    if (resolved > 0.) {
        vec2 wave = wind * vec2(2.7,5.8) + vec2(.24,-.84) * t + swell * 1.6;
        slope += resolved * (vec2(noise(wave), noise(p * vec2(4.5,2.4) + vec2(-.56,.21)*t + roll)) - .5);
    }
    if (!laptop && footprint < .09) {
        vec2 capillary = wind * vec2(7.,18.) + vec2(-.45,1.26) * t;
        slope += vec2(.35,.52) * (noise(capillary + 2. * slope) - .5) * (1.-smoothstep(.013,.09,footprint));
    }
    vec3 normal = normalize(vec3(.108*slope.y + .053*slope.x, 1., .127*slope.x - .055*slope.y));
    vec3 ray = reflect(-view,normal);
    vec3 reflection = reflectedSky(ray);
    if (has_mirror) {
        // The mirrored drawing stores premultiplied radiance. Its clear
        // pixels have zero coverage so that the distant skyline shows through.
        vec2 uv = (gl_FragCoord.xy - viewport_origin) / resolution;
        vec2 distort = vec2(.013,.037) * slope * (walk ? 1. : .45);
        vec4 mirror = textureLod(mirror_tex, uv + distort, 0.);
        float edge = smoothstep(0., .028, .5 - max(abs(uv.x - .5), abs(uv.y - .5)));
        reflection += edge * (mirror.rgb - mirror.a * reflection);
    } else if (shadows) {
        vec3 q = shadow_uv + (mat3(light) * ray) * 1.6;
        if (all(lessThan(abs(q-.5),vec3(.49)))) {
            reflection = mix(reflection, vec3(.035,.12,.068), .68 * (1. - textureLod(depth_tex, q, 0.)));
        }
    }

    vec3 deep = mix(vec3(.008,.088,.106), vec3(.012,.242,.234), .61 * noise(p*.035) + .39 * swell);
    vec3 water = mix(deep, vec3(.079,.47,.339), smoothstep(0.,1.,shore));
    water = mix(water, vec3(.444,.493,.234), smoothstep(.72,1.,shore) * .75);
    water *= (.43 + .74 * direct) * (.93 + .14 * roll) * mix(vec3(1.), sunTint(), .56);
    float grazing = 1. - saturate(dot(view,normal));
    float fresnel = .105 + .79 * pow(grazing, 4.);
    water = mix(water, reflection, fresnel);
    float glint = saturate(dot(ray,sun));
    water += direct * sunTint() * (.23 * pow(glint,26.) + 5. * pow(glint,640.) * resolved);
    return water;
}

vec3 groundColor(vec3 base, vec3 world, float footprint, vec2 panelWidth) {
    vec2 p = world.xz;
    float close = 1. - smoothstep(.05,.95,footprint);
    float fine = 1. - smoothstep(.009,.051,footprint);
    float broad = .60 * noise(p * .31) + .40 * noise(p * 1.14) - .5;
    float grain = close * (noise(p * 6.) - .5);
    float speckle = fine * (hash(floor(p * 92.)) - .5);
    if (world.y < .005) {
        float countryside = noise(p * .034) * .55 + noise(p * .107) * .27 + noise(p * .23) * .18;
        base += vec3(.20,.119,.022) * broad * close;
        base += .064 * grain + .049 * speckle + .11 * (countryside - .5);
        if (ground_cover == 1) {
            // Irregular islands of humus, moss, and dry leaf litter.
            float moss = smoothstep(-.19,.13,broad + .25*grain);
            vec3 soil = mix(vec3(.36,.246,.158),vec3(.46,.56,.27),moss);
            float fleck = noise(21. * p + 3.9 * broad);
            soil += vec3(.33,.19,.04) * smoothstep(.71,.91,fleck) * close;
            base = mix(base, soil + .124 * grain + .09 * speckle, .72 * close);
        } else if (ground_cover == 2) {
            // Two scales of wind-scoured rock. Opposing samples give the
            // small stones a bright sunward edge without more geometry.
            vec2 strata = vec2(dot(p,vec2(.9,-.46)), dot(p,vec2(.46,.9)));
            float bands = noise(strata * vec2(.37,1.61) + .47 * broad);
            base = mix(base, vec3(.55,.36,.263), .42 * smoothstep(.4,.86,bands) * close);
            vec2 q = 26. * p;
            float stones = noise(q) - noise(q + .68 * sun.xz);
            base += .223 * stones * fine + .104 * speckle + .036 * grain;
        }
    } else if (abs(world.y - .025) < .0001) {
        // Stretch the grain along the width of each board. Fade out detail
        // smaller than a pixel, especially towards the end of long paths.
        vec2 local = panel_uv * vec2(4.,19.) + vec2(panel * 2.73, panel * .23);
        local.y += noise(local * .24) * 3.;
        float wood = noise(local) + .31 * noise(local * 2.1);
        base += (.128 * (wood - .65) + .026 * speckle) * fine;
        base += .04 * broad * close;
        // Integrate a 9 mm joint over the pixel footprint. Keep a little
        // bevel on each edge without turning distant seams into dashes.
        float w = max(.001, panelWidth.y);
        float edge = min(panel_uv.y, 1.-panel_uv.y);
        float seam = saturate((min(.025,edge+.5*w) - max(-.025,edge-.5*w)) / w);
        float bevel = smoothstep(.042+w,.043+w*1.7,edge);
        base *= 1. - .51 * mix(seam, .05, smoothstep(.45,1.,w))
                    - .06 * (1.-bevel) * (1.-smoothstep(.0,.32,w));
    } else if (abs(world.y - .016) < .0001) {
        vec2 edges = min(panel_uv, 1. - panel_uv) / max(panelWidth,vec2(.0001));
        float seam = 1. - smoothstep(.0,.93,min(edges.x,edges.y));
        base += close * (.07 * broad - .10 * seam) + .046 * grain + .039 * speckle;
    } else {
        base += close * .063 * broad + .058 * grain + .071 * speckle;
        if (!laptop && fine > 0.) {
            // Small aggregates catch light on opposite sides.
            vec2 q = p * 37.;
            float pebble = noise(q) - noise(q + sun.xz * .53);
            base += pebble * fine * .21;
        }
    }
    return max(vec3(0.), base);
}
