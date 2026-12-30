//! The game's names are 32-bit hashes (Jenkins one at a time).

/// Hash of the name in lower case, as almost everywhere in the game.
pub const fn joaat(name: &str) -> u32 {
    hash(name.as_bytes(), true)
}

/// Hash of the name as it is.
pub const fn joaat_exact(name: &str) -> u32 {
    hash(name.as_bytes(), false)
}

const fn hash(name: &[u8], lower: bool) -> u32 {
    let mut hash = 0u32;
    let mut at = 0;
    while at < name.len() {
        let byte = if lower { name[at].to_ascii_lowercase() } else { name[at] };
        hash = hash.wrapping_add(byte as u32);
        hash = hash.wrapping_add(hash << 10);
        hash ^= hash >> 6;
        at += 1;
    }
    hash = hash.wrapping_add(hash << 3);
    hash ^= hash >> 11;
    hash.wrapping_add(hash << 15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_names() {
        assert_eq!(joaat("adder"), 0xB779_A091);
        assert_eq!(joaat("ADDER"), joaat("adder"));
        assert_ne!(joaat_exact("ADDER"), joaat("adder"));
    }
}
