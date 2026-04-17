use crate::trit::Trit;
use crate::tritvec::TritVec;

/// Encode a TritVec into compact wire format: 5 trits per byte.
///
/// Each group of 5 trits is interpreted as a balanced ternary number
/// and mapped to a value in 0..242 (3^5 - 1), stored as a single byte.
///
/// This is 20% more compact than naive 2-bit-per-trit packing.
pub fn tritpack_encode(tv: &TritVec) -> Vec<u8> {
    let mut bytes = Vec::with_capacity((tv.len() + 4) / 5);
    let mut i = 0;

    while i + 5 <= tv.len() {
        let mut val: u8 = 0;
        for j in 0..5 {
            let t = (tv.get(i + j).to_i8() + 1) as u8; // 0, 1, 2
            val = val * 3 + t;
        }
        bytes.push(val);
        i += 5;
    }

    // Handle remaining trits (0-4)
    if i < tv.len() {
        let remaining = tv.len() - i;
        let mut val: u8 = 0;
        for j in 0..remaining {
            let t = (tv.get(i + j).to_i8() + 1) as u8;
            val = val * 3 + t;
        }
        bytes.push(val);
        // Store remaining count in a trailing byte
        bytes.push(remaining as u8);
    } else {
        // No remainder — push 0 to indicate clean boundary
        bytes.push(0);
    }

    bytes
}

/// Decode compact wire format back to a TritVec.
pub fn tritpack_decode(bytes: &[u8]) -> TritVec {
    if bytes.is_empty() {
        return TritVec::new();
    }

    let remainder = *bytes.last().unwrap() as usize;
    let data_bytes = &bytes[..bytes.len() - 1];

    let mut tv = TritVec::new();

    for (idx, &byte) in data_bytes.iter().enumerate() {
        let is_last = idx == data_bytes.len() - 1 && remainder > 0;
        let count = if is_last { remainder } else { 5 };

        // Decode byte into `count` trits
        let mut val = byte;
        let mut trits = [Trit::Zero; 5];
        for j in (0..count).rev() {
            let t = (val % 3) as i8 - 1;
            trits[j] = Trit::from_i8(t);
            val /= 3;
        }
        for j in 0..count {
            tv.push(trits[j]);
        }
    }

    tv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roundtrip_exact_boundary() {
        // 10 trits = exactly 2 groups of 5
        let trits = vec![
            Trit::Pos, Trit::Neg, Trit::Zero, Trit::Pos, Trit::Neg,
            Trit::Zero, Trit::Pos, Trit::Pos, Trit::Neg, Trit::Zero,
        ];
        let tv = TritVec::from_trits(&trits);
        let encoded = tritpack_encode(&tv);
        let decoded = tritpack_decode(&encoded);
        assert_eq!(decoded.to_trits(), trits);
    }

    #[test]
    fn test_roundtrip_with_remainder() {
        // 7 trits = 1 group of 5 + 2 remaining
        let trits = vec![
            Trit::Pos, Trit::Neg, Trit::Zero, Trit::Pos, Trit::Neg,
            Trit::Zero, Trit::Pos,
        ];
        let tv = TritVec::from_trits(&trits);
        let encoded = tritpack_encode(&tv);
        let decoded = tritpack_decode(&encoded);
        assert_eq!(decoded.to_trits(), trits);
    }

    #[test]
    fn test_empty() {
        let tv = TritVec::new();
        let encoded = tritpack_encode(&tv);
        let decoded = tritpack_decode(&encoded);
        assert_eq!(decoded.len(), 0);
    }

    #[test]
    fn test_compactness() {
        // 100 trits: naive 2-bit = 25 bytes, tritpack = 20 data bytes + 1 trailer = 21 bytes
        let tv = TritVec::zeros(100);
        let encoded = tritpack_encode(&tv);
        assert!(encoded.len() <= 22, "TritPack should be compact: got {} bytes", encoded.len());
    }
}
