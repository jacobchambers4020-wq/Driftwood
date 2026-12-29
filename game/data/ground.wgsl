// Driftwood's ground up close: the island's painted picture is about 14 cm a dot, so near the camera this adds what's finer
// than that, by what kind of ground the colour says it is: rippled sand, blades and clover, pebbles on the paths, grained rock.

fn dw_hash(p: vec3<f32>) -> f32 {
    var q = fract(p * vec3<f32>(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn dw_noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(dw_hash(i), dw_hash(i + vec3(1.0, 0.0, 0.0)), u.x), mix(dw_hash(i + vec3(0.0, 1.0, 0.0)), dw_hash(i + vec3(1.0, 1.0, 0.0)), u.x), u.y);
    let b = mix(mix(dw_hash(i + vec3(0.0, 0.0, 1.0)), dw_hash(i + vec3(1.0, 0.0, 1.0)), u.x), mix(dw_hash(i + vec3(0.0, 1.0, 1.0)), dw_hash(i + vec3(1.0, 1.0, 1.0)), u.x), u.y);
    return mix(a, b, u.z);
}

// Pebbles: how far into the nearest one (0 none, 1 its middle), and its own number.
fn dw_pebble(p: vec2<f32>) -> vec2<f32> {
    let i = floor(p);
    var best = vec2<f32>(0.0, 0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let c = i + vec2<f32>(f32(x), f32(y));
            let k = dw_hash(vec3<f32>(c, 7.0));
            let o = vec2<f32>(dw_hash(vec3<f32>(c, 1.0)), dw_hash(vec3<f32>(c, 2.0)));
            let d = 1.0 - length(p - c - o) / (0.16 + 0.26 * k);
            if (k > 0.45 && d > best.x) { best = vec2<f32>(d, k); }
        }
    }
    return best;
}

fn dw_height(p: vec3<f32>, sand: f32, grass: f32, rock: f32, fine: f32) -> f32 {
    let bend = dw_noise(p * 0.7) * 5.0;
    let ripples = (sin(p.y * 13.0 + p.x * 4.0 + bend) * 0.5 + 0.5) * 0.012;
    let grain = dw_noise(p * 42.0) * 0.005 * fine;
    let tufty = (dw_noise(p * vec3<f32>(24.0, 24.0, 6.0)) + dw_noise(p * 9.0)) * 0.018;
    let stone = (dw_noise(p * 3.1) * 0.10 + dw_noise(p * 9.0) * 0.045 + dw_noise(p * 27.0) * 0.016);
    let lumps = dw_noise(p * 7.0) * 0.016;
    return ripples * sand + tufty * grass + stone * rock + lumps * (1.0 - sand - grass - rock) + grain;
}

fn hearth_surface(s: Surface) -> Surface {
    var o = s;
    let p = s.world;
    let dot_size = length(fwidth(p));
    let near = 1.0 - smoothstep(0.03, 0.22, dot_size);
    let fine = 1.0 - smoothstep(0.006, 0.03, dot_size);
    let c = s.albedo;
    let green = smoothstep(0.02, 0.10, c.g - c.r * 0.92);
    let steep = smoothstep(0.80, 0.66, s.normal.z);
    let rock = max(steep, smoothstep(0.55, 0.80, (c.r - c.b) / max(c.r, 0.02)) * smoothstep(0.30, 0.18, c.g)) * (1.0 - green);
    let sand = smoothstep(0.34, 0.50, c.g) * (1.0 - green) * (1.0 - rock);
    let dirt = clamp(1.0 - green - rock - sand, 0.0, 1.0);

    // bumps, from the slope of the fine height
    let e = max(0.012, dot_size * 0.7);
    let h = dw_height(p, sand, green, rock, fine);
    let slope = vec3<f32>(dw_height(p + vec3(e, 0.0, 0.0), sand, green, rock, fine) - h, dw_height(p + vec3(0.0, e, 0.0), sand, green, rock, fine) - h, dw_height(p + vec3(0.0, 0.0, e), sand, green, rock, fine) - h) / e;
    o.normal = normalize(s.normal - (slope - s.normal * dot(slope, s.normal)) * near * 0.75);

    // colour: flecks of light and dark blades, dry patches, grains, cracks in the rock
    let blade = dw_noise(p * vec3<f32>(55.0, 21.0, 9.0)) * 0.6 + dw_noise(p.yxz * vec3<f32>(47.0, 19.0, 9.0)) * 0.4;
    let clump = dw_noise(p * 5.0);
    let speck = dw_noise(p * 90.0);
    let crack = 1.0 - smoothstep(0.0, 0.10, abs(dw_noise(p * 2.3) - 0.5)) * 1.0;
    var k = 1.0;
    k *= mix(1.0, 0.50 + blade * 0.78 + clump * 0.22, green);
    k *= mix(1.0, 0.90 + speck * 0.20 * fine + 0.05 * (1.0 - fine), sand);
    k *= mix(1.0, 0.76 + dw_noise(p * 11.0) * 0.44, dirt);
    k *= mix(1.0, (0.70 + dw_noise(p * 6.0) * 0.55) * (1.0 - crack * 0.35), rock);
    o.albedo = mix(c, c * k, near);
    o.albedo = mix(o.albedo, o.albedo * vec3<f32>(1.22, 1.02, 0.72), green * near * smoothstep(0.55, 0.85, clump) * 0.6);

    // pebbles on the paths, a few in the sand
    let stones = dw_pebble(p.xy * 6.5);
    let dry = smoothstep(0.7, 1.4, p.z);
    let on = smoothstep(0.0, 0.18, stones.x) * near * dirt * dry * step(0.62, stones.y) * 0.8;
    o.albedo = mix(o.albedo, (c * 0.75 + vec3<f32>(dot(c, vec3<f32>(0.33))) * 0.35) * (0.55 + 0.75 * stones.y) * (0.75 + 0.35 * stones.x), on);
    let under = smoothstep(0.0, 0.10, stones.x + 0.10) * (1.0 - smoothstep(0.0, 0.18, stones.x)) * near * dirt * dry * step(0.62, stones.y);
    o.albedo *= 1.0 - under * 0.35;
    return o;
}
