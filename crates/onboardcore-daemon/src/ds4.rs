//! Sony DS4. Layout conforme drivers/hid/hid-playstation.c (Linux).
use onboardcore_core::{BatteryState, ChargeState, Percent};

pub fn decode(report: &[u8], bluetooth: bool) -> Option<BatteryState> {
    let status = match (bluetooth, report.first(), report.len()) {
        (false, Some(1), 64) => report[30],
        (true, Some(0x11), 78) => {
            let expected = u32::from_le_bytes(report[74..].try_into().ok()?);
            if checksum(&report[..74]) != expected {
                return None;
            }
            report[32]
        }
        _ => return None,
    };
    let bin = status & 15;
    let powered = status & 16 != 0;
    let (level, charge) = match (powered, bin) {
        (true, 11) => (100, ChargeState::Full),
        (on, 0..=10) => (
            (bin * 10 + 5).min(100),
            if on {
                ChargeState::Charging
            } else {
                ChargeState::Discharging
            },
        ),
        _ => return None,
    };
    Some(BatteryState {
        level: Percent::new(level),
        charge,
    })
}
fn checksum(payload: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for b in std::iter::once(&0xa1).chain(payload) {
        crc ^= u32::from(*b);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    !crc
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn usb_states() {
        let mut r = [0; 64];
        r[0] = 1;
        for (status, level, state) in [
            (4, 45, ChargeState::Discharging),
            (0x14, 45, ChargeState::Charging),
            (0x1b, 100, ChargeState::Full),
        ] {
            r[30] = status;
            let b = decode(&r, false).unwrap();
            assert_eq!(b.level.unwrap().get(), level);
            assert_eq!(b.charge, state);
        }
        r[30] = 0x1f;
        assert!(decode(&r, false).is_none());
        assert!(decode(&r[..10], false).is_none());
    }
    #[test]
    fn bt_checks_layout_and_crc() {
        let mut r = [0; 78];
        r[0] = 0x11;
        r[32] = 7;
        let crc = checksum(&r[..74]);
        r[74..].copy_from_slice(&crc.to_le_bytes());
        assert_eq!(decode(&r, true).unwrap().level.unwrap().get(), 75);
        r[32] = 9;
        assert!(decode(&r, true).is_none());
        assert!(decode(&[1; 10], true).is_none());
    }
}
