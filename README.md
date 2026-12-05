# s7-esp-idf

A standard library (`std`) **Siemens S7 Protocol** client for the **ESP32-S3** written in Rust on top of Espressif's **ESP-IDF** framework (`esp-idf-svc`) and `rust7`.

It connects to a WPA2-Personal Wi-Fi network, establishes an ISO-on-TCP (S7) session with a **Siemens LOGO!** PLC (`YOUR_PLC_IP`), toggles digital control bits, writes 15-bit Big-Endian analog values to Analog Flag `AM1`, and verifies writes via readback.



This project use Dave Nardella's Rust implementation of his Snap7.
([Dave Nardella's rust7](https://github.com/davenardella/Rust7))

---

## Features

* **Siemens S7 Protocol (`rust7`):** Connects to a Siemens LOGO! S7 server (`192.168.0.2`) and accesses Variable Memory (`VM` / `DB1`).
* **Digital Control (`VB1246`):** Alternates `V1246.0` (Button ON) and `V1246.1` (Button OFF) to control PLC outputs (such as `Q1`).
* **Analog Flag Writing (`VW1118` / `AM1`):** Writes 15-bit Big-Endian `WORD` values (`100` to `1000`, incrementing by `100` and resetting) directly to `AM1` (`DB1.DBW1118`) without cyclic watchdog resets.
* **Readback Verification:** Reads back `VB1246` and `VW1118` after each write cycle to confirm PLC memory state.

---

## Siemens LOGO! VM Memory Map (`DB1`)

| Address (`DB1`) | LOGO! VM Address  | Type   | Description                           |
|:--------------- |:----------------- |:------ |:------------------------------------- |
| `DB1.DBX1246.0` | `V1246.0` (`NI1`) | `BOOL` | Button ON (`0b0000_0001`)             |
| `DB1.DBX1246.1` | `V1246.1` (`NI2`) | `BOOL` | Button OFF (`0b0000_0010`)            |
| `AM1`           | `V1118` (`AM1`)   | `WORD` | Analog Flag 1 (`0..1000`, Big-Endian) |

> **LOGO! Soft Comfort Setup:** Ensure **Allow S7 access** is enabled under **File → Properties → Offline settings → Ethernet** (default PLC IP: `192.168.0.2`).

---

## Prerequisites

1. **ESP32-S3 Rust Toolchain (Xtensa):**
   
   ```bash
   cargo install espup ldproxy espflash
   espup install
   source $HOME/export-esp.sh
   ```

2. **System Build Tools (`cmake`, `ninja`, and `uv`):**
   `esp-idf-sys` compiles the C ESP-IDF SDK during the first build and requires `cmake`, `ninja`, and **Python 3.12** (ESP-IDF v5.5 currently supports Python 3.12 rather than newer Python versions like 3.14). Using [`uv`](https://astral.sh) provides an isolated Python 3.12 environment on any platform:
   
   * **macOS (Homebrew):**
     
     ```bash
     brew install cmake ninja uv dfu-util
     ```
   * **Linux (Debian/Ubuntu):**
     
     ```bash
     sudo apt install cmake ninja-build libudev-dev
     curl -LsSf https://astral.sh | sh
     ```

---

## Building and Flashing

Wi-Fi credentials are injected at compile time via environment variables (`env!("SSID")` and `env!("PASSWORD")`) so secrets are never stored in source control.

Connect your ESP32-S3 via USB and run Cargo inside a temporary Python 3.12 environment:

```bash
source $HOME/export-esp.sh
PATH="<PATH_TO_PYTHON_3_12>/libexec/bin:$PATH" SSID="YourRouterSSID" PASSWORD="YourRouterPassword" cargo run --release
```

> **Note:** The initial build takes a few minutes while `esp-idf-sys` downloads and compiles the ESP-IDF C framework into `.embuild/`. Subsequent builds only recompile your Rust code and finish in seconds.

---

## Key Crates (`Cargo.toml`)

* **`esp-idf-svc` (`0.54`)** — Safe Rust wrappers for ESP-IDF services (Wi-Fi, event loop, NVS, networking, logging).
* **`rust7` (`0.1.2`)** — Siemens S7 ISO-on-TCP communication client (`S7Client`).
* **`anyhow` (`1.0`)** — Ergonomic error handling in `main()`.

---

## Project Structure

```text
s7-esp-idf/
├── .cargo/
│   └── config.toml       # Target triple (xtensa-esp32s3-espidf) and runner config
├── Cargo.toml            # Crate dependencies
├── README.md             # Project documentation
├── sdkconfig.defaults    # Default ESP-IDF C configuration
└── src/
    └── main.rs           # Wi-Fi setup and S7 read/write loop for Siemens LOGO!
```

---

## License

MIT License


