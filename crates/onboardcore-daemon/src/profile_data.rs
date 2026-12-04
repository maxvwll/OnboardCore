pub fn crc(b: &[u8]) -> u16 {
    let mut v = 0xffff;
    for x in b {
        v ^= (*x as u16) << 8;
        for _ in 0..8 {
            v = if v & 0x8000 != 0 {
                (v << 1) ^ 0x1021
            } else {
                v << 1
            }
        }
    }
    v
}

pub fn patch(
    old: &[u8],
    kind: Option<&str>,
    i: usize,
    v: u16,
    allowed: &[u16],
    rates: &[u8],
    buttons: usize,
) -> Result<Vec<u8>, &'static str> {
    if old.len() < 64 || buttons > 5 {
        return Err("Perfil inválido");
    }
    let mut new = old.to_vec();
    match kind {
        Some("dpi") if i < 5 && old[3 + 2 * i..5 + 2 * i] != [0, 0] && allowed.contains(&v) => {
            new[3 + 2 * i..5 + 2 * i].copy_from_slice(&v.to_le_bytes())
        }
        Some("rate") if v <= 8 && rates.contains(&(v as u8)) => new[0] = v as u8,
        Some("button") if i >= 2 && i < buttons && [1, 2, 4, 8, 16].contains(&v) => {
            new[32 + 4 * i..36 + 4 * i].copy_from_slice(&[128, 1, 0, v as u8])
        }
        _ => return Err("Ajuste fora das capacidades do perfil"),
    }

    let size = new.len();
    let sum = crc(&new[..size - 2]);
    new[size - 2..].copy_from_slice(&sum.to_be_bytes());
    Ok(new)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_crc() {
        assert_eq!(crc(b"123456789"), 0x29b1);
    }
    #[test]
    fn writes_only_selected_field_and_checksum() {
        let old = [0x77; 256];
        for (kind, i, v, start, bytes) in [
            ("dpi", 3, 800, 9, vec![32, 3]),
            ("rate", 0, 2, 0, vec![2]),
            ("button", 4, 8, 48, vec![128, 1, 0, 8]),
        ] {
            let actual = patch(&old, Some(kind), i, v, &[800], &[2], 5).unwrap();
            let mut want = old;
            want[start..start + bytes.len()].copy_from_slice(&bytes);
            assert_eq!(actual[..254], want[..254]);
            assert_eq!(actual[254..], crc(&actual[..254]).to_be_bytes());
        }
    }
    #[test]
    fn rejects_primary_buttons_disabled_slots_and_unadvertised_rates() {
        for (kind, i, v) in [
            ("button", 0, 8),
            ("button", 1, 4),
            ("rate", 0, 8),
            ("dpi", 0, 800),
        ] {
            assert!(patch(&[0; 255], Some(kind), i, v, &[800], &[1], 5).is_err());
        }
    }
}
