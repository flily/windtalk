use crate::consts::*;

use super::utils::cf;

// SM3 hash state structure
pub struct SM3State {
    count: u64,                 // number of bytes processed so far
    offset: usize,              // current offset in the buffer, not processed yet
    buffer: [u8; BLOCK_SIZE],    // buffer to store input data before processing
    v: [u32; OUTPUT_SIZE / 4],   // current hash value (state)
}

impl SM3State {
    pub fn new() -> Self {
        let mut state = Self {
            count: 0,
            offset: 0,
            buffer: [0u8; BLOCK_SIZE],
            v: [0u32; OUTPUT_SIZE / 4],
        };
        state.reset();
        state
    }

    pub fn reset(&mut self) {
        self.count = 0;
        self.offset = 0;
        self.buffer = [0u8; BLOCK_SIZE];
        self.v = IV;
    }

    pub fn update(&mut self, input: &[u8]) {
        self.count += input.len() as u64;

        let mut start = 0;
        if self.offset > 0 {
            let copy_length = (BLOCK_SIZE - self.offset).min(input.len());

            self.buffer[self.offset..self.offset + copy_length].copy_from_slice(&input[..copy_length]);
            if self.offset + copy_length < BLOCK_SIZE {
                self.offset += copy_length;
                return;
            }

            cf(&self.buffer, &mut self.v);
            self.offset = 0;

            start = copy_length;
        }

        while input.len() - start >= BLOCK_SIZE {
            cf(&input[start..start + BLOCK_SIZE], &mut self.v);
            start += BLOCK_SIZE;
        }

        if input.len() - start > 0 {
            let remaining = input.len() - start;
            self.buffer[..remaining].copy_from_slice(&input[start..]);
            self.offset = remaining;
        }
    }

    pub fn finalize(&mut self) {
        if self.offset < BLOCK_SIZE {
            self.buffer[self.offset] = HIGH_ONE_BYTE;
            self.offset += 1;
        }

        if BLOCK_SIZE - self.offset < 8 {
            for i in self.offset..BLOCK_SIZE {
                self.buffer[i] = 0;
            }
            cf(&self.buffer, &mut self.v);
            self.offset = 0;
        }

        self.buffer[self.offset..BLOCK_SIZE].fill(0);
        self.buffer[BLOCK_SIZE - 8..BLOCK_SIZE]
            .copy_from_slice(&(self.count * 8).to_be_bytes());
        cf(&self.buffer, &mut self.v);
    }

    pub fn digest(&self) -> [u8; OUTPUT_SIZE] {
        let mut result = [0u8; OUTPUT_SIZE];
        for (i, &v) in self.v.iter().enumerate() {
            result[i * 4..(i + 1) * 4].copy_from_slice(&v.to_be_bytes());
        }
        result
    }
}

impl Default for SM3State {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use crate::test_vectors::*;
    use super::*;

    #[test]
    fn test_digest_sum_on_standard_vector_1() {
        let mut state = SM3State::new();
        state.update(SV_MESSAGE_1);
        state.finalize();

        assert_eq!(state.v, SV_DIGEST_VECTOR_1);

        let digest = state.digest();
        assert_eq!(digest, SV_DIGEST_RESULT_1);
    }

    #[test]
    fn test_digest_sum_on_standard_vector_2() {
        let mut state = SM3State::new();
        state.update(SV_MESSAGE_2);
        state.finalize();

        assert_eq!(state.v, SV_DIGEST_VECTOR_2);

        let digest = state.digest();
        assert_eq!(digest, SV_DIGEST_RESULT_2);
    }
}
