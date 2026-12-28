//! Battery of Bluetooth LE mice, keyboards and other accessories that macOS
//! itself does not show: most publish the standard GATT Battery Service
//! (0x180F), which CoreBluetooth can read even while the system owns the
//! device. Uses the same Bluetooth permission as `bluetooth`.
//!
//! Everything here runs on the main thread, where CoreBluetooth reports.

use std::{cell::RefCell, collections::HashMap, sync::Mutex};

use objc2::{define_class, msg_send, rc::Retained, runtime::ProtocolObject, AllocAnyThread, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_core_bluetooth::{
    CBCentralManager, CBCentralManagerDelegate, CBCharacteristic, CBManagerState, CBPeripheral,
    CBPeripheralDelegate, CBPeripheralState, CBService, CBUUID,
};
use objc2_foundation::{ns_string, NSArray, NSError, NSObject, NSObjectProtocol};

/// Battery levels by device name, as last read.
static LEVELS: Mutex<Option<HashMap<String, u8>>> = Mutex::new(None);

/// The level last read from the device named `name`.
pub fn level(name: &str) -> Option<u8> {
    LEVELS.lock().unwrap_or_else(|e| e.into_inner()).as_ref()?.get(name.trim()).copied()
}

fn battery_service() -> Retained<CBUUID> {
    unsafe { CBUUID::UUIDWithString(ns_string!("180F")) }
}

fn battery_level() -> Retained<CBUUID> {
    unsafe { CBUUID::UUIDWithString(ns_string!("2A19")) }
}

#[derive(Default)]
struct Ivars {
    /// Peripherals being read; CoreBluetooth drops them otherwise.
    peripherals: RefCell<Vec<Retained<CBPeripheral>>>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements and `Reader` does not implement `Drop`.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    struct Reader;

    unsafe impl NSObjectProtocol for Reader {}

    unsafe impl CBCentralManagerDelegate for Reader {
        #[unsafe(method(centralManagerDidUpdateState:))]
        fn did_update_state(&self, central: &CBCentralManager) {
            self.read_all(central);
        }

        #[unsafe(method(centralManager:didConnectPeripheral:))]
        fn did_connect(&self, _central: &CBCentralManager, peripheral: &CBPeripheral) {
            unsafe { peripheral.discoverServices(Some(&NSArray::from_retained_slice(&[battery_service()]))) };
        }
    }

    unsafe impl CBPeripheralDelegate for Reader {
        #[unsafe(method(peripheral:didDiscoverServices:))]
        fn did_discover_services(&self, peripheral: &CBPeripheral, error: Option<&NSError>) {
            if error.is_some() {
                return;
            }
            let wanted = battery_service();
            for service in unsafe { peripheral.services() }.unwrap_or_default().iter() {
                if unsafe { service.UUID() }.isEqual(Some(&wanted)) {
                    unsafe { peripheral.discoverCharacteristics_forService(Some(&NSArray::from_retained_slice(&[battery_level()])), &service) };
                }
            }
        }

        #[unsafe(method(peripheral:didDiscoverCharacteristicsForService:error:))]
        fn did_discover_characteristics(&self, peripheral: &CBPeripheral, service: &CBService, error: Option<&NSError>) {
            if error.is_some() {
                return;
            }
            let wanted = battery_level();
            for characteristic in unsafe { service.characteristics() }.unwrap_or_default().iter() {
                if unsafe { characteristic.UUID() }.isEqual(Some(&wanted)) {
                    unsafe { peripheral.readValueForCharacteristic(&characteristic) };
                }
            }
        }

        #[unsafe(method(peripheral:didUpdateValueForCharacteristic:error:))]
        fn did_update_value(&self, peripheral: &CBPeripheral, characteristic: &CBCharacteristic, error: Option<&NSError>) {
            let (None, Some(name), Some(value)) = (error, unsafe { peripheral.name() }, unsafe { characteristic.value() }) else {
                return;
            };
            if let Some(&percent) = value.to_vec().first() {
                LEVELS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(name.to_string().trim().to_string(), percent.min(100));
            }
        }
    }
);

impl Reader {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars::default());
        unsafe { msg_send![super(this), init] }
    }

    /// Connects (for this app) to every connected device with a Battery
    /// Service and reads its level; the system keeps its own connection.
    fn read_all(&self, central: &CBCentralManager) {
        if unsafe { central.state() } != CBManagerState::PoweredOn {
            return;
        }
        let found = unsafe { central.retrieveConnectedPeripheralsWithServices(&NSArray::from_retained_slice(&[battery_service()])) };
        let mut kept = self.ivars().peripherals.borrow_mut();
        kept.clear();
        for peripheral in found.iter() {
            unsafe { peripheral.setDelegate(Some(ProtocolObject::from_ref(self))) };
            if unsafe { peripheral.state() } == CBPeripheralState::Connected {
                unsafe { peripheral.discoverServices(Some(&NSArray::from_retained_slice(&[battery_service()]))) };
            } else {
                unsafe { central.connectPeripheral_options(&peripheral, None) };
            }
            kept.push(peripheral);
        }
    }
}

thread_local! {
    static MANAGER: RefCell<Option<(Retained<Reader>, Retained<CBCentralManager>)>> = const { RefCell::new(None) };
}

/// Reads the levels again (in the background; see `level`). The first call
/// starts CoreBluetooth.
pub fn refresh(mtm: MainThreadMarker) {
    MANAGER.with_borrow_mut(|slot| match slot {
        Some((reader, central)) => reader.read_all(central),
        None => {
            let reader = Reader::new(mtm);
            // A nil queue reports on the main queue.
            let central: Retained<CBCentralManager> = unsafe {
                msg_send![CBCentralManager::alloc(), initWithDelegate: &*ProtocolObject::<dyn CBCentralManagerDelegate>::from_ref(&*reader), queue: std::ptr::null::<NSObject>()]
            };
            *slot = Some((reader, central));
        }
    });
}
