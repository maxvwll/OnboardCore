//! Input reports DS4 conforme hid-playstation.c. Retorna dados no layout de XInput.
#[derive(Debug, Default, PartialEq)]
pub struct State {
    pub buttons: u16,
    pub axes: [i16; 4],
    pub triggers: [u8; 2],
}
pub fn decode(data: &[u8], bt: bool) -> Option<State> {
    let p = match (bt, data.first(), data.len()) {
        (false, Some(1), 64) => &data[1..],
        (true, Some(0x11), 78) => {
            let mut crc = u32::MAX;
            for byte in std::iter::once(&0xa1).chain(&data[..74]) {
                crc ^= u32::from(*byte);
                for _ in 0..8 {
                    crc = (crc >> 1) ^ (0xedb88320 & 0u32.wrapping_sub(crc & 1));
                }
            }
            if !crc != u32::from_le_bytes(data[74..].try_into().ok()?) {
                return None;
            }
            &data[3..]
        }
        _ => return None,
    };
    let mut buttons = *([1, 9, 8, 10, 2, 6, 4, 5, 0].get((p[4] & 15) as usize)?);
    for (byte, mask, flag) in [
        (4, 16, 0x4000),
        (4, 32, 0x1000),
        (4, 64, 0x2000),
        (4, 128, 0x8000),
        (5, 1, 0x100),
        (5, 2, 0x200),
        (5, 16, 0x20),
        (5, 32, 0x10),
        (5, 64, 0x40),
        (5, 128, 0x80),
        (6, 1, 0x400),
    ] {
        if p[byte] & mask != 0 {
            buttons |= flag;
        }
    }
    let axis = |v: u8| {
        let delta = i32::from(v) - 128;
        if delta < 0 {
            (delta * 256) as i16
        } else {
            (delta * 32767 / 127) as i16
        }
    };
    Some(State {
        buttons,
        axes: [
            axis(p[0]),
            axis(p[1]).saturating_neg(),
            axis(p[2]),
            axis(p[3]).saturating_neg(),
        ],
        triggers: [p[7], p[8]],
    })
}
#[test]
fn cross_triggers_and_neutral() {
    let mut buf = [0; 64];
    buf[0] = 1;
    buf[1..5].fill(128);
    buf[5] = 0x28;
    buf[8] = 120;
    assert_eq!(
        decode(&buf, false),
        Some(State {
            buttons: 0x1000,
            axes: [0; 4],
            triggers: [120, 0]
        })
    );
    assert!(decode(&buf, true).is_none());
    assert!(decode(&buf[..6], false).is_none());
}
