use onboardcore_core::*;
use std::{cell::RefCell, rc::Rc};

fn endpoint() -> Endpoint {
    Endpoint {
        path: "mock-a".into(),
        vid_pid: Some((111, 222)),
        usage: Some((1, 2)),
        os_class: None,
        product: Some("Nome variável".into()),
        manufacturer: None,
        serial: None,
        container_id: None,
        connection: ConnectionType::Usb,
        ble_battery: None,
    }
}

struct Mock {
    snapshot: DeviceSnapshot,
    memory: Rc<RefCell<Vec<Setting>>>,
    fail: bool,
}
impl DeviceDriver for Mock {
    fn snapshot(&self) -> DeviceSnapshot {
        self.snapshot.clone()
    }
    fn write_onboard(&mut self, s: &Setting) -> Result<(), DriverError> {
        if self.fail {
            return Err(DriverError::UnverifiedWrite);
        }
        self.memory.borrow_mut().push(s.clone());
        Ok(())
    }
}
fn mock(ep: &Endpoint, name: &'static str) -> Mock {
    let mut snapshot = GenericHidDriver(ep.clone()).snapshot();
    snapshot.driver = name;
    snapshot
        .capabilities
        .enable(Feature::DpiStages, PersistenceMode::Onboard);
    snapshot
        .capabilities
        .enable(Feature::ButtonMap, PersistenceMode::Live);
    Mock {
        snapshot,
        memory: Default::default(),
        fail: false,
    }
}
fn by_id(e: &Endpoint) -> Result<Option<Box<dyn DeviceDriver>>, DriverError> {
    Ok(Some(Box::new(mock(e, "id"))))
}
fn by_usage(e: &Endpoint) -> Result<Option<Box<dyn DeviceDriver>>, DriverError> {
    Ok(Some(Box::new(mock(e, "usage"))))
}
fn by_class(e: &Endpoint) -> Result<Option<Box<dyn DeviceDriver>>, DriverError> {
    Ok(Some(Box::new(mock(e, "class"))))
}

#[test]
fn registry_orders_candidates_independently_of_registration_or_label() {
    let mut r = DriverRegistry::default();
    r.register(MatchKey::Class(DeviceCategory::Mouse), by_class)
        .unwrap();
    r.register(MatchKey::Usage(1, 2), by_usage).unwrap();
    r.register(MatchKey::VidPid(111, 222), by_id).unwrap();
    let mut e = endpoint();
    let driver = |e: &Endpoint| r.resolve(e).unwrap().snapshot().driver;
    assert_eq!(driver(&e), "id");
    e.product = None;
    e.manufacturer = Some("outro".into());
    assert_eq!(driver(&e), "id");
    e.vid_pid = None;
    assert_eq!(driver(&e), "usage");
    e.usage = None;
    e.os_class = Some(DeviceCategory::Mouse);
    assert_eq!(driver(&e), "class");
    e.os_class = None;
    assert_eq!(driver(&e), "generic");
}

#[test]
fn declined_probe_advances_but_io_error_is_preserved() {
    let mut r = DriverRegistry::default();
    r.register(MatchKey::VidPid(111, 222), |_| Ok(None))
        .unwrap();
    r.register(MatchKey::Usage(1, 2), by_usage).unwrap();
    assert_eq!(r.resolve(&endpoint()).unwrap().snapshot().driver, "usage");
    assert!(r.register(MatchKey::Usage(1, 2), by_id).is_err());
    let mut failed = DriverRegistry::default();
    failed
        .register(MatchKey::VidPid(111, 222), |_| {
            Err(DriverError::Disconnected)
        })
        .unwrap();
    assert!(matches!(
        failed.resolve(&endpoint()),
        Err(DriverError::Disconnected)
    ));
}

#[test]
fn category_follows_usage_or_os_class() {
    let mut e = endpoint();
    for (usage, category) in [
        (2, DeviceCategory::Mouse),
        (6, DeviceCategory::Keyboard),
        (5, DeviceCategory::Controller),
        (0, DeviceCategory::Other),
    ] {
        e.usage = Some((1, usage));
        assert_eq!(e.category(), category);
    }
    e.usage = Some((0xff00, 2));
    e.os_class = Some(DeviceCategory::Controller);
    assert_eq!(e.category(), DeviceCategory::Controller);
}

#[test]
fn generic_never_exposes_a_write_or_implied_battery() {
    let mut e = endpoint();
    for transport in [
        ConnectionType::Usb,
        ConnectionType::Bluetooth,
        ConnectionType::Radio24Ghz,
        ConnectionType::Unknown,
    ] {
        e.connection = transport;
        let driver = DriverRegistry::default().resolve(&e).unwrap();
        let s = driver.snapshot();
        assert_eq!(s.capabilities.modes(), [PersistenceMode::ReadOnly].into());
        assert_eq!(s.battery, BatteryState::default());
        let mut engine = ProfileEngine::new(driver);
        for mode in [
            PersistenceMode::Live,
            PersistenceMode::Onboard,
            PersistenceMode::ReadOnly,
        ] {
            assert_eq!(
                engine.apply(
                    mode,
                    Scope::Global,
                    Setting::ButtonMap {
                        source: 1,
                        target: 2
                    }
                ),
                Err(DriverError::Unsupported)
            );
        }
    }
}

#[test]
fn battery_requires_bluetooth_and_independent_evidence_for_charge() {
    let mut e = endpoint();
    e.ble_battery = Some(BatteryService {
        level_available: true,
        charge_available: false,
        sample: BatteryState {
            level: Percent::new(0),
            charge: ChargeState::Charging,
        },
    });
    assert!(
        !GenericHidDriver(e.clone())
            .snapshot()
            .capabilities
            .battery_level
    );
    e.connection = ConnectionType::Bluetooth;
    let s = GenericHidDriver(e.clone()).snapshot();
    assert_eq!(s.battery.level.unwrap().get(), 0);
    assert!(!s.capabilities.charge_state);
    assert_eq!(s.battery.charge, ChargeState::Unknown);
    let bas = e.ble_battery.as_mut().unwrap();
    bas.charge_available = true;
    bas.sample.level = None;
    let s = GenericHidDriver(e).snapshot();
    assert!(s.capabilities.battery_level);
    assert_eq!(s.battery.level, None);
    assert_eq!(s.battery.charge, ChargeState::Charging);
    assert!(Percent::new(101).is_none());
}

#[test]
fn live_overrides_global_only_in_focus_and_dies_with_session() {
    let d = mock(&endpoint(), "mock");
    let memory = d.memory.clone();
    let mut engine = ProfileEngine::new(Box::new(d));
    for (scope, target) in [(Scope::Global, 3), (Scope::ForegroundApp("game".into()), 4)] {
        engine
            .apply(
                PersistenceMode::Live,
                scope,
                Setting::ButtonMap { source: 2, target },
            )
            .unwrap();
    }
    assert_eq!(engine.mapped_button(Some("game"), 2), Some(4));
    assert_eq!(engine.mapped_button(Some("editor"), 2), Some(3));
    engine.clear_live();
    assert_eq!(engine.mapped_button(None, 2), None);
    drop(engine);
    assert!(memory.borrow().is_empty());
    assert_eq!(
        ProfileEngine::new(Box::new(mock(&endpoint(), "mock"))).mapped_button(Some("game"), 2),
        None
    );
}

#[test]
fn onboard_writes_valid_stages_once_and_survives_engine_drop_in_mock() {
    let d = mock(&endpoint(), "mock");
    let memory = d.memory.clone();
    let mut engine = ProfileEngine::new(Box::new(d));
    let dpi = Setting::DpiStages(vec![400, 800]);
    assert_eq!(
        engine.apply(
            PersistenceMode::Onboard,
            Scope::Global,
            Setting::DpiStages(vec![0])
        ),
        Err(DriverError::InvalidSetting)
    );
    assert_eq!(
        engine.apply(
            PersistenceMode::Onboard,
            Scope::ForegroundApp("game".into()),
            dpi.clone()
        ),
        Err(DriverError::Unsupported)
    );
    engine
        .apply(PersistenceMode::Onboard, Scope::Global, dpi.clone())
        .unwrap();
    drop(engine);
    assert_eq!(*memory.borrow(), vec![dpi]);
}

#[test]
fn write_failure_and_disconnect_propagate() {
    for (online, expected) in [
        (true, DriverError::UnverifiedWrite),
        (false, DriverError::Disconnected),
    ] {
        let mut d = mock(&endpoint(), "mock");
        d.fail = true;
        d.snapshot.online = online;
        assert_eq!(
            ProfileEngine::new(Box::new(d)).apply(
                PersistenceMode::Onboard,
                Scope::Global,
                Setting::DpiStages(vec![800])
            ),
            Err(expected)
        );
    }
}

#[test]
fn transport_identity_requires_a_common_verified_unit_namespace() {
    let unit = |ns: &str, v: &str| VerifiedUnitId {
        namespace: ns.into(),
        value: v.into(),
    };
    let cable = unit("mock/unit", "AAA");
    let radio = unit("mock/unit", "AAA");
    let twin = unit("mock/unit", "BBB");
    let bt = unit("bt/endpoint", "AAA");
    assert_eq!(
        compare_units(Some(&cable), Some(&radio)),
        IdentityMatch::SameUnit
    );
    assert_eq!(
        compare_units(Some(&cable), Some(&twin)),
        IdentityMatch::DifferentUnits
    );
    assert_eq!(
        compare_units(Some(&radio), Some(&bt)),
        IdentityMatch::Inconclusive
    );
    assert_eq!(compare_units(None, None), IdentityMatch::Inconclusive);
}
