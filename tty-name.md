# ESP32-C6のtty名を固定する

固定したとしても、固定した名前でesp-idfでflashできるわけではない。
esp-idfのflashはalias名は無視して`/dev/tty*`を見るため、全く意味がない。
だが、人が確認する場合は固定の番号があったほうがわかりやすい。その程度。

## ESP32-C6をraspi5にUSBで配線した
ESP32-C6, seeed moduleをdisplayのUSB hubに配線した。
配線する前は/dev/serial/はなかった

```
$ ls /dev/ttyACM*
/dev/ttyACM0
```

```
$ ls /dev/serial/by-id/
usb-Espressif_USB_JTAG_serial_debug_unit_10:BD:A3:8F:93:A4-if00
```

```
$ lsusb
Bus 002 Device 004: ID 303a:1001 Espressif USB JTAG/serial debug unit
```

## ttyのserial番号を調査

```
for dev in /dev/ttyACM* /dev/ttyUSB*; do
  [ -e "$dev" ] || continue
  echo "=== $dev ==="
  udevadm info -q property -n "$dev" | grep -E "ID_VENDOR_ID|ID_MODEL_ID|ID_SERIAL_SHORT|ID_PATH="
done
```

## /etc/udev/rules.d/99-esp32-tty-name.rules

- 2個のESP32-C6のdevice nameを追加した: /dev/esp32c6_1, /dev/esp32c6_2

```
# ESP32-C6
SUBSYSTEM=="tty", ATTRS{idVendor}=="303a", ATTRS{idProduct}=="1001", ATTRS{serial}=="10:BD:A3:8F:93:A4", SYMLINK+="esp32c6_1", MODE="0666"
SUBSYSTEM=="tty", ATTRS{idVendor}=="303a", ATTRS{idProduct}=="1001", ATTRS{serial}=="10:BD:A3:8E:73:A0", SYMLINK+="esp32c6_2", MODE="0666"
#SUBSYSTEM=="tty", ATTRS{idVendor}=="303a", ATTRS{idProduct}=="1001", ATTRS{serial}=="AA:BB:CC:DD:EE:03", SYMLINK+="esp32c6_3", MODE="0666"
#SUBSYSTEM=="tty", ATTRS{idVendor}=="303a", ATTRS{idProduct}=="1001", ATTRS{serial}=="AA:BB:CC:DD:EE:04", SYMLINK+="esp32c6_4", MODE="0666"
```

## 反映する
```
sudo udevadm control --reload-rules
sudo udevadm trigger
ls -l /dev/esp32c6_*
```
