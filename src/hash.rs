use sha2::{Digest, Sha256};

pub fn fnv1a64(text: &str) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in text.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    h
}

pub fn slot_folder(name: &str) -> String {
    format!("{}~{:016x}", name, fnv1a64(name))
}

pub fn joaat_signed(data: &[u8], seed: u32) -> u32 {
    let mut x = seed;
    for &c in data {
        x = x.wrapping_add((c as i8 as i32) as u32);
        x = x.wrapping_add(x << 10);
        x ^= x >> 6;
    }
    x = x.wrapping_add(x << 3);
    x ^= x >> 11;
    x.wrapping_add(x << 15)
}

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fnv_empty_matches_basis() {
        assert_eq!(fnv1a64(""), 0xcbf29ce484222325);
    }
    #[test]
    fn slot_name_has_lowercase_hash() {
        assert!(slot_folder("SARC0000").starts_with("SARC0000~"));
        assert_eq!(slot_folder("SARC0000").len(), 25);
    }
}
