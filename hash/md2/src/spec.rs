use crate::consts::*;

pub struct MD2State {
    count: usize,
    state: [u8; 16],
    checksum: [u8; 16],
    buffer: [u8; 16],
}

fn md2_transform(state: &mut [u8; 16], checksum: &mut [u8; 16], block: &[u8]) {
    let mut x: [u8; 48] = [0; 48];
    x[0..16].copy_from_slice(state);
    x[16..32].copy_from_slice(block);
    for i in 0..16 {
        x[32 + i] = state[i] ^ block[i];
    }

    let mut t = 0;
    for i in 0..18 {
        for j in 0..48 {
            x[j] ^= PI_SUBSTITUTION[t];
            t = x[j] as usize;
        }

        t = (t + i) & 0xff;
    }

    state.copy_from_slice(&x[0..16]);

    t = checksum[15] as usize;
    for i in 0..16 {
        checksum[i] ^= PI_SUBSTITUTION[t ^ block[i] as usize];
        t = checksum[i] as usize;
    }
}

impl MD2State {
    pub fn new() -> Self {
        Self {
            count: 0,
            state: [0; 16],
            checksum: [0; 16],
            buffer: [0; 16],
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new()
    }

    pub fn update(&mut self, input: &[u8]) {
        let mut index = self.count;
        self.count = (index + input.len()) & 0x0f;
        let part_len = 16 - index;

        let mut i = 0;
        if input.len() >= part_len {
            self.buffer[index..16].copy_from_slice(&input[i..i + part_len]);
            md2_transform(&mut self.state, &mut self.checksum, &self.buffer);

            i = part_len;
            while i + 15 < input.len() {
                md2_transform(&mut self.state, &mut self.checksum, &input[i..i + 16]);
                index = 0;
                i += 16;
            }

        } else {
            i = 0;
        }

        self.buffer[index..16.min(index + input.len() - i)].copy_from_slice(&input[i..input.len()]);
    }

    pub fn finalize(&mut self) {
        let index = self.count;
        let pad_len = 16 - index;
        let mut padding = [0u8; 16];
        for i in 0..pad_len {
            padding[i] = pad_len as u8;
        }

        self.update(&padding[0..pad_len]);
        let ck = self.checksum;
        self.update(&ck);
    }

    pub fn digest(&self) -> [u8; 16] {
        self.state
    }
}

impl Default for MD2State {
    fn default() -> Self {
        Self::new()
    }
}

pub fn sum<T: AsRef<[u8]>>(data: T) -> [u8; 16] {
    let mut md2 = MD2State::new();
    md2.update(data.as_ref());
    md2.finalize();
    md2.digest()
}

pub fn hex_sum<T: AsRef<[u8]>>(data: T) -> String {
    let sum = sum(data);
    sum.iter().map(|b| format!("{:02x}", b)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_md2() {
        assert_eq!(hex_sum(""), "8350e5a3e24c153df2275c9f80692773");
        assert_eq!(hex_sum("a"), "32ec01ec4a6dac72c0ab96fb34c0b5d1");
        assert_eq!(hex_sum("abc"), "da853b0d3f88d99b30283a69e6ded6bb");
        assert_eq!(hex_sum("message digest"), "ab4f496bfb2a530b219ff33031fe06b0");
        assert_eq!(hex_sum("abcdefghijklmnopqrstuvwxyz"),
            "4e8ddff3650292ab5a4108c3aa47940b");
        assert_eq!(hex_sum("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789"),
            "da33def2a42df13975352846c30338cd");
        assert_eq!(hex_sum("12345678901234567890123456789012345678901234567890123456789012345678901234567890"),
            "d5976f79d83d3a0dc9806c3c66f3efd8");
    }
}
