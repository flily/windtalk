use crate::consts::*;

#[inline]
pub fn p0(x: u32) -> u32 {
    let x1 = x.rotate_left(9);
    let x2 = x.rotate_left(17);
    x ^ x1 ^ x2
}

#[inline]
pub fn p1(x: u32) -> u32 {
    let x1 = x.rotate_left(15);
    let x2 = x.rotate_left(23);
    x ^ x1 ^ x2
}

#[inline]
pub fn ff1(x: u32, y: u32, z: u32) -> u32 {
    x ^ y ^ z
}

#[inline]
pub fn ff2(x: u32, y: u32, z: u32) -> u32 {
    (x & y) | (x & z) | (y & z)
}

#[inline]
pub fn gg1(x: u32, y: u32, z: u32) -> u32 {
    x ^ y ^ z
}

#[inline]
pub fn gg2(x: u32, y: u32, z: u32) -> u32 {
    (x & y) | (!x & z)
}

pub fn expand(b: &[u8], w: &mut [u32; 68], wp: &mut [u32; 64]) {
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

    for j in 0..64 {
        wp[j] = w[j] ^ w[j + 4];
    }
}

pub fn cf(b: &[u8], v: &mut [u32; 8]) {
    let mut w = [0u32; 68];
    let mut wp = [0u32; 64];
    expand(b, &mut w, &mut wp);

    let (mut aa, mut bb, mut cc, mut dd) = (v[0], v[1], v[2], v[3]);
    let (mut ee, mut ff, mut gg, mut hh) = (v[4], v[5], v[6], v[7]);

    for j in 0..16 {
        let a12 = aa.rotate_left(12);
        let ss11 = a12
            .wrapping_add(ee)
            .wrapping_add(TJ[j]);
        let ss1 = ss11.rotate_left(7);
        let ss2 = ss1 ^ a12;
        let tt1 = ff1(aa, bb, cc)
            .wrapping_add(dd)
            .wrapping_add(ss2)
            .wrapping_add(wp[j]);
        let tt2 = gg1(ee, ff, gg)
            .wrapping_add(hh)
            .wrapping_add(ss1)
            .wrapping_add(w[j]);

        (aa, bb, cc, dd) = (tt1, aa, bb.rotate_left(9), cc);
        (ee, ff, gg, hh) = (p0(tt2), ee, ff.rotate_left(19), gg);

        // println!("[{}], {:08x} {:08x} {:08x} {:08x} {:08x} {:08x} {:08x} {:08x}",
        //     j, aa, bb, cc, dd, ee, ff, gg, hh);
    }

    for j in 16..64 {
        let a12 = aa.rotate_left(12);
        let ss11 = a12
            .wrapping_add(ee)
            .wrapping_add(TJ[j]);
        let ss1 = ss11.rotate_left(7);
        let ss2 = ss1 ^ a12;
        let tt1 = ff2(aa, bb, cc)
            .wrapping_add(dd)
            .wrapping_add(ss2)
            .wrapping_add(wp[j]);
        let tt2 = gg2(ee, ff, gg)
            .wrapping_add(hh)
            .wrapping_add(ss1)
            .wrapping_add(w[j]);

        (aa, bb, cc, dd) = (tt1, aa, bb.rotate_left(9), cc);
        (ee, ff, gg, hh) = (p0(tt2), ee, ff.rotate_left(19), gg);

        // println!("[{}], {:08x} {:08x} {:08x} {:08x} {:08x} {:08x} {:08x} {:08x}",
        //     j, aa, bb, cc, dd, ee, ff, gg, hh);
    }

    v[0] ^= aa;
    v[1] ^= bb;
    v[2] ^= cc;
    v[3] ^= dd;
    v[4] ^= ee;
    v[5] ^= ff;
    v[6] ^= gg;
    v[7] ^= hh;
}


#[cfg(test)]
mod tests {
    use super::*;

    use crate::test_vectors::*;

    #[test]
    fn test_expand_standard_vector_1() {
        let mut w = [0u32; 68];
        let mut wp = [0u32; 64];

        expand(&SV_FILLED_1, &mut w, &mut wp);
        assert_eq!(w, SV_EXPANDED_W);
        assert_eq!(wp, SV_EXPANDED_WP);
    }

    #[test]
    fn test_expand_standard_vector_2() {
        let mut w = [0u32; 68];
        let mut wp = [0u32; 64];

        expand(&SV_FILLED_2, &mut w, &mut wp);
        assert_eq!(w, SV_EXPANDED_W_2);
        assert_eq!(wp, SV_EXPANDED_WP_2);
    }

    #[test]
    fn test_cf_standard_vector_1() {
        let mut v = IV;
        cf(&SV_FILLED_1, &mut v);
        assert_eq!(v, SV_DIGEST_VECTOR_1);
    }
}
