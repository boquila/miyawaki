uniform bool laptop;
uniform int ground_cover; // Meadow, woodland, dry ground
uniform vec2 site;
in vec2 screen;

float hash(vec2 p) {
    vec3 a = fract(vec3(p.xyx) * .1031);
    a += dot(a, a.yzx + 33.33);
    return fract((a.x + a.y) * a.z);
}
float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3. - 2. * f);
    return mix(mix(hash(i), hash(i + vec2(1.,0.)), f.x),
               mix(hash(i + vec2(0.,1.)), hash(i + vec2(1.)), f.x), f.y);
}
vec3 skyHorizon() {
    vec3 day = season == 3 ? vec3(1.12,1.47,1.84) :
               season == 2 ? vec3(1.52,1.41,1.33) : vec3(1.16,1.85,2.24);
    return mix(day, vec3(2.26,.94,.33), warmth);
}
vec3 skyZenith() {
    vec3 day = season == 3 ? vec3(.14,.28,.56) : vec3(.043,.293,1.02);
    return mix(day, vec3(.102,.156,.41), warmth);
}
vec3 skyLight(vec3 d) {
    float sunward = max(dot(d, sun), 0.);
    float air = exp(-mix(8.7,5.2,warmth) * max(0., d.y));
    vec3 sky = mix(skyZenith(), skyHorizon(), air);
    vec3 glow = mix(sunTint(), vec3(1.,.345,.077), warmth);
    return sky + glow * (.012 + .042 * warmth) / (1.025 - sunward);
}

// The reflected skyline shares the same broad shapes, without the rock detail.
float ridgeHeight(vec2 ridge, float layer) {
    float fold = 1. - abs(2. * noise(8. * ridge + layer) - 1.);
    return .091 + .129 * noise(4. * ridge + layer) + .046 * fold
         + .030 * noise(25. * ridge + layer) - .069 * layer;
}

float cumulus(vec2 p) {
    float shape = .50 * noise(p) + .258 * noise(p * 2.45) + .152 * noise(p * 5.79);
    if (laptop) return shape + .045;
    return shape + .061 * noise(p * 12.32) + .029 * noise(p * 27.1);
}

// A radial chart keeps the strata continuous across a full turn. Two
// samples along the sun's projected bearing pick out lit rock faces.
float relief(vec2 p) {
    float ridge = abs(noise(17. * p) - .5);
    float strata = abs(noise(43. * p) - .5);
    float rock = abs(noise(88. * p) - .5);
    return .57 * ridge + .29 * strata + .14 * rock;
}

vec3 foothills(vec3 sky, vec2 ridge, float altitude, float haze) {
    // Break the nearest ridge into overlapping stands of different heights.
    float azimuth = atan(ridge.y, ridge.x) / 6.2831853;
    for (int i = 0; i < 2; ++i) {
        float s = float(i);
        float base = .002 + .019 * noise(15. * ridge + s) + .008 * noise(66. * ridge) - .009 * s;
        float x = azimuth * (818. - 175. * s) + .53 * noise(ridge * 59. + s);
        float side = 2. * fract(x) - 1.;
        float height = .009 + .018 * hash(vec2(floor(x), s));
        float tip = (1. - abs(side)) * height;
        float branch = .005 * noise(vec2(x * 3., 485. * altitude));
        if (altitude > base + tip + branch) continue;
        float shade = noise(ridge * (96. - 17. * s) + 71. * altitude);
        float light = shade + .31 * side * dot(vec2(ridge.x,-ridge.y),sun.xz);
        vec3 pines = mix(vec3(.054,.105,.094), vec3(.128,.243,.149), saturate(light));
        sky = mix(pines * sunTint(), skyHorizon(), haze + .041 - .027 * s);
    }
    return sky;
}

vec3 cloudsAndSun(vec3 d, float mu) {
    vec3 sky = skyLight(d);
    vec2 cloud = 1.7 * d.xz / (max(.02, d.y) + .08);
    float puff = cumulus(cloud);
    float cover = smoothstep(season == 3 ? .395 : .535, .71, puff);
    if (ground_cover == 2) cover *= .26;
    float silver = laptop ? 1. - cover : smoothstep(-.04,.17,puff - cumulus(cloud + sun.xz * .19));
    vec3 cloudShade = mix(vec3(.48,.73,1.02), vec3(.57,.278,.215), warmth);
    vec3 clouds = mix(cloudShade, sunTint() * (2.1 + mu), silver);
    sky = mix(sky, clouds, cover * smoothstep(.035,.31,d.y) * .81);
    sky += sunTint() * (1. - .74 * cover) *
           (.98 * pow(mu, 620.) + 23. * smoothstep(.99989, .99995, mu));
    return sky;
}

// Nearer rock layers are opaque. Shade the first one hit by the ray and
// skip the more distant ridges and cloud noise hidden behind it.
vec3 mountains(vec3 d, vec2 ridge, float haze, float mu) {
    vec2 tangent = vec2(-ridge.y, ridge.x);
    float facing = dot(tangent.yx, sun.xz);
    for (int i = 2; i >= 0; --i) {
        float s = float(i);
        float h = ridgeHeight(ridge, s) + .020 * noise(52. * ridge);
        if (!laptop) h += .010 * noise(137. * ridge + s) + .004 * noise(284. * ridge);
        if (d.y >= h) continue;
        vec2 uv = ridge * (1. - .67 * d.y) + tangent * (.32 * d.y) + s;
        uv += .017 * vec2(noise(18. * uv), noise(28. * uv));
        vec2 upSun = tangent * facing - ridge * sun.y;
        float folds = relief(uv);
        float slope = folds - relief(uv + upSun * .009);
        float lit = smoothstep(-.068,.088,slope - .035 * dot(sun.xz,ridge.yx));
        vec3 rock = ground_cover == 2
            ? mix(vec3(.224,.164,.220), vec3(.405,.195,.093), s * .5)
            : mix(vec3(.130,.245,.386),vec3(.044,.109,.111),s * .5);
        vec3 sunlit = mix(vec3(1.),sunTint(),.69) * 1.48;
        rock *= mix(vec3(.74,.82,.98), sunlit, lit);
        rock *= .86 + .53 * folds;
        if (i == 0) {
            float snowline = (season == 3 ? .153 : season == 1 ? .249 : .217)
                           + .032 * noise(19. * ridge) + .019 * noise(112. * uv);
            if (ground_cover == 2) snowline += .026;
            float snow = smoothstep(snowline, snowline + .009, d.y + .072 * (folds - .28));
            rock = mix(rock, mix(vec3(.34,.58,.95), 2.54 * sunTint(), lit), snow);
        }
        float mist = .12 - .046 * s + .092 * (1. - smoothstep(.0,.14,d.y));
        return mix(rock, skyHorizon(), saturate(haze + mist));
    }
    return cloudsAndSun(d, mu);
}

vec3 landscape(vec3 d) {
    float mu = max(0., dot(d, sun));
    if (d.y > .38) return cloudsAndSun(d, mu);
    vec2 ridge = d.zx / max(length(d.xz), .00001);
    float haze = .022 + .32 * pow(mu, 6.) * (.37 + warmth);
    if (d.y < .008 * noise(ridge * 10.) - .003) {
        vec3 moss = season == 3 ? vec3(.213,.361,.17) :
                    season == 2 ? vec3(.46,.36,.115) : vec3(.32,.46,.119);
        if (ground_cover == 2) moss = vec3(.69,.373,.163);
        if (ground_cover == 1) moss = vec3(.114,.205,.065);
        float distanceM = eye.y / max(.009, -d.y);
        vec2 meadow = eye.xz + d.xz * distanceM;
        float textureM = .62 + .48 * noise(meadow * .135) + .42 * noise(meadow * .049);
        vec3 field = moss * textureM * mix(vec3(1.),sunTint(),.69) * (1. - .41 * warmth);
        return mix(field, skyHorizon(), .37 * haze + .15 * (1. - exp(-.025 * distanceM)));
    }
    vec3 sky = mountains(d, ridge, haze, mu);
    if (d.y < .061 && ground_cover != 2) {
        float rise = ground_cover == 1 ? .022 * noise(31. * ridge) : 0.;
        sky = foothills(sky, ridge, d.y - rise, haze);
    }
    return sky;
}

vec3 environment() {
    vec4 a = inverse_vp * vec4(screen, -1., 1.);
    vec4 b = inverse_vp * vec4(screen, 1., 1.);
    vec3 p = a.xyz / a.w;
    vec3 d = normalize(b.xyz / b.w - p);
    if (walk) return landscape(d);

    // Keep an uncluttered drafting surface around the orthographic cutaway.
    vec2 q = (p - d * (p.y + .86) / d.y).xz;
    vec2 ext = max(abs(q + sun.xz * .62) - site, vec2(0.));
    float dist = length(ext);
    vec3 bg = mix(vec3(1.29,1.82,1.86), vec3(2.57,2.92,2.75), .5 - screen.y * .43);
    if (season == 2) bg *= vec3(1.24,1.,.79);
    if (season == 3) bg *= vec3(.89,.97,1.17);
    bg *= mix(vec3(1.), vec3(1.42,.97,.72), warmth);
    float shade = .41 * exp(-dist * 2.1) + .36 * exp(-dist * .49);
    return bg * (1. - shade);
}
