# Plant Monitoring and Watering System

A small personal project developing an embedded project for automating moisture monitoring and watering system for household plants.

## Setup

- Microcontroller
  - Raspberry Pi Pico
- Brushed DC Motor Driver
  - DRV8871
- Water Pump
  - [Kamoer KNP Low Flow Peristalic Pump 12V](https://www.amazon.com/dp/B07GWJ78FN)
- Moisture Sensor
  - [Songhe Capacitive Soil Moisture Sensor Module](https://www.amazon.com/dp/B07SYBSHGX)
- Display
  - GME12864 OLED Display Module

## Notes

- Reading from full immersion in water is ~3500, dry air is ~1600
- ADC readings while in soil are roughly 3000 after watering the plant
- Since I bought a cheap Amazon capacitive soil moisture sensor, [this useful video](https://www.youtube.com/watch?v=IGP38bz-K48) was good for checking for any common issues, doesn't seem like the ones I bought had any of the described issues.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
