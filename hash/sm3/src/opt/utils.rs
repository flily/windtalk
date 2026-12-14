#[inline(always)]
pub fn p0(x: u32) -> u32 {
    let x1 = x.rotate_left(9);
    let x2 = x.rotate_left(17);
    x ^ x1 ^ x2
}

#[inline(always)]
pub fn p1(x: u32) -> u32 {
    let x1 = x.rotate_left(15);
    let x2 = x.rotate_left(23);
    x ^ x1 ^ x2
}

#[inline(always)]
pub fn ff1(x: u32, y: u32, z: u32) -> u32 {
    x ^ y ^ z
}

#[inline(always)]
pub fn ff2(x: u32, y: u32, z: u32) -> u32 {
    (x & y) | (x & z) | (y & z)
}

#[inline(always)]
pub fn gg1(x: u32, y: u32, z: u32) -> u32 {
    x ^ y ^ z
}

#[inline(always)]
pub fn gg2(x: u32, y: u32, z: u32) -> u32 {
    (x & y) | (!x & z)
}

pub fn expand(b: &[u8], w: &mut [u32; 68]) {
    for i in 0..16 {
        w[i] = ((b[4 * i] as u32) << 24) |
            ((b[4 * i + 1] as u32) << 16) |
            ((b[4 * i + 2] as u32) << 8) |
            (b[4 * i + 3] as u32);
    }

    for j in 16..68 {
        let n1 = p1(w[j - 16] ^ w[j - 9] ^ w[j - 3].rotate_left(15));
        let n2 = w[j - 13].rotate_left(7);

        w[j] = n1 ^ n2 ^ w[j - 6];
    }
}

const A: usize = 0;
const B: usize = 1;
const C: usize = 2;
const D: usize = 3;
const E: usize = 4;
const F: usize = 5;
const G: usize = 6;
const H: usize = 7;

#[inline(always)]
fn cf_round_1(v: [u32; 8], tjj: u32, wj: u32, wj4: u32) -> [u32; 8] {
    let a12 = v[A].rotate_left(12);
    let ss11 = a12
        .wrapping_add(v[E])
        .wrapping_add(tjj);
    let ss1 = ss11.rotate_left(7);
    let ss2 = ss1 ^ a12;
    let tt1 = ff1(v[A], v[B], v[C])
        .wrapping_add(v[D])
        .wrapping_add(ss2)
        .wrapping_add(wj ^ wj4);
    let tt2 = gg1(v[E], v[F], v[G])
        .wrapping_add(v[H])
        .wrapping_add(ss1)
        .wrapping_add(wj);

    // println!("{:08x} {:08x} {:08x} {:08x} {:08x} {:08x} {:08x} {:08x}",
    //     tt1, aa, bb.rotate_left(9), cc, p0(tt2), ee, ff.rotate_left(19), gg);
    [tt1, v[A], v[B].rotate_left(9), v[C], p0(tt2), v[E], v[F].rotate_left(19), v[G]]
}

#[inline(always)]
fn cf_round_2(v: [u32; 8], tjj: u32, wj: u32, wj4: u32) -> [u32; 8] {
    let a12 = v[A].rotate_left(12);
    let ss11 = a12
        .wrapping_add(v[E])
        .wrapping_add(tjj);
    let ss1 = ss11.rotate_left(7);
    let ss2 = ss1 ^ a12;
    let tt1 = ff2(v[A], v[B], v[C])
        .wrapping_add(v[D])
        .wrapping_add(ss2)
        .wrapping_add(wj ^ wj4);
    let tt2 = gg2(v[E], v[F], v[G])
        .wrapping_add(v[H])
        .wrapping_add(ss1)
        .wrapping_add(wj);

    // println!("{:08x} {:08x} {:08x} {:08x} {:08x} {:08x} {:08x} {:08x}",
    //     tt1, aa, bb.rotate_left(9), cc, p0(tt2), ee, ff.rotate_left(19), gg);
    [tt1, v[A], v[B].rotate_left(9), v[C], p0(tt2), v[E], v[F].rotate_left(19), v[G]]
}

pub fn cf(b: &[u8], v: &mut [u32; 8]) {
    let mut w = [0u32; 68];
    expand(b, &mut w);

    let mut vars = *v;

    vars = cf_round_1(vars, 0x79cc4519, w[0], w[4]);
    vars = cf_round_1(vars, 0xf3988a32, w[1], w[5]);
    vars = cf_round_1(vars, 0xe7311465, w[2], w[6]);
    vars = cf_round_1(vars, 0xce6228cb, w[3], w[7]);
    vars = cf_round_1(vars, 0x9cc45197, w[4], w[8]);
    vars = cf_round_1(vars, 0x3988a32f, w[5], w[9]);
    vars = cf_round_1(vars, 0x7311465e, w[6], w[10]);
    vars = cf_round_1(vars, 0xe6228cbc, w[7], w[11]);
    vars = cf_round_1(vars, 0xcc451979, w[8], w[12]);
    vars = cf_round_1(vars, 0x988a32f3, w[9], w[13]);
    vars = cf_round_1(vars, 0x311465e7, w[10], w[14]);
    vars = cf_round_1(vars, 0x6228cbce, w[11], w[15]);
    vars = cf_round_1(vars, 0xc451979c, w[12], w[16]);
    vars = cf_round_1(vars, 0x88a32f39, w[13], w[17]);
    vars = cf_round_1(vars, 0x11465e73, w[14], w[18]);
    vars = cf_round_1(vars, 0x228cbce6, w[15], w[19]);

    vars = cf_round_2(vars, 0x9d8a7a87, w[16], w[20]);
    vars = cf_round_2(vars, 0x3b14f50f, w[17], w[21]);
    vars = cf_round_2(vars, 0x7629ea1e, w[18], w[22]);
    vars = cf_round_2(vars, 0xec53d43c, w[19], w[23]);
    vars = cf_round_2(vars, 0xd8a7a879, w[20], w[24]);
    vars = cf_round_2(vars, 0xb14f50f3, w[21], w[25]);
    vars = cf_round_2(vars, 0x629ea1e7, w[22], w[26]);
    vars = cf_round_2(vars, 0xc53d43ce, w[23], w[27]);
    vars = cf_round_2(vars, 0x8a7a879d, w[24], w[28]);
    vars = cf_round_2(vars, 0x14f50f3b, w[25], w[29]);
    vars = cf_round_2(vars, 0x29ea1e76, w[26], w[30]);
    vars = cf_round_2(vars, 0x53d43cec, w[27], w[31]);
    vars = cf_round_2(vars, 0xa7a879d8, w[28], w[32]);
    vars = cf_round_2(vars, 0x4f50f3b1, w[29], w[33]);
    vars = cf_round_2(vars, 0x9ea1e762, w[30], w[34]);
    vars = cf_round_2(vars, 0x3d43cec5, w[31], w[35]);
    vars = cf_round_2(vars, 0x7a879d8a, w[32], w[36]);
    vars = cf_round_2(vars, 0xf50f3b14, w[33], w[37]);
    vars = cf_round_2(vars, 0xea1e7629, w[34], w[38]);
    vars = cf_round_2(vars, 0xd43cec53, w[35], w[39]);
    vars = cf_round_2(vars, 0xa879d8a7, w[36], w[40]);
    vars = cf_round_2(vars, 0x50f3b14f, w[37], w[41]);
    vars = cf_round_2(vars, 0xa1e7629e, w[38], w[42]);
    vars = cf_round_2(vars, 0x43cec53d, w[39], w[43]);
    vars = cf_round_2(vars, 0x879d8a7a, w[40], w[44]);
    vars = cf_round_2(vars, 0x0f3b14f5, w[41], w[45]);
    vars = cf_round_2(vars, 0x1e7629ea, w[42], w[46]);
    vars = cf_round_2(vars, 0x3cec53d4, w[43], w[47]);
    vars = cf_round_2(vars, 0x79d8a7a8, w[44], w[48]);
    vars = cf_round_2(vars, 0xf3b14f50, w[45], w[49]);
    vars = cf_round_2(vars, 0xe7629ea1, w[46], w[50]);
    vars = cf_round_2(vars, 0xcec53d43, w[47], w[51]);
    vars = cf_round_2(vars, 0x9d8a7a87, w[48], w[52]);
    vars = cf_round_2(vars, 0x3b14f50f, w[49], w[53]);
    vars = cf_round_2(vars, 0x7629ea1e, w[50], w[54]);
    vars = cf_round_2(vars, 0xec53d43c, w[51], w[55]);
    vars = cf_round_2(vars, 0xd8a7a879, w[52], w[56]);
    vars = cf_round_2(vars, 0xb14f50f3, w[53], w[57]);
    vars = cf_round_2(vars, 0x629ea1e7, w[54], w[58]);
    vars = cf_round_2(vars, 0xc53d43ce, w[55], w[59]);
    vars = cf_round_2(vars, 0x8a7a879d, w[56], w[60]);
    vars = cf_round_2(vars, 0x14f50f3b, w[57], w[61]);
    vars = cf_round_2(vars, 0x29ea1e76, w[58], w[62]);
    vars = cf_round_2(vars, 0x53d43cec, w[59], w[63]);
    vars = cf_round_2(vars, 0xa7a879d8, w[60], w[64]);
    vars = cf_round_2(vars, 0x4f50f3b1, w[61], w[65]);
    vars = cf_round_2(vars, 0x9ea1e762, w[62], w[66]);
    vars = cf_round_2(vars, 0x3d43cec5, w[63], w[67]);

    v[0] ^= vars[0];
    v[1] ^= vars[1];
    v[2] ^= vars[2];
    v[3] ^= vars[3];
    v[4] ^= vars[4];
    v[5] ^= vars[5];
    v[6] ^= vars[6];
    v[7] ^= vars[7];
}


#[cfg(test)]
mod tests {
    use super::*;

    use crate::consts::*;
    use crate::test_vectors::*;

    #[test]
    fn test_expand_standard_vector_1() {
        let mut w = [0u32; 68];

        expand(&SV_FILLED_1, &mut w);
        assert_eq!(w, SV_EXPANDED_W);
    }

    #[test]
    fn test_expand_standard_vector_2() {
        let mut w = [0u32; 68];

        expand(&SV_FILLED_2, &mut w);
        assert_eq!(w, SV_EXPANDED_W_2);
    }

    #[test]
    fn test_cf_standard_vector_1() {
        let mut v = IV;
        cf(&SV_FILLED_1, &mut v);
        assert_eq!(v, SV_DIGEST_VECTOR_1);
    }
}
