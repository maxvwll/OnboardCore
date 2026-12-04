use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DeviceCategory {
    Mouse,
    Keyboard,
    Controller,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionType {
    Usb,
    Radio24Ghz,
    Bluetooth,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PersistenceMode {
    Onboard,
    Live,
    ReadOnly,
}

impl PersistenceMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Onboard => "ONBOARD",
            Self::Live => "LIVE",
            Self::ReadOnly => "READ_ONLY",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Percent(u8);
impl Percent {
    pub fn new(value: u8) -> Option<Self> {
        (value <= 100).then_some(Self(value))
    }
    pub fn get(self) -> u8 {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ChargeState {
    Charging,
    Discharging,
    Full,
    #[default]
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct BatteryState {
    pub level: Option<Percent>,
    pub charge: ChargeState,
}

/// Evidência coletada pelo adaptador GATT. Capacidade e leitura recente são independentes.
#[derive(Clone, Debug, Default)]
pub struct BatteryService {
    pub level_available: bool,
    pub charge_available: bool,
    pub sample: BatteryState,
}

#[derive(Clone, Debug)]
pub struct Endpoint {
    pub path: String,
    pub serial: Option<String>,
    pub container_id: Option<String>,
    pub product: Option<String>,
    pub manufacturer: Option<String>,
    pub vid_pid: Option<(u16, u16)>,
    pub usage: Option<(u16, u16)>,
    pub os_class: Option<DeviceCategory>,
    pub connection: ConnectionType,
    pub ble_battery: Option<BatteryService>,
}
impl Endpoint {
    pub fn category(&self) -> DeviceCategory {
        match self.usage {
            Some((1, 2)) => DeviceCategory::Mouse,
            Some((1, 6 | 7)) => DeviceCategory::Keyboard,
            Some((1, 4 | 5 | 8)) => DeviceCategory::Controller,
            _ => self.os_class.unwrap_or(DeviceCategory::Other),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Feature {
    DpiStages,
    ButtonMap,
    ProfileSlot,
}

/// Ausência do par (ajuste, modo) significa controle oculto naquele modo.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeviceCapabilities {
    pub battery_level: bool,
    pub charge_state: bool,
    writable: BTreeSet<(Feature, PersistenceMode)>,
}
impl DeviceCapabilities {
    pub fn enable(&mut self, feature: Feature, mode: PersistenceMode) -> bool {
        match mode {
            PersistenceMode::ReadOnly => false,
            PersistenceMode::Live if feature != Feature::ButtonMap => false,
            _ => self.writable.insert((feature, mode)),
        }
    }
    pub fn supports(&self, feature: Feature, mode: PersistenceMode) -> bool {
        self.writable.contains(&(feature, mode))
    }
    pub fn modes(&self) -> BTreeSet<PersistenceMode> {
        if self.writable.is_empty() {
            return [PersistenceMode::ReadOnly].into();
        }
        self.writable.iter().map(|(_, mode)| *mode).collect()
    }
}

#[derive(Clone, Debug)]
pub struct DeviceSnapshot {
    pub endpoint: Endpoint,
    pub category: DeviceCategory,
    pub driver: &'static str,
    pub capabilities: DeviceCapabilities,
    pub battery: BatteryState,
    pub online: bool,
}

/// A origem atesta que o valor pertence à unidade, é único e estável nos
/// transportes comparados. Serial bruto de interface/receptor não satisfaz isso.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedUnitId {
    pub namespace: String,
    pub value: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdentityMatch {
    SameUnit,
    DifferentUnits,
    Inconclusive,
}
pub fn compare_units(
    first: Option<&VerifiedUnitId>,
    second: Option<&VerifiedUnitId>,
) -> IdentityMatch {
    match (first, second) {
        (Some(a), Some(b))
            if !a.namespace.is_empty()
                && a.namespace == b.namespace
                && !a.value.is_empty()
                && !b.value.is_empty() =>
        {
            if a.value == b.value {
                IdentityMatch::SameUnit
            } else {
                IdentityMatch::DifferentUnits
            }
        }
        _ => IdentityMatch::Inconclusive,
    }
}
