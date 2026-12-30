/*
  ESP32-C6のIC2経由でSparkFun DPDT relayをon-offする

  2026-12-30, DPDT relayがカチンと音がしてon-offに成功した

  - host: raspi5, ubuntu 26.04.1 desktop
  - 開発環境: EPS-IDF v6.1.1, on docker
  - 言語: rust 1.102-nightly
  - 支援: gemini, 自動モード, 無料版
*/

use anyhow::{Context, Result};
use esp_idf_hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::units::FromValueType;
use log::{error, info, warn};
use std::thread::sleep;
use std::time::Duration;
use esp_idf_svc::log::EspLogger;

const RELAY_ADDR: u8 = 0x20;
const REG_OUTPUT_PORT0: u8 = 0x02;
const REG_CONFIG_PORT0: u8 = 0x06;
const RELAY_BIT_MASK: u8 = 0x01;

const ON_MILLIS: u64 = 300; /* 300msで20回連続で反応があった。solenoidは40℃以上になったが */
const OFF_MILLIS: u64 = 3700;

fn main() -> Result<()> {
    esp_idf_svc::sys::link_patches();
    EspLogger::initialize_default();
    log::set_max_level(log::LevelFilter::Info);

    let peripherals = Peripherals::take().context("Peripherals::take failed")?;
    let sda = peripherals.pins.gpio22;
    let scl = peripherals.pins.gpio23;

    let config = I2cConfig::new().baudrate(100_u32.kHz().into());
    let mut i2c = I2cDriver::new(peripherals.i2c0, sda, scl, &config)
        .context("I2cDriver::new (GPIO22/GPIO23) failed")?;

    // 初期化時にバス上の応答アドレスを一度確認する
    let mut found = 0u8;
    for addr in 0x08u8..=0x77u8 {
        if i2c.write(addr, &[], 50).is_ok() {
            info!("I2C ACK at 0x{:02X}", addr);
            found += 1;
        }
    }
    if found == 0 {
        warn!("No I2C device ACKed on GPIO22/GPIO23");
    }

    // Port 0 の対象ビットを出力モードへ変更（0 = output, 1 = input）
    let mut cfg = [0u8; 1];
    i2c.write_read(RELAY_ADDR, &[REG_CONFIG_PORT0], &mut cfg, 50)
        .context("write_read REG_CONFIG_PORT0 (0x20) failed")?;

    let new_cfg = cfg[0] & !RELAY_BIT_MASK;
    i2c.write(RELAY_ADDR, &[REG_CONFIG_PORT0, new_cfg], 50)
        .context("write REG_CONFIG_PORT0 failed")?;

    let mut out = [0u8; 1];
    i2c.write_read(RELAY_ADDR, &[REG_OUTPUT_PORT0], &mut out, 50)
        .context("write_read REG_OUTPUT_PORT0 failed")?;
    let mut state = out[0];

    info!(
        "Relay loop started at 0x{:02X} (cfg 0x{:02X} -> 0x{:02X}): on {} ms, off {} ms",
        RELAY_ADDR, cfg[0], new_cfg, ON_MILLIS, OFF_MILLIS
    );

    loop {
        state |= RELAY_BIT_MASK;
        if let Err(e) = i2c.write(RELAY_ADDR, &[REG_OUTPUT_PORT0, state], 50) {
            error!("Relay ON write failed: {:?}", e);
        } else {
            info!("Relay ON (out=0x{:02X})", state);
        }
        sleep(Duration::from_millis(ON_MILLIS));

        state &= !RELAY_BIT_MASK;
        if let Err(e) = i2c.write(RELAY_ADDR, &[REG_OUTPUT_PORT0, state], 50) {
            error!("Relay OFF write failed: {:?}", e);
        } else {
            info!("Relay OFF (out=0x{:02X})", state);
        }
        sleep(Duration::from_millis(OFF_MILLIS));
    }
}
