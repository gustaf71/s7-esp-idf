use std::thread;
use std::time::Duration;

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::wifi::{AuthMethod, BlockingWifi, ClientConfiguration, Configuration, EspWifi};
use rust7::client::{S7Client, S7_AREA_DB, S7_WL_BYTE};

const SSID: &str = env!("SSID");
const PASSWORD: &str = env!("PASSWORD");

const PLC_IP: &str = "192.168.0.2";
const DB_NUMBER: u16 = 1;       // Siemens LOGO! VM memory maps to DB1
const DI_START_ADDR: u16 = 1246; // VB1246: 1246.0 = Button ON, 1246.1 = Button OFF
const AI_AM1_ADDR: u16 = 1118;   // VW1118: AM1 (Analog Flag 1, 15-bit WORD)

const BIT_BTN_ON: u8 = 1 << 0;  // V1246.0 (0b0000_0001)
const BIT_BTN_OFF: u8 = 1 << 1; // V1246.1 (0b0000_0010)

const STEP_DELAY: Duration = Duration::from_millis(200);
const CYCLE_DELAY: Duration = Duration::from_secs(1);

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let peripherals = Peripherals::take()?;
    let sys_loop = EspSystemEventLoop::take()?;
    let nvs = EspDefaultNvsPartition::take()?;

    // 1. Connect to Wi-Fi
    let mut wifi = BlockingWifi::wrap(
        EspWifi::new(peripherals.modem, sys_loop.clone(), Some(nvs))?,
        sys_loop,
    )?;

    wifi.set_configuration(&Configuration::Client(ClientConfiguration {
        ssid: SSID.try_into().unwrap(),
        bssid: None,
        auth_method: AuthMethod::WPA2Personal,
        password: PASSWORD.try_into().unwrap(),
        channel: None,
        ..Default::default()
    }))?;

    wifi.start()?;
    println!("Connecting to {}...", SSID);
    wifi.connect()?;
    wifi.wait_netif_up()?;

    let ip_info = wifi.wifi().sta_netif().get_ip_info()?;
    println!("Wi-Fi connected! ESP32 IP: {}", ip_info.ip);

    // 2. Connect to Siemens LOGO! PLC via rust7
    let mut client = S7Client::new();
    println!("Connecting to Siemens LOGO! at {}...", PLC_IP);

    match client.connect_s71200_1500(PLC_IP) {
        Ok(_) => println!("Connected to LOGO!"),
        Err(e) => {
            eprintln!("LOGO! connection failed: {:?}", e);
            return Ok(());
        }
    }

    let mut turn_on = false;
    let mut analog_val: u16 = 0;

    loop {
        // Alternate between Button ON (1246.0 = 1, 1246.1 = 0) and Button OFF (1246.0 = 0, 1246.1 = 1)
        turn_on = !turn_on;
        let di_byte: u8 = if turn_on { BIT_BTN_ON } else { BIT_BTN_OFF };

        println!(
            "--- Cycle | Action: {} (1246.0={}, 1246.1={}) ---",
            if turn_on { "BUTTON ON" } else { "BUTTON OFF" },
            (di_byte & BIT_BTN_ON) != 0,
            (di_byte & BIT_BTN_OFF) != 0
        );

        // 1. Write Digital Inputs to VB1246 (1 byte)
        match client.write_area(
            S7_AREA_DB,
            DB_NUMBER,
            DI_START_ADDR,
            S7_WL_BYTE,
            &[di_byte],
        ) {
            Ok(_) => println!(
                "Wrote VB{}: {:08b} ({:.3} ms)",
                DI_START_ADDR, di_byte, client.last_time
            ),
            Err(e) => eprintln!("Failed to write VB{}: {:?}", DI_START_ADDR, e),
        }

        thread::sleep(STEP_DELAY);

        // 2. Write Analog Signal to VW1118 / AM1 (2 bytes, 15-bit Big-Endian WORD)
        analog_val += 100;
        if analog_val > 1000 {
            analog_val = 0;
        }
        let ai_bytes: [u8; 2] = (analog_val & 0x7FFF).to_be_bytes();

        match client.write_area(
            S7_AREA_DB,
            DB_NUMBER,
            AI_AM1_ADDR,
            S7_WL_BYTE,
            &ai_bytes,
        ) {
            Ok(_) => println!(
                "Wrote Analog to VW{} (AM1): {} (raw={:02X?}, {:.3} ms)",
                AI_AM1_ADDR, analog_val, ai_bytes, client.last_time
            ),
            Err(e) => eprintln!("Failed to write VW{}: {:?}", AI_AM1_ADDR, e),
        }

        thread::sleep(STEP_DELAY);

        // 3. Read back VB1246 & VW1118 to verify
        let mut di_read = [0u8; 1];
        match client.read_area(
            S7_AREA_DB,
            DB_NUMBER,
            DI_START_ADDR,
            S7_WL_BYTE,
            &mut di_read,
        ) {
            Ok(_) => println!(
                "Read back VB{}: {:08b} (1246.0={}, 1246.1={})",
                DI_START_ADDR,
                di_read[0],
                (di_read[0] & BIT_BTN_ON) != 0,
                (di_read[0] & BIT_BTN_OFF) != 0
            ),
            Err(e) => eprintln!("Failed to read VB{}: {:?}", DI_START_ADDR, e),
        }

        thread::sleep(STEP_DELAY);

        let mut ai_read = [0u8; 2];
        match client.read_area(
            S7_AREA_DB,
            DB_NUMBER,
            AI_AM1_ADDR,
            S7_WL_BYTE,
            &mut ai_read,
        ) {
            Ok(_) => {
                let r_val = u16::from_be_bytes(ai_read) & 0x7FFF;
                println!(
                    "Read back VW{} (AM1): {} (raw={:02X?})",
                    AI_AM1_ADDR, r_val, ai_read
                );
            }
            Err(e) => eprintln!("Failed to read VW{}: {:?}", AI_AM1_ADDR, e),
        }

        thread::sleep(CYCLE_DELAY);
    }
}
