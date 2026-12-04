//! HID++ 2.0 via a coleção de reports longos do receptor LIGHTSPEED C547.
//! Layout: Solaar hidpp20.OnboardProfiles, OnboardProfile, Button e common.crc16.
use hidapi::{DeviceInfo, HidApi, HidDevice};
use serde_json::{json, Value};
use std::time::{Duration, Instant};
type R<T> = Result<T, String>;
pub fn endpoint(d: &DeviceInfo) -> bool {
    d.vendor_id() == 0x046d
        && matches!(d.product_id(), 0xc547 | 0xc094 | 0xc083 | 0xc08f)
        && (d.usage_page(), d.usage()) == (0xff00, 2)
}
struct Link {
    dev: HidDevice,
    sid: u8,
    slot: u8,
}
impl Link {
    fn call(&self, feature: u8, func: u8, args: &[u8]) -> R<[u8; 16]> {
        let mut frame = [0u8; 20];
        frame[..4].copy_from_slice(&[0x11, self.slot, feature, (func << 4) | self.sid]);
        frame[4..4 + args.len()].copy_from_slice(args);
        if self.dev.write(&frame).map_err(|e| e.to_string())? != 20 {
            return Err("Envio incompleto".into());
        }
        let end = Instant::now() + Duration::from_millis(450);
        while Instant::now() < end {
            let mut b = [0; 64];
            let n = self
                .dev
                .read_timeout(
                    &mut b,
                    end.saturating_duration_since(Instant::now()).as_millis() as i32,
                )
                .map_err(|e| e.to_string())?;
            if n >= 6 && b[1] == self.slot && b[2] == 0xff && b[3..5] == frame[2..4] {
                return Err(format!("HID++ recusou a operação ({:02X})", b[5]));
            }
            if n == 20 && b[..4] == frame[..4] {
                return Ok(b[4..20].try_into().unwrap());
            }
        }
        Err("Sem resposta do mouse. Acorde o mouse e feche outros configuradores.".into())
    }
    fn feature(&self, id: u16) -> R<u8> {
        let idx = self.call(0, 0, &id.to_be_bytes())?[0];
        if idx == 0 {
            Err("Recurso indisponível".into())
        } else {
            Ok(idx)
        }
    }
    fn identity(&self) -> R<Vec<u8>> {
        let id = self.call(self.feature(3)?, 0, &[])?;
        if id[1..5] == [0; 4] || id[1..5] == [255; 4] {
            return Err("Identidade da unidade indisponível".into());
        }
        Ok(id[1..13].to_vec())
    }
    fn name(&self) -> Option<String> {
        let f = self.feature(5).ok()?;
        let n = self.call(f, 0, &[]).ok()?[0] as usize;
        if n == 0 || n > 96 {
            return None;
        }
        let mut s = vec![];
        while s.len() < n {
            let v = self.call(f, 1, &[s.len() as u8]).ok()?;
            s.extend_from_slice(&v[..(n - s.len()).min(16)]);
        }
        String::from_utf8(s).ok()
    }
}
pub fn probe(api: &HidApi, d: &DeviceInfo) -> Option<Value> {
    let mut link = Link {
        dev: d.open_device(api).ok()?,
        sid: 9,
        slot: 1,
    };
    if matches!(d.product_id(), 0xc083 | 0xc08f) {
        for slot in [255, 0] {
            link.slot = slot;
            if let (Ok(unit), Ok(_)) = (link.identity(), link.feature(0x8100)) {
                return Some(
                    json!({"name":link.name().or_else(||d.product_string().map(str::to_owned)).unwrap_or_else(||"Mouse HID++".into()),"online":true,"category":"Mouse","transport":"USB","mouse":true,"battery":false,
                    "unitKey":format!("hidpp-g403:{:02x?}",&unit[..4]),"detail":"Perfil HID++","editor":{"path":d.path().to_string_lossy(),"unit":unit,"slot":slot}}),
                );
            }
        }
        return None;
    }
    let wired = d.product_id() == 0xc094;
    let slots: &[u8] = if wired { &[255, 0] } else { &[1, 2] };
    let f = slots.iter().copied().find_map(|slot| {
        link.slot = slot;
        link.feature(0x1004).ok()
    })?;
    let status = link.call(f, 1, &[]).ok()?;
    let precise = link.call(f, 0, &[]).ok().is_some_and(|r| r[1] & 2 != 0);
    let level = if status[0] <= 100 && (status[0] != 0 || precise) {
        Some(status[0])
    } else {
        None
    };
    let charge = match status[2] {
        0 => "Discharging",
        1 | 2 | 4 => "Charging",
        3 => "Full",
        _ => "Unknown",
    };
    let id = link.identity().ok();
    Some(
        json!({"name":link.name().unwrap_or("Mouse LIGHTSPEED".into()),"online":true,"category":"Mouse","transport":if wired{"USB"}else{"2.4GHz"},"unitKey":id.as_ref().map(|v|format!("hidpp-superlight:{:02x?}",&v[..4])),"level":level,"charge":charge,"battery":true,"modes":["READ_ONLY"],"detail":"LIGHTSPEED · HID++","editor":id.filter(|_|link.feature(0x8100).is_ok()).map(|id|json!({"path":d.path().to_string_lossy(),"unit":id,"slot":link.slot}))}),
    )
}
use crate::profile_data::crc;
fn read_sector(l: &Link, f: u8, sector: u16, size: usize) -> R<Vec<u8>> {
    let mut b = vec![0; size];
    for step in (0..size).step_by(16) {
        let o = step.min(size - 16);
        let [a, c] = sector.to_be_bytes();
        let [h, k] = (o as u16).to_be_bytes();
        b[o..o + 16].copy_from_slice(&l.call(f, 5, &[a, c, h, k])?);
    }
    if crc(&b[..size - 2]).to_be_bytes() != b[size - 2..] {
        return Err("CRC inválido no perfil lido".into());
    }
    Ok(b)
}
fn dpi_values(l: &Link) -> Option<Vec<u16>> {
    let f = l.feature(0x2201).ok()?;
    let r = l.call(f, 1, &[0, 0, 0]).ok()?;
    let mut vals = Vec::new();
    let mut words = r[1..]
        .chunks_exact(2)
        .map(|s| u16::from_be_bytes([s[0], s[1]]));
    while let Some(v) = words.next() {
        if v == 0 {
            break;
        }
        if v >> 13 == 7 {
            let step = v & 8191;
            let last = words.next()?;
            let first = *vals.last()?;
            if step == 0 || last <= first {
                return None;
            }
            vals.extend(
                ((u32::from(first) + u32::from(step))..=u32::from(last))
                    .step_by(step as usize)
                    .map(|x| x as u16),
            );
        } else {
            vals.push(v)
        }
    }
    Some(vals)
}
pub fn edit(req: Value) -> R<Value> {
    let api = HidApi::new().map_err(|e| e.to_string())?;
    let d = api
        .device_list()
        .find(|d| endpoint(d) && Some(d.path().to_string_lossy().as_ref()) == req["path"].as_str())
        .ok_or("Receptor desconectado")?;
    let l = Link {
        dev: d.open_device(&api).map_err(|e| e.to_string())?,
        sid: 11,
        slot: match req["slot"].as_u64() {
            Some(0) if d.product_id() != 0xc547 => 0,
            Some(255) if d.product_id() != 0xc547 => 255,
            Some(1) if d.product_id() == 0xc547 => 1,
            Some(2) if d.product_id() == 0xc547 => 2,
            _ => return Err("Canal inválido".into()),
        },
    };
    if json!(l.identity()?) != req["unit"] {
        return Err("A unidade conectada mudou".into());
    }
    let f = l.feature(0x8100)?;
    let info = l.call(f, 0, &[])?;
    let size = u16::from_be_bytes([info[7], info[8]]) as usize;
    if info[0] != 1 || !(1..=5).contains(&info[1]) || !(64..=512).contains(&size) {
        return Err("Formato de perfil ainda não suportado".into());
    }
    if l.call(f, 2, &[])?[0] != 1 {
        return Err("Ative o modo de memória integrada do mouse para editar este perfil.".into());
    }
    let active = l.call(f, 4, &[])?;
    let sec = u16::from_be_bytes([active[0], active[1]]);
    if sec == 0 || sec >= u16::from(info[6]) {
        return Err("O perfil ativo não está em um setor de usuário gravável.".into());
    }
    // Confirme que o setor ativo pertence ao diretório de perfis habilitados.
    let listed = (0..usize::from(info[3]).min(16)).any(|i| {
        let offset = (i * 4) as u8;
        l.call(f, 5, &[0, 0, 0, offset])
            .is_ok_and(|r| r[..2] == sec.to_be_bytes() && r[2] != 0)
    });
    if !listed {
        return Err("Perfil sem entrada gravável no diretório do mouse.".into());
    }
    let old = read_sector(&l, f, sec, size)?;
    let stages = (0..5)
        .map(|i| u16::from_le_bytes([old[3 + i * 2], old[4 + i * 2]]))
        .collect::<Vec<_>>();
    let rates = l
        .feature(0x8060)
        .and_then(|idx| l.call(idx, 0, &[]))
        .map(|r| {
            (1..=8u8)
                .filter(|i| r[0] & (1 << (i - 1)) != 0)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let allowed = dpi_values(&l).unwrap_or_default();
    let buttons = usize::from(info[5]).min(5);
    let token = json!([sec, old]);
    if req["change"].is_null() {
        return Ok(
            json!({"sector":sec,"token":token,"dpi":stages,"allowed":allowed,"period":old[0],"rates":rates,"buttons":(0..buttons).map(|i|{let p=32+i*4;if old[p..p+3]==[0x80,1,0]{old[p+3]}else{0}}).collect::<Vec<_>>() }),
        );
    }
    if req["token"] != token {
        return Err("Perfil alterado. Reabra o editor.".into());
    }
    let change = &req["change"];
    let v = change["value"]
        .as_u64()
        .and_then(|v| u16::try_from(v).ok())
        .ok_or("Valor inválido")?;
    let i = change["index"].as_u64().unwrap_or(0) as usize;
    let new = crate::profile_data::patch(
        &old,
        change["kind"].as_str(),
        i,
        v,
        &allowed,
        &rates,
        buttons,
    )?;
    if old == new {
        return Ok(json!(true));
    }
    let [a, b] = sec.to_be_bytes();
    let [h, k] = (size as u16).to_be_bytes();
    l.call(f, 6, &[a, b, 0, 0, h, k])?;
    for chunk in new.chunks(16) {
        l.call(f, 7, chunk)?;
    }
    l.call(f, 8, &[])?;
    if read_sector(&l, f, sec, size)? != new {
        return Err("Não foi possível confirmar a gravação".into());
    }
    Ok(json!(true))
}
