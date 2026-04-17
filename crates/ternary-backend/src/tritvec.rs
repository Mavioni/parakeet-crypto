use crate::trit::Trit;
use zeroize::Zeroize;

/// A variable-length vector of trits, packed 32 per u64 word (2 bits each).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TritVec {
    words: Vec<u64>,
    len: usize,
}

impl TritVec {
    /// Create an empty TritVec.
    pub fn new() -> Self {
        TritVec {
            words: Vec::new(),
            len: 0,
        }
    }

    /// Create a TritVec of `n` zero trits.
    pub fn zeros(n: usize) -> Self {
        let word_count = (n + 31) / 32;
        TritVec {
            words: vec![0u64; word_count],
            len: n,
        }
    }

    /// Create a TritVec from a slice of Trits.
    pub fn from_trits(trits: &[Trit]) -> Self {
        let mut tv = Self::zeros(trits.len());
        for (i, &t) in trits.iter().enumerate() {
            tv.set(i, t);
        }
        tv
    }

    /// Number of trits.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the vector is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Get trit at index.
    pub fn get(&self, index: usize) -> Trit {
        assert!(index < self.len, "trit index out of bounds");
        let word_idx = index / 32;
        let bit_idx = (index % 32) * 2;
        let bits = ((self.words[word_idx] >> bit_idx) & 0b11) as u8;
        Trit::from_packed(bits)
    }

    /// Set trit at index.
    pub fn set(&mut self, index: usize, trit: Trit) {
        assert!(index < self.len, "trit index out of bounds");
        let word_idx = index / 32;
        let bit_idx = (index % 32) * 2;
        // Clear the 2-bit slot
        self.words[word_idx] &= !(0b11u64 << bit_idx);
        // Set the new value
        self.words[word_idx] |= (trit.to_packed() as u64) << bit_idx;
    }

    /// Push a trit onto the end.
    pub fn push(&mut self, trit: Trit) {
        let word_idx = self.len / 32;
        if word_idx >= self.words.len() {
            self.words.push(0u64);
        }
        self.len += 1;
        self.set(self.len - 1, trit);
    }

    /// Extract all trits as a Vec<Trit>.
    pub fn to_trits(&self) -> Vec<Trit> {
        (0..self.len).map(|i| self.get(i)).collect()
    }

    /// Access raw packed words (for backend operations).
    pub fn words(&self) -> &[u64] {
        &self.words
    }

    /// Access raw packed words mutably.
    pub fn words_mut(&mut self) -> &mut [u64] {
        &mut self.words
    }

    /// Number of u64 words in the packed representation.
    pub fn word_count(&self) -> usize {
        self.words.len()
    }
}

impl Default for TritVec {
    fn default() -> Self {
        Self::new()
    }
}

impl Zeroize for TritVec {
    fn zeroize(&mut self) {
        self.words.zeroize();
        self.len = 0;
    }
}

impl std::fmt::Display for TritVec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for i in 0..self.len {
            write!(f, "{}", self.get(i))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zeros() {
        let tv = TritVec::zeros(10);
        assert_eq!(tv.len(), 10);
        for i in 0..10 {
            assert_eq!(tv.get(i), Trit::Zero);
        }
    }

    #[test]
    fn test_set_get_roundtrip() {
        let mut tv = TritVec::zeros(100);
        tv.set(0, Trit::Pos);
        tv.set(31, Trit::Neg);  // Last trit in first word
        tv.set(32, Trit::Pos);  // First trit in second word
        tv.set(99, Trit::Neg);  // Last trit

        assert_eq!(tv.get(0), Trit::Pos);
        assert_eq!(tv.get(31), Trit::Neg);
        assert_eq!(tv.get(32), Trit::Pos);
        assert_eq!(tv.get(99), Trit::Neg);
        assert_eq!(tv.get(50), Trit::Zero);
    }

    #[test]
    fn test_from_trits() {
        let trits = vec![Trit::Pos, Trit::Neg, Trit::Zero, Trit::Pos, Trit::Neg];
        let tv = TritVec::from_trits(&trits);
        assert_eq!(tv.len(), 5);
        assert_eq!(tv.to_trits(), trits);
    }

    #[test]
    fn test_push() {
        let mut tv = TritVec::new();
        tv.push(Trit::Pos);
        tv.push(Trit::Neg);
        tv.push(Trit::Zero);
        assert_eq!(tv.len(), 3);
        assert_eq!(tv.get(0), Trit::Pos);
        assert_eq!(tv.get(1), Trit::Neg);
        assert_eq!(tv.get(2), Trit::Zero);
    }

    #[test]
    fn test_word_boundary() {
        // Fill exactly 32 trits (one word), then add one more
        let mut tv = TritVec::zeros(32);
        for i in 0..32 {
            tv.set(i, Trit::Pos);
        }
        assert_eq!(tv.word_count(), 1);
        tv.push(Trit::Neg);
        assert_eq!(tv.word_count(), 2);
        assert_eq!(tv.get(32), Trit::Neg);
    }

    #[test]
    fn test_display() {
        let tv = TritVec::from_trits(&[Trit::Pos, Trit::Neg, Trit::Zero]);
        assert_eq!(format!("{}", tv), "+-0");
    }
}
