use crate::*;
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub enum DriverError {
    Unsupported,
    Disconnected,
    InvalidSetting,
    UnverifiedWrite,
    Io(String),
}

/// Sessão vinculada ao endpoint selecionado. Apenas o plugin conhece o protocolo.
pub trait DeviceDriver {
    fn snapshot(&self) -> DeviceSnapshot;
    /// Retornar Ok somente após confirmação de gravação no dispositivo.
    fn write_onboard(&mut self, _setting: &Setting) -> Result<(), DriverError> {
        Err(DriverError::Unsupported)
    }
}

pub struct GenericHidDriver(pub Endpoint);
impl DeviceDriver for GenericHidDriver {
    fn snapshot(&self) -> DeviceSnapshot {
        let mut capabilities = DeviceCapabilities::default();
        let mut battery = BatteryState::default();
        if let (ConnectionType::Bluetooth, Some(service)) = (self.0.connection, &self.0.ble_battery)
        {
            capabilities.battery_level = service.level_available;
            capabilities.charge_state = service.charge_available;
            if service.level_available {
                battery.level = service.sample.level;
            }
            if service.charge_available {
                battery.charge = service.sample.charge;
            }
        }
        DeviceSnapshot {
            endpoint: self.0.clone(),
            category: self.0.category(),
            driver: "generic",
            capabilities,
            battery,
            online: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MatchKey {
    VidPid(u16, u16),
    Usage(u16, u16),
    Class(DeviceCategory),
}

/// A factory faz o probe somente no canal permitido. None indica revisão, função
/// ou transporte incompatível. Erro de I/O é comunicado separadamente.
pub type Probe = fn(&Endpoint) -> Result<Option<Box<dyn DeviceDriver>>, DriverError>;

#[derive(Default)]
pub struct DriverRegistry {
    plugins: BTreeMap<MatchKey, Probe>,
}

impl DriverRegistry {
    pub fn register(&mut self, key: MatchKey, probe: Probe) -> Result<(), MatchKey> {
        use std::collections::btree_map::Entry;
        match self.plugins.entry(key) {
            Entry::Vacant(entry) => {
                entry.insert(probe);
                Ok(())
            }
            Entry::Occupied(_) => Err(key),
        }
    }
    pub fn resolve(&self, endpoint: &Endpoint) -> Result<Box<dyn DeviceDriver>, DriverError> {
        let keys = [
            endpoint.vid_pid.map(|(v, p)| MatchKey::VidPid(v, p)),
            endpoint.usage.map(|(p, u)| MatchKey::Usage(p, u)),
            Some(MatchKey::Class(endpoint.category())),
        ];
        for key in keys.into_iter().flatten() {
            if let Some(probe) = self.plugins.get(&key) {
                if let Some(driver) = probe(endpoint)? {
                    return Ok(driver);
                }
            }
        }
        Ok(Box::new(GenericHidDriver(endpoint.clone())))
    }
}
