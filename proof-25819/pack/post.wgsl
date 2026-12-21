// PR #25819 proof: every colour here comes from block_at.
// World pixels: the cell just in front of the surface (water above a seabed) and the cell behind it.
//   water -> blue (darker the fuller), lava -> orange, any other filled block -> magenta tint.
// Top-left: a 96x96 top-down map of the grid around the camera (first filled cell from 8 above
// to 24 below the camera): water blue, lava orange, solid grey by height, camera white.

fn grid_colour(b: GridBlock, base: vec3<f32>) -> vec4<f32> {
    if b.fluid == BLOCK_FLUID_WATER {
        return vec4<f32>(mix(vec3<f32>(0.2, 0.6, 1.0), vec3<f32>(0.0, 0.1, 0.9), f32(b.fluid_level) / 8.0), 1.0);
    }
    if b.fluid == BLOCK_FLUID_LAVA {
        return vec4<f32>(1.0, 0.45, 0.0, 1.0);
    }
    if b.filled {
        return vec4<f32>(mix(base, vec3<f32>(1.0, 0.0, 1.0), 0.35), 1.0);
    }
    return vec4<f32>(base, 0.0);
}

fn post(input: PostInput) -> vec4<f32> {
    let map_px = 480.0;
    let corner = vec2<f32>(24.0, 24.0);
    let m = (input.pixel - corner) / map_px;
    if all(m >= vec2<f32>(0.0)) && all(m < vec2<f32>(1.0)) {
        let xz = vec2<i32>(floor((m - 0.5) * 96.0));
        if xz.x == 0 && xz.y == 0 {
            return vec4<f32>(1.0);
        }
        let cam = block_cell(vec3<f32>(0.0));
        for (var dy = 8; dy >= -24; dy--) {
            let b = block_at(cam + vec3<i32>(xz.x, dy, xz.y));
            if b.fluid == BLOCK_FLUID_WATER {
                return vec4<f32>(0.1, 0.35, 1.0, 1.0);
            }
            if b.fluid == BLOCK_FLUID_LAVA {
                return vec4<f32>(1.0, 0.45, 0.0, 1.0);
            }
            if b.filled {
                let h = f32(dy + 24) / 32.0;
                return vec4<f32>(vec3<f32>(0.15 + 0.7 * h), 1.0);
            }
        }
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    if input.depth <= 0.0 {
        return input.color;
    }
    let pos = view_position(input.uv, input.depth);
    let dir = normalize(pos);
    let front = grid_colour(block_at(block_cell(pos - dir * 0.05)), input.color.rgb);
    if front.a > 0.0 {
        return vec4<f32>(mix(input.color.rgb, front.rgb, 0.7), input.color.a);
    }
    let behind = grid_colour(block_at(block_cell(pos + dir * 0.05)), input.color.rgb);
    if behind.a > 0.0 {
        return vec4<f32>(mix(input.color.rgb, behind.rgb, 0.7), input.color.a);
    }
    return input.color;
}
