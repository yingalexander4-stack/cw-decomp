// Shader 01: world pixel shader (ps_3_0), Cube.exe RVA 0x2feb50 (VA 0x006feb50), 1100 bytes.
// cube::CubeShader+0x08, created by 0x00447e10, bound with VS 00 by 0x00447d10 (the default:
// terrain chunks, creatures, items, models). Source: analysis/shaders/01_ps_3_0_2feb50.asm.
// Constants: skyColor1 c0, skyColor2 c1, fogColor c2, alpha c3, shininess c4
// (WorldPsConstants in world_common.wgsl, prepended).
//
// 1. near fog: lerp(vertexColor, fogColor, 0.75 (1 - (1 - sat(1.5 d3 - 0.025))^2)),
//    d3 = texcoord0.z (3D distance^2 * fogScale^2)
// 2. far fade: lerp(that, sky_color(y), smooth(sat(2.5 (dh - 0.6)))^2),
//    dh = texcoord0.w (horizontal distance^2 * fogScale^2)
// 3. if shininess > 0: rgb *= 1 + 0.3 cos(10 y + 5 x + nView.x + nView.y)
// Output alpha is the constant `alpha` (fading, ghosted creatures).
//
// Tagged expedition surfaces add a filtered material finish before fog. Notes against README.md: the shimmer is `sincos` .x, i.e. a
// cosine (the README says sin), and the fog terms read z = 3D and w = horizontal distance.
// The bytecode's frc/mad range reduction before sincos is dropped: WGSL cos takes any angle.

// Staggered joints across neighboring faces. Widths are in game blocks.
// Soft edges and a gradual distance fade keep fine grooves from shimmering.
fn joint(uv: vec2<f32>, size: vec2<f32>, width: f32, aa: f32) -> vec2<f32> {
    let row = floor(uv.y / size.y);
    let tiled = fract(vec2(uv.x / size.x + 0.5 * row, uv.y / size.y));
    let from_low = tiled * size;
    let from_high = (1.0 - tiled) * size;
    let edge = min(min(from_low.x, from_high.x), min(from_low.y, from_high.y));
    let mortar = 1.0 - smoothstep(width - aa, width + aa, edge);
    let bevel = (1.0 - smoothstep(width + aa, width * 2.5 + aa,
                  min(from_low.x, from_high.y))) * (1.0 - mortar);
    return vec2(mortar, bevel);
}

fn surface_finish(kind: u32, uv: vec2<f32>, footprint: f32) -> f32 {
    let aa = max(0.012, footprint * 0.55);
    let fine = 1.0 - smoothstep(0.035, 0.15, footprint);
    let visible = 1.0 - smoothstep(0.10, 0.38, footprint);
    if visible <= 0.0 || kind == 0u { return 1.0; }
    var relief = 0.0;
    switch kind {
        case 1u, 2u: {
            let sand = kind == 2u;
            let joints = joint(uv, select(vec2(2., 1.), vec2(4., 1.), sand), 0.06, aa);
            let tool = select(cos((uv.x + uv.y) * 12.5664),
                              sin(uv.y * 12.5664 + 0.8 * sin(uv.x * 1.5708)), sand);
            relief = -0.23 * joints.x + 0.09 * joints.y + 0.023 * fine * tool;
        }
        case 3u: {
            let joints = joint(uv, vec2(4., 0.5), 0.032, aa);
            let grain = cos(uv.y * 25.1327 + 1.5 * sin(uv.x * 1.5708 + uv.y * 3.14159));
            relief = -0.20 * joints.x + 0.07 * joints.y + 0.047 * fine * grain;
        }
        case 4u: {
            let uv4 = fract(uv * 0.5) * 2.;
            let hem = min(uv4, 2.0 - uv4);
            let edge = min(hem.x, hem.y);
            let rivet_delta = hem - vec2(0.18);
            let rivet = 1.0 - smoothstep(0.052-aa, 0.09+aa, length(rivet_delta));
            relief = -0.18 * (1.0 - smoothstep(0.025-aa, 0.045+aa, edge))
                     + fine * rivet * (0.07 + 0.12 * clamp((rivet_delta.x-rivet_delta.y)*9., -1., 1.));
        }
        case 6u: {
            // A shallow, wavering furrow, with the edge catching a little light.
            // All waves wrap across 32-block chunks and four-block Z phases.
            let drift = 0.095 * sin(uv.y * 1.570796 + uv.x * 0.785398)
                      + 0.036 * sin(uv.y * 3.141593 - uv.x * 1.178097);
            let grain = fract(uv.x * 0.75 + drift);
            let furrow = 1.0 - smoothstep(0.01, 0.15 + aa, abs(grain - 0.46));
            let edge = 1.0 - smoothstep(0.015, 0.12 + aa, abs(grain - 0.62));
            let depth = 0.090 + 0.025 * cos(uv.x * 0.785398 + uv.y * 1.570796);
            relief = -depth * furrow + 0.038 * fine * edge;
        }
        case 5u: {
            let joints = joint(uv, vec2(2., 1.), 0.033, aa);
            let facet = abs(fract(uv.x * 0.5 + uv.y * 0.25) - 0.5);
            relief = -0.18 * joints.x + 0.11 * joints.y + 0.055 * (0.25-facet);
        }
        case 7u: {
            // Original stonework keeps its painted moss and colour variation.
            // A shallow, staggered joint catches the light at walking distance.
            let joints = joint(uv, vec2(2., 1.), 0.048, aa);
            relief = -0.15 * joints.x + 0.05 * joints.y;
        }
        default: {}
    }
    return 1.0 + visible * relief;
}

@fragment
fn fs_main(in: WorldPsIn) -> @location(0) vec4<f32> {
    let sky = sky_color(in.texcoord0.y).xyz;

    var far = smooth01(saturate((in.texcoord0.w - 0.6) * 2.5));
    far = far * far;

    var near = 1.0 - saturate(in.texcoord0.z * 1.5 - 0.025);
    near = (near * -near + 1.0) * 0.75;

    let span = fwidth(in.finish_uv);
    let detail = surface_finish(in.finish, in.finish_uv, max(span.x, span.y));
    let fogged = mix(in.color.xyz * detail, ps.fogColor.xyz, near);
    let c = mix(fogged, sky, far);

    let angle = in.texcoord0.y * 10.0 + in.texcoord0.x * 5.0 + in.texcoord1.y + in.texcoord1.x;
    let shimmer = c * (cos(angle) * 0.3 + 1.0);
    // cmp oC0.xyz, -shininess, r3, r0: -shininess >= 0 keeps the plain colour.
    let rgb = select(shimmer, c, -ps.shininess.x >= 0.0);
    return vec4<f32>(rgb, ps.alpha.x);
}
