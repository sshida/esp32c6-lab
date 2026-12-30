# build手順

## build環境を起動する
docker composeを作り直すときはいったんdownする。

```
docker compose down -v
# 作り直し
docker compose config > /dev/null && docker compose up -d --force-recreate

# 一覧表示
docker compose ps
```

```
docker compose up -d --build # 39分もかかった
docker compose exec esp32c6-rust bash
```

## container内で環境変数を設定する
```
source /opt/esp/idf/export.sh
idf.py --version # version表示だけで1分ぐらいかかった
```

## コンテナ内でprojectを新規作成する: c6-test

cargo-generateを利用してprojectを作る。

```
cargo install --locked cargo-generate # 10分ぐらいかかった
export USER=root
cargo generate --git https://github.com/esp-rs/esp-idf-template --name c6-test
cd c6-test
```

## 配線の確認
- ESP32-C6がhostのUSBに配線されていること
- ESP32-C6からI2CとQwiic cable経由でDPDT relayに配線されていること
- DPDT relayの電源ランプが点灯していること

```
cd c6-i2c-test
cargo espflash flash --port /dev/ttyACM0 --monitor
```

上の配線状態を満たさないとESP_FAILになる。次のerror例はI2Cの配線をしていないため、I2Cで応答が返ってこない状況。

```
Error: write_read REG_CONFIG_PORT0 (0x20) failed

Caused by:
    ESP_FAIL
```

## Cargo.tomlの依存crate
esp-idf-sys, version = 0.54だとflock()がないerrorになった。
gitのURLを指定すると通った。
cargo-generateのtemplateが古いらしい。
簡単そうで落とし穴満載。ぜんぜん簡単じゃない。pythonっぽい気分がする。
なんでもscriptにできると思っているが、まったくわかりにくいから保守もできない。

```
[dependencies]
log = "0.4"
esp-idf-sys = { git = "https://github.com/esp-rs/esp-idf" }
esp-idf-svc = { git = "https://github.com/esp-rs/esp-idf" }
esp-idf-hal = { git = "https://github.com/esp-rs/esp-idf" }
```

```
root@7fec844cecc8:/workspace/firmware/c6-test# cargo build
   Compiling esp-idf-sys v0.39.0 (https://github.com/esp-rs/esp-idf#ad05da4c)
   Compiling esp-idf-hal v0.48.0 (https://github.com/esp-rs/esp-idf#ad05da4c)
   Compiling esp-idf-svc v0.54.2 (https://github.com/esp-rs/esp-idf#ad05da4c)
   Compiling c6-test v0.1.0 (/workspace/firmware/c6-test)
    Finished `dev` profile [optimized + debuginfo] target(s) in 1m 15s
```

## buildする

```
cargo build
```

## testする
```
/workspace/scripts/test-runner.sh 1 15

# Hellow Worldと表示されるのを確認する
```
