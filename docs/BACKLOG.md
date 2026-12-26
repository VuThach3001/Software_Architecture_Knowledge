# Backlog

Mirror of the GitHub issues and the project board. One card per linked topic folder,
one per atlas cluster, the pilot, and the engine and site work. Generated once; the board is the live copy.

## M0 Scaffold (12 cards)

Repository foundation, kb engine and study site.

| Card | Size | Priority | Notes |
|------|------|----------|-------|
| Engine: Port the kb core to this repository | L | required | – |
| Engine: Cornell notes and their checks | M | required | – |
| Engine: Practice files and flashcards | M | required | – |
| Engine: Roadmap, architecture and glossary readers | M | required | – |
| Engine: Forbidden-terms and secret scan | S | required | – |
| Engine: kb new, stats, today and index | M | required | – |
| Engine: kb scan (local only) | M | required | – |
| Engine: Study site in English | L | required | – |
| Engine: Roadmap page | M | required | – |
| Engine: Package atlas and glossary pages | M | required | – |
| Engine: Local source links | S | required | – |
| Engine: CI and hosting decision | S | required | – |

## M1 Pilot (1 cards)

One general note and one reference-package note on the build pipeline, with practice, plus the OS package page.

| Card | Size | Priority | Notes |
|------|------|----------|-------|
| Pilot: build pipeline pair and the OS package page | M | required | 3 |

## M2 Build chain (12 cards)

Architecture overview, workspace and build pipeline, configuration, description formats, code generation, compiler and linker, post-build, and the general build-system topics.

| Card | Size | Priority | Notes |
|------|------|----------|-------|
| Topic: Compilers / GCC · 02_Software/05_Build-System/01_Compilers-GCC | M | required | 5 |
| Topic: Make / CMake · 02_Software/05_Build-System/02_Make-CMake | S | required | 2 |
| Topic: Methodology and Templates · 02_Software/19_AUTOSAR/02_Methodology-and-Templates | L | required | 7 |
| Topic: BSW General · 02_Software/19_AUTOSAR/05_BSW-General | L | required | 8 |
| Topic: ECU Configuration · 02_Software/19_AUTOSAR/06_ECU-Configuration | M | required | 4 |
| Topic: Architecture Overview · 05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview | XL | required | 11 |
| Topic: Workspace and Build Pipeline · 05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline | L | required | 7 |
| Topic: Configuration Process · 05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process | L | required | 8 |
| Topic: Description Formats · 05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats | L | required | 8 |
| Topic: Code Generation · 05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation | L | required | 8 |
| Topic: Compiler and Linker · 05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker | XL | required | 10 |
| Topic: Post-Build · 05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build | XL | required | 10 |

## M3 Startup and OS (7 cards)

Startup and shutdown, OS and scheduling, and the general OS and AUTOSAR mode-management topics.

| Card | Size | Priority | Notes |
|------|------|----------|-------|
| Topic: OS Fundamentals · 02_Software/04_Operating-Systems/01_OS-Fundamentals | M | recommended | 3 |
| Topic: RTOS Basics · 02_Software/04_Operating-Systems/03_RTOS/01_RTOS-Basics | M | required | 3 |
| Topic: RTA-OS (AUTOSAR OS) · 02_Software/04_Operating-Systems/03_RTOS/11_RTAOS | L | required | 8 |
| Topic: Mode Management · 02_Software/19_AUTOSAR/07_Mode-Management | M | required | 4 |
| Topic: Timing and Multicore · 02_Software/19_AUTOSAR/18_Timing-and-Multicore | M | recommended | 3 |
| Topic: Startup and Shutdown · 05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown | XL | required | 12 |
| Topic: OS and Scheduling · 05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling | XL | required | 15 |

## M4 RTE (4 cards)

RTE and legacy processes, and AUTOSAR layered architecture, software components and RTE.

| Card | Size | Priority | Notes |
|------|------|----------|-------|
| Topic: Layered Architecture · 02_Software/19_AUTOSAR/01_Layered-Architecture | M | required | 4 |
| Topic: Software Components and VFB · 02_Software/19_AUTOSAR/03_Software-Components-and-VFB | XL | required | 10 |
| Topic: RTE · 02_Software/19_AUTOSAR/04_RTE | L | required | 8 |
| Topic: RTE and Legacy Processes · 05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes | XL | required | 12 |

## M5 Basic Software (26 cards)

Every basic-software domain of the reference package and the matching AUTOSAR stacks.

| Card | Size | Priority | Notes |
|------|------|----------|-------|
| Topic: Communication Stack · 02_Software/19_AUTOSAR/08_Communication-Stack | XL | required | 11 |
| Topic: Memory Stack · 02_Software/19_AUTOSAR/09_Memory-Stack | M | required | 5 |
| Topic: Diagnostic Stack · 02_Software/19_AUTOSAR/10_Diagnostic-Stack | M | required | 5 |
| Topic: MCAL · 02_Software/19_AUTOSAR/11_MCAL | L | required | 7 |
| Topic: IO Hardware Abstraction and Complex Drivers · 02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD | S | required | 2 |
| Topic: Watchdog Stack · 02_Software/19_AUTOSAR/13_Watchdog-Stack | S | required | 2 |
| Topic: Crypto Stack · 02_Software/19_AUTOSAR/14_Crypto-Stack | M | recommended | 4 |
| Topic: End-to-End Protection · 02_Software/19_AUTOSAR/15_End-to-End-Protection | M | recommended | 3 |
| Topic: Libraries · 02_Software/19_AUTOSAR/16_Libraries | M | recommended | 3 |
| Topic: Measurement and Calibration · 02_Software/19_AUTOSAR/17_Measurement-and-Calibration | M | required | 3 |
| Topic: Mode Management · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/01_Mode-Management | M | required | 4 |
| Topic: Memory Stack · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/02_Memory-Stack | L | required | 7 |
| Topic: CAN Stack · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/03_CAN-Stack | L | required | 7 |
| Topic: Com Services · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/04_Com-Services | L | required | 8 |
| Topic: Transport and Measurement Protocols · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/05_Transport-and-Measurement-Protocols | M | recommended | 4 |
| Topic: Other Buses · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/06_Other-Buses | M | optional | 5 |
| Topic: Protected Communication · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/07_Protected-Communication | M | recommended | 3 |
| Topic: Diagnostic Communication · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/08_Diagnostic-Communication | L | required | 7 |
| Topic: Fault Management · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/09_Fault-Management | L | required | 9 |
| Topic: MCAL · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/10_MCAL | XL | required | 10 |
| Topic: IO Services · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/11_IO-Services | M | required | 4 |
| Topic: Complex Drivers · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/12_Complex-Drivers | L | recommended | 6 |
| Topic: Safety · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/13_Safety | L | required | 8 |
| Topic: Security · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/14_Security | L | recommended | 9 |
| Topic: Calibration and Measurement · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/15_Calibration-and-Measurement | L | required | 7 |
| Topic: Libraries · 05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/16_Libraries | L | recommended | 7 |

## M6 Application (9 cards)

Application software of the reference package and automotive domain concepts.

| Card | Size | Priority | Notes |
|------|------|----------|-------|
| Topic: Automotive Concepts · 05_Advanced-Topics/02_Automotive_Concepts | L | required | 6 |
| Topic: Application Architecture · 05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/01_Application-Architecture | L | required | 6 |
| Topic: Air System · 05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/02_Air-System | M | recommended | 4 |
| Topic: Fuel and Injection · 05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/03_Fuel-and-Injection | L | recommended | 6 |
| Topic: Combustion · 05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/04_Combustion | L | recommended | 6 |
| Topic: Exhaust Aftertreatment · 05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/05_Exhaust-Aftertreatment | XL | recommended | 11 |
| Topic: Engine Coordination · 05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/06_Engine-Coordination | L | recommended | 7 |
| Topic: Vehicle and Powertrain · 05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/07_Vehicle-and-Powertrain | XL | recommended | 10 |
| Topic: System Diagnosis · 05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/08_System-Diagnosis | M | recommended | 3 |

## M7 Flows and recipes (8 cards)

End-to-end flows, multicore and variants, integration recipes, tools, simulation and the open-toolchain product concept.

| Card | Size | Priority | Notes |
|------|------|----------|-------|
| Topic: End-to-End Flows · 05_Advanced-Topics/03_ECU-Software-Architecture/13_End-to-End-Flows | XL | required | 10 |
| Topic: Multicore and Variants · 05_Advanced-Topics/03_ECU-Software-Architecture/14_Multicore-and-Variants | L | required | 7 |
| Topic: Integration Recipes · 05_Advanced-Topics/03_ECU-Software-Architecture/15_Integration-Recipes | XL | required | 10 |
| Topic: Tool Inventory · 05_Advanced-Topics/03_ECU-Software-Architecture/16_Tool-Inventory | XL | required | 10 |
| Topic: Simulation and CI · 05_Advanced-Topics/03_ECU-Software-Architecture/17_Simulation-and-CI | M | recommended | 5 |
| Topic: Mechanisms in Practice · 05_Advanced-Topics/03_ECU-Software-Architecture/19_Mechanisms-in-Practice | XL | required | 14 |
| Topic: Function Map · 05_Advanced-Topics/03_ECU-Software-Architecture/20_Function-Map | XL | required | 22 |
| Topic: Open-Toolchain ECU Platform · 06_Product_Concepts/01_Open-Toolchain-ECU-Platform | L | recommended | 7 |

## M8 Atlas (21 cards)

One page per package of the reference package.

| Card | Size | Priority | Notes |
|------|------|----------|-------|
| Topic: Application Supervisor · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/01_Application-Supervisor | M | recommended | 5 |
| Topic: Air System · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/02_Air-System | M | recommended | 3 |
| Topic: Combustion System · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/03_Combustion-System | L | recommended | 6 |
| Topic: Exhaust System · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/04_Exhaust-System | XL | recommended | 12 |
| Topic: Engine and Torque · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/05_Engine-and-Torque | L | recommended | 8 |
| Topic: Fuel System · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/06_Fuel-System | M | recommended | 5 |
| Topic: Powertrain and Vehicle · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/07_Powertrain-and-Vehicle | L | recommended | 8 |
| Topic: Device Encapsulation · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/08_Device-Encapsulation | XL | recommended | 16 |
| Topic: MCAL · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/09_MCAL | S | recommended | 1 |
| Topic: Complex Drivers · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/10_Complex-Drivers | M | recommended | 5 |
| Topic: Communication Stack · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack | XL | recommended | 10 |
| Topic: Infrastructure · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure | L | recommended | 8 |
| Topic: IO Services · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/13_IO-Services | M | recommended | 3 |
| Topic: Memory Stack · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/14_Memory-Stack | S | recommended | 1 |
| Topic: System Services · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services | XL | recommended | 13 |
| Topic: RTE · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/16_RTE | S | recommended | 1 |
| Topic: AUTOSAR Libraries · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/17_AUTOSAR-Libraries | M | recommended | 4 |
| Topic: Software and Tool Configuration · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/18_Software-and-Tool-Configuration | L | recommended | 9 |
| Topic: Customer Shared Software · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/19_Customer-Shared-Software | XL | recommended | 10 |
| Topic: Simulation Support · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/20_Simulation-Support | M | recommended | 3 |
| Topic: Workspace Folders · 05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/21_Workspace-Folders | XL | recommended | 10 |

## M9 General roadmap topics (46 cards)

Remaining general roadmap topics linked to the reference package.

| Card | Size | Priority | Notes |
|------|------|----------|-------|
| Topic: Computer Architecture · 01_Hardware/01_Electronics/05_Computer-Architecture | M | required | 5 |
| Topic: C · 02_Software/01_Programming-Languages/01_C | L | required | 8 |
| Topic: Python · 02_Software/01_Programming-Languages/03_Python | S | recommended | 1 |
| Topic: Assembly · 02_Software/01_Programming-Languages/04_Assembly | S | optional | 2 |
| Topic: Algorithms and Data Structures · 02_Software/02_Programming-Fundamentals/01_Algorithms-and-Data-Structures | M | required | 3 |
| Topic: Design Patterns · 02_Software/02_Programming-Fundamentals/02_Design-Patterns | M | required | 5 |
| Topic: State Machines · 02_Software/02_Programming-Fundamentals/03_State-Machines | M | required | 4 |
| Topic: Memory Management · 02_Software/02_Programming-Fundamentals/04_Memory-Management | M | required | 4 |
| Topic: GPIO · 02_Software/03_Microcontrollers/01_GPIO | S | required | 2 |
| Topic: ADC / DAC · 02_Software/03_Microcontrollers/02_ADC-DAC | S | required | 2 |
| Topic: Timers / Counters · 02_Software/03_Microcontrollers/03_Timers-Counters | M | required | 3 |
| Topic: PWM · 02_Software/03_Microcontrollers/04_PWM | S | required | 2 |
| Topic: Watchdog · 02_Software/03_Microcontrollers/05_Watchdog | S | required | 2 |
| Topic: Interrupts · 02_Software/03_Microcontrollers/06_Interrupts | M | required | 3 |
| Topic: DMA · 02_Software/03_Microcontrollers/07_DMA | S | required | 2 |
| Topic: Clock Management · 02_Software/03_Microcontrollers/08_Clock-Management | S | required | 2 |
| Topic: Power Management · 02_Software/03_Microcontrollers/09_Power-Management | S | recommended | 2 |
| Topic: Bootloader / DFU · 02_Software/03_Microcontrollers/10_Bootloader-DFU | M | recommended | 3 |
| Topic: RTC (Real Time Clock) · 02_Software/03_Microcontrollers/11_RTC | S | optional | 1 |
| Topic: JTAG / SWD · 02_Software/06_Debugging/01_JTAG-SWD | S | required | 1 |
| Topic: Git · 02_Software/07_Version-Control/01_Git | S | required | 1 |
| Topic: V-Model · 02_Software/08_SDLC-Models/02_V-Model | S | recommended | 1 |
| Topic: CI/CD Pipelines · 02_Software/09_Testing/02_CI-CD-Pipelines | S | recommended | 1 |
| Topic: SIL / HIL Testing · 02_Software/09_Testing/03_SIL-HIL-Testing | S | optional | 2 |
| Topic: Standards and Certifications · 02_Software/09_Testing/04_Standards-and-Certifications | M | optional | 4 |
| Topic: NOR / NAND · 02_Software/10_Memory-Technologies-and-File-Systems/01_Flash-Memory/01_NOR-NAND | S | recommended | 1 |
| Topic: EEPROM · 02_Software/10_Memory-Technologies-and-File-Systems/02_EEPROM | S | recommended | 1 |
| Topic: SRAM / DRAM · 02_Software/10_Memory-Technologies-and-File-Systems/03_SRAM-DRAM | S | recommended | 1 |
| Topic: File Systems · 02_Software/10_Memory-Technologies-and-File-Systems/04_File-Systems | S | recommended | 1 |
| Topic: Sensors · 02_Software/12_Sensors-and-Actuators/01_Sensors | S | optional | 2 |
| Topic: Actuators · 02_Software/12_Sensors-and-Actuators/02_Actuators | S | optional | 2 |
| Topic: DSP Basics and Filter Design · 02_Software/13_Digital-Signal-Processing/01_DSP-Basics-and-Filter-Design | S | optional | 1 |
| Topic: PID Controller · 02_Software/14_Control-Theory/01_PID-Controller | S | optional | 1 |
| Topic: MATLAB / Simulink · 02_Software/14_Control-Theory/02_MATLAB-Simulink | S | optional | 1 |
| Topic: Cryptography · 02_Software/15_Embedded-Security/02_Cryptography | S | optional | 1 |
| Topic: Secure Boot and Firmware Update · 02_Software/15_Embedded-Security/03_Secure-Boot-and-Firmware-Update | S | optional | 2 |
| Topic: AI and ML Basics · 02_Software/18_Edge-AI/01_AI-and-ML-Basics | S | optional | 1 |
| Topic: UART · 03_Interfaces-and-Protocols/01_Basic/01_UART | S | required | 1 |
| Topic: I2C · 03_Interfaces-and-Protocols/01_Basic/02_I2C | S | required | 1 |
| Topic: SPI · 03_Interfaces-and-Protocols/01_Basic/03_SPI | S | required | 2 |
| Topic: CAN · 03_Interfaces-and-Protocols/05_Automotive/01_CAN | M | recommended | 5 |
| Topic: LIN · 03_Interfaces-and-Protocols/05_Automotive/02_LIN | S | optional | 1 |
| Topic: FlexRay · 03_Interfaces-and-Protocols/05_Automotive/04_FlexRay | S | optional | 1 |
| Topic: SENT · 03_Interfaces-and-Protocols/05_Automotive/05_SENT | S | optional | 1 |
| Topic: XCP · 03_Interfaces-and-Protocols/05_Automotive/06_XCP | S | recommended | 1 |
| Topic: UDS and OBD · 03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD | S | required | 2 |

Totals: 144 cards, 665 planned notes.
