use crate::*;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Setting {
    DpiStages(Vec<u16>),
    ButtonMap { source: u16, target: u16 },
    ProfileSlot(u8),
}
impl Setting {
    fn feature(&self) -> Feature {
        match self {
            Self::DpiStages(_) => Feature::DpiStages,
            Self::ButtonMap { .. } => Feature::ButtonMap,
            Self::ProfileSlot(_) => Feature::ProfileSlot,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scope {
    Global,
    ForegroundApp(String),
}

/// Um engine por sessão de conexão. Drop descarta todas as regras LIVE.
/// O backend entrega somente eventos atribuíveis àquele periférico.
pub struct ProfileEngine {
    driver: Box<dyn DeviceDriver>,
    live: BTreeMap<(Scope, u16), u16>,
}
impl ProfileEngine {
    pub fn new(driver: Box<dyn DeviceDriver>) -> Self {
        Self {
            driver,
            live: BTreeMap::new(),
        }
    }
    pub fn apply(
        &mut self,
        mode: PersistenceMode,
        scope: Scope,
        setting: Setting,
    ) -> Result<(), DriverError> {
        let snapshot = self.driver.snapshot();
        if !snapshot.online {
            return Err(DriverError::Disconnected);
        }
        if !snapshot.capabilities.supports(setting.feature(), mode) {
            return Err(DriverError::Unsupported);
        }
        if let Setting::DpiStages(stages) = &setting {
            if stages.is_empty() || stages.contains(&0) {
                return Err(DriverError::InvalidSetting);
            }
        }
        match (mode, scope, setting) {
            (PersistenceMode::Onboard, Scope::Global, setting) => {
                self.driver.write_onboard(&setting)
            }
            (PersistenceMode::Live, scope, Setting::ButtonMap { source, target }) => {
                self.live.insert((scope, source), target);
                Ok(())
            }
            _ => Err(DriverError::Unsupported),
        }
    }
    /// O adaptador fornece o caminho canônico do processo em foco.
    pub fn mapped_button(&self, foreground: Option<&str>, source: u16) -> Option<u16> {
        foreground
            .and_then(|app| {
                self.live
                    .get(&(Scope::ForegroundApp(app.to_owned()), source))
            })
            .or_else(|| self.live.get(&(Scope::Global, source)))
            .copied()
    }
    pub fn clear_live(&mut self) {
        self.live.clear();
    }
}
