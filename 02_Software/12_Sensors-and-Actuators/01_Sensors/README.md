# Sensors

> ⬜ Optional · Zone: Software ∩ Hardware · 🔗 Linked to the reference package

## Overview
From an electrical signal to a validated physical value: acquisition, conversion, plausibility and substitute values.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
  - [🎞️ Getting Started With STM32 and Nucleo Part 2: How to Use I2C to Read Temperature Sensor TMP102](https://www.youtube.com/watch?v=isOekyygpR8)
  - [🎞️ GPS Module and STM32 || NEO 6M || Get coordinates, Date, Time, Speed, etc.](https://www.youtube.com/watch?v=tq_RoaPLahk)
  - [🎞️ Interface MPU6050/GY-521 with STM32 || LCD 20x4 || CubeMx || HAL || SW4STM](https://www.youtube.com/watch?v=xxphp9wDnHA)
  - [🎞️ Electronic Basics #15: Temperature Measurement (Part 1) || NTC, PT100, Wheatstone Bridge](https://youtu.be/1U4fep_qAeo?si=Q2FF__EXONN-xN5M)
- 📝 Articles:
  - [📝 Calibrating Sensors](https://learn.adafruit.com/calibrating-sensors)
  - [📝 DHT11 vs DHT22 vs LM35 vs DS18B20 vs BME280 vs BMP180](https://randomnerdtutorials.com/dht11-vs-dht22-vs-lm35-vs-ds18b20-vs-bme280-vs-bmp180/)
  - [📝 Arduino with PIR Motion Sensor](https://randomnerdtutorials.com/arduino-with-pir-motion-sensor/)
  - [📝 Complete Guide for Ultrasonic Sensor HC-SR04 with Arduino](https://randomnerdtutorials.com/complete-guide-for-ultrasonic-sensor-hc-sr04/)
- 🔗 Links:

<sub>Links from the [Embedded Engineering Roadmap](../../../Embedded-Engineering-Roadmap.md) by Meysam Parvizi, CC BY-SA 4.0.</sub>

## Key Concepts
- Signal chain
- Conversion and calibration
- Plausibility and diagnosis
- Substitute values

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name). Planned:

| # | Note | File | Status |
|---|------|------|--------|
| 01 | Sensor signal chain and plausibility | `01_learning/01_sensor_signal_chain_and_plausibility.md` | planned |
| 02 | Sensor types in an engine ECU | `01_learning/02_sensor_types_in_an_engine_ecu.md` | planned |

## In the Reference Package
- Sensors are encapsulated in device-encapsulation packages (`NeoAirSnsr`, `NeoTDev`, `NeoEGSDia` and others) on top of `NeoIoSrv`.
- Package pages: [NeoAirSnsr](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/08_Device-Encapsulation/), [NeoTDev](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/08_Device-Encapsulation/), [NeoIoSrv](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/13_IO-Services/), [NeoDELib](../../../05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/08_Device-Encapsulation/)

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
