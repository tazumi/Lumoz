use std::{sync::mpsc, time::Duration};
use windows::{
    core::{Error, Result, GUID},
    Devices::Bluetooth::{
        Advertisement::{
            BluetoothLEAdvertisementReceivedEventArgs, BluetoothLEAdvertisementWatcher,
            BluetoothLEScanningMode,
        },
        BluetoothAddressType, BluetoothCacheMode, BluetoothLEDevice,
        GenericAttributeProfile::{GattCommunicationStatus, GattWriteOption},
    },
    Foundation::TypedEventHandler,
    Storage::Streams::DataWriter,
};

const SERVICE: GUID = GUID::from_u128(0x0000fff0_0000_1000_8000_00805f9b34fb);
const CONTROL: GUID = GUID::from_u128(0x0000fff3_0000_1000_8000_00805f9b34fb);

// An unpaired device needs to be in the Windows device cache first.
fn discover(address: u64) -> Result<()> {
    let watcher = BluetoothLEAdvertisementWatcher::new()?;
    watcher.SetScanningMode(BluetoothLEScanningMode::Active)?;
    let (tx, rx) = mpsc::channel();
    let token = watcher.Received(&TypedEventHandler::<
        BluetoothLEAdvertisementWatcher,
        BluetoothLEAdvertisementReceivedEventArgs,
    >::new(move |_, args| {
        if let Some(ad) = args.as_ref() {
            if ad.BluetoothAddress()? == address {
                let _ = tx.send(());
            }
        }
        Ok(())
    }))?;
    watcher.Start()?;
    let found = rx.recv_timeout(Duration::from_secs(5)).is_ok();
    watcher.Stop()?;
    watcher.RemoveReceived(token)?;
    if !found {
        return Err(Error::new(
            windows::core::HRESULT(0x80070490u32 as i32),
            "ELK-BULB2 unavailable. Close Lotus LampX and check Bluetooth.",
        ));
    }
    Ok(())
}

pub fn send(packet: Option<[u8; 9]>) -> Result<()> {
    let address = u64::from_str_radix(env!("LUMOZ_ADDRESS"), 16).map_err(|_| {
        Error::new(
            windows::core::HRESULT(0x80070057u32 as i32),
            "Set LOTUS_ADDRESS in devices.properties and rebuild.",
        )
    })?;
    // Windows can retain the link after Close(). While connected the lamp
    // stops advertising, so waiting for an advertisement first would fail.
    match connect(address, packet) {
        Ok(()) => Ok(()),
        Err(_) => {
            std::thread::sleep(Duration::from_millis(450));
            let _ = discover(address);
            connect(address, packet)
        }
    }
}

fn connect(address: u64, packet: Option<[u8; 9]>) -> Result<()> {
    let device = BluetoothLEDevice::FromBluetoothAddressWithBluetoothAddressTypeAsync(
        address,
        BluetoothAddressType::Public,
    )?
    .join()?;
    let result = (|| {
        let services = device
            .GetGattServicesForUuidWithCacheModeAsync(SERVICE, BluetoothCacheMode::Uncached)?
            .join()?;
        if services.Status()? != GattCommunicationStatus::Success {
            return Err(Error::new(
                windows::core::HRESULT(-2147467259),
                "Cannot connect to ELK-BULB2",
            ));
        }
        let service = services.Services()?.GetAt(0)?;
        let chars = service.GetCharacteristicsForUuidAsync(CONTROL)?.join()?;
        let control = chars.Characteristics()?.GetAt(0)?;
        if let Some(bytes) = packet {
            let writer = DataWriter::new()?;
            writer.WriteBytes(&bytes)?;
            let status = control
                .WriteValueWithOptionAsync(
                    &writer.DetachBuffer()?,
                    GattWriteOption::WriteWithResponse,
                )?
                .join()?;
            if status != GattCommunicationStatus::Success {
                return Err(Error::new(
                    windows::core::HRESULT(-2147467259),
                    "GATT write failed",
                ));
            }
        } else {
            println!(
                "{} FFF0/FFF3 {:?}",
                device.Name()?,
                control.CharacteristicProperties()?
            );
            if let Ok(read) = control
                .ReadValueWithCacheModeAsync(BluetoothCacheMode::Uncached)?
                .join()
            {
                if read.Status()? == GattCommunicationStatus::Success {
                    let buf = read.Value()?;
                    let mut data = vec![0u8; buf.Length()? as usize];
                    windows::Storage::Streams::DataReader::FromBuffer(&buf)?
                        .ReadBytes(&mut data)?;
                    println!("Read: {data:02x?}");
                }
            }
        }
        service.Close()?;
        Ok(())
    })();
    let _ = device.Close();
    result
}
