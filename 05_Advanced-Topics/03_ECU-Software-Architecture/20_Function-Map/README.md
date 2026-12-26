# Function Map

> 🟨 Required · Zone: Advanced Topics · 🔗 Linked to the reference package · Added to the roadmap

## Overview
The function components of the application, the device layer and the supervisor packages: what each one does in one line, and with which others it works. Use it to find the right component for a task, and to walk from a wrong result back to its source.

The [Package Atlas](../18_Package-Atlas/README.md) says where a package is and which files it has. The [Application Software](../12_Application-Software/README.md) notes explain the physics. This topic goes one level deeper and names the functions.

## Learning Resources
- 📘 Books:
- 🎞️ Videos:
- 📝 Articles:
- 🔗 Links:

## Key Concepts
- Function component: one folder, one job
- Message: one owner, many readers
- Driver, virtual device, coordinator, state machine, correction, library
- Following a value from its result back to its source

## Map
```mermaid
flowchart LR
  A["01 How to read<br/>the map"] --> B["16 Temperatures<br/>15 Oil, thermal, electrical<br/>11, 12 Exhaust sensors"]
  B --> C["13 Engine coordination<br/>14 Torque<br/>17, 18 Powertrain, vehicle"]
  C --> D["02 Air path"]
  C --> E["05 to 07 Fuel, injection<br/>03, 04 Combustion"]
  C --> F["08 Exhaust<br/>09, 10 Dosing"]
  G["19, 20 Device library"] -.-> B
  H["21 Monitoring<br/>22 Services"] -.-> C
```
*Read 01 first. After that, open the note of the area in which you have a task.*

## Notes
Cornell notes in `01_learning/`, practice in `04_practice/` (same file name):

| # | Note | File | Status |
|---|------|------|--------|
| 01 | [How to read the function map](01_learning/01_how_to_read_the_map.md) · [practice](04_practice/01_how_to_read_the_map.toml) | `01_learning/01_how_to_read_the_map.md` | reviewed |
| 02 | [Air path](01_learning/02_air_path.md) · [practice](04_practice/02_air_path.toml) | `01_learning/02_air_path.md` | reviewed |
| 03 | [Combustion control](01_learning/03_combustion_control.md) · [practice](04_practice/03_combustion_control.toml) | `01_learning/03_combustion_control.md` | reviewed |
| 04 | [Combustion estimation, glow and misfire](01_learning/04_combustion_estimation_glow_and_misfire.md) · [practice](04_practice/04_combustion_estimation_glow_and_misfire.toml) | `01_learning/04_combustion_estimation_glow_and_misfire.md` | reviewed |
| 05 | [Fuel supply](01_learning/05_fuel_supply.md) · [practice](04_practice/05_fuel_supply.toml) | `01_learning/05_fuel_supply.md` | reviewed |
| 06 | [Injection set points and injection system](01_learning/06_injection_setpoints_and_system.md) · [practice](04_practice/06_injection_setpoints_and_system.toml) | `01_learning/06_injection_setpoints_and_system.md` | reviewed |
| 07 | [Injection hydraulics and corrections](01_learning/07_injection_hydraulics_and_corrections.md) · [practice](04_practice/07_injection_hydraulics_and_corrections.toml) | `01_learning/07_injection_hydraulics_and_corrections.md` | reviewed |
| 08 | [Exhaust model, temperature and catalysts](01_learning/08_exhaust_model_temperature_and_catalysts.md) · [practice](04_practice/08_exhaust_model_temperature_and_catalysts.toml) | `01_learning/08_exhaust_model_temperature_and_catalysts.md` | reviewed |
| 09 | [Dosing control](01_learning/09_dosing_control.md) · [practice](04_practice/09_dosing_control.toml) | `01_learning/09_dosing_control.md` | reviewed |
| 10 | [Dosing supply, heating and devices](01_learning/10_dosing_supply_heating_and_devices.md) · [practice](04_practice/10_dosing_supply_heating_and_devices.toml) | `01_learning/10_dosing_supply_heating_and_devices.md` | reviewed |
| 11 | [Exhaust sensor signals](01_learning/11_exhaust_sensor_signals.md) · [practice](04_practice/11_exhaust_sensor_signals.toml) | `01_learning/11_exhaust_sensor_signals.md` | reviewed |
| 12 | [Exhaust devices and sensor diagnosis](01_learning/12_exhaust_devices_and_sensor_diagnosis.md) · [practice](04_practice/12_exhaust_devices_and_sensor_diagnosis.toml) | `01_learning/12_exhaust_devices_and_sensor_diagnosis.md` | reviewed |
| 13 | [Engine coordination and start](01_learning/13_engine_coordination_and_start.md) · [practice](04_practice/13_engine_coordination_and_start.toml) | `01_learning/13_engine_coordination_and_start.md` | reviewed |
| 14 | [Torque and engine values](01_learning/14_torque_and_engine_values.md) · [practice](04_practice/14_torque_and_engine_values.toml) | `01_learning/14_torque_and_engine_values.md` | reviewed |
| 15 | [Oil, thermal and electrical system](01_learning/15_oil_thermal_and_electrical_system.md) · [practice](04_practice/15_oil_thermal_and_electrical_system.toml) | `01_learning/15_oil_thermal_and_electrical_system.md` | reviewed |
| 16 | [Temperature devices](01_learning/16_temperature_devices.md) · [practice](04_practice/16_temperature_devices.toml) | `01_learning/16_temperature_devices.md` | reviewed |
| 17 | [Powertrain, speed and driver requests](01_learning/17_powertrain_speed_and_driver_requests.md) · [practice](04_practice/17_powertrain_speed_and_driver_requests.toml) | `01_learning/17_powertrain_speed_and_driver_requests.md` | reviewed |
| 18 | [Vehicle functions and field data](01_learning/18_vehicle_functions_and_field_data.md) · [practice](04_practice/18_vehicle_functions_and_field_data.toml) | `01_learning/18_vehicle_functions_and_field_data.md` | reviewed |
| 19 | [Device library: components](01_learning/19_device_library_components.md) · [practice](04_practice/19_device_library_components.toml) | `01_learning/19_device_library_components.md` | reviewed |
| 20 | [Device library: functions](01_learning/20_device_library_functions.md) · [practice](04_practice/20_device_library_functions.toml) | `01_learning/20_device_library_functions.md` | reviewed |
| 21 | [Function monitoring](01_learning/21_function_monitoring.md) · [practice](04_practice/21_function_monitoring.toml) | `01_learning/21_function_monitoring.md` | reviewed |
| 22 | [Supervisor, services and switches](01_learning/22_supervisor_services_and_switches.md) · [practice](04_practice/22_supervisor_services_and_switches.toml) | `01_learning/22_supervisor_services_and_switches.md` | reviewed |

## In the Reference Package
- The map covers 63 packages of the clusters 01 to 08 in the [Package Atlas](../18_Package-Atlas/README.md), and the components in them that contain C code, with the few exceptions named below.
- A component in the map does not mean that a project uses it. The software supports more devices and variants than one engine has.
- There are no limits, times or control laws in this topic. Safety, access protection and emission functions are named with their subject only, and a few components for security, tampering detection, inducement and similar subjects are left out.

## Practice
Quiz items and flashcards per note in `04_practice/NN_<note>.toml`; see [docs/FORMAT.md](../../../docs/FORMAT.md).

## Code Examples
<!-- Links or inline examples: self-written code in 02_example/ -->
