# Embedded and AUTOSAR Architecture Knowledge

A structured knowledge repository for embedded systems engineering, organised folder for folder
like the [Embedded Engineering Roadmap](Embedded-Engineering-Roadmap.md), and linked throughout to a
production AUTOSAR-Classic engine-ECU software, called **the reference package** here.

- **General knowledge** — every roadmap topic, in the areas `01_` to `04_`, plus AUTOSAR Classic in
  [`02_Software/19_AUTOSAR`](02_Software/19_AUTOSAR/).
- **Specific knowledge** — how the reference package applies it, down to packages, `.c/.h`, configuration,
  tools and flows, in [`05_Advanced-Topics/03_ECU-Software-Architecture`](05_Advanced-Topics/03_ECU-Software-Architecture/).
- **Product concepts** — applying it with other toolchains, in [`06_Product_Concepts`](06_Product_Concepts/).

Legend: 🟨 Required · 🟧 Recommended · ⬜ Optional (priorities from the roadmap picture) · 🔗 linked to the reference package · ✚ added to the roadmap.

Formats: [docs/FORMAT.md](docs/FORMAT.md) · Backlog: [docs/BACKLOG.md](docs/BACKLOG.md) · Rules: [CLAUDE.md](CLAUDE.md)

<!-- index:start (generated: kb index) -->

---

## 01 — Hardware

### [Electronics](01_Hardware/01_Electronics/)
- 🟨 [Basic Math and Calculus](01_Hardware/01_Electronics/01_Basic-Math-and-Calculus/)
- 🟨 [Principles of Electric Circuits](01_Hardware/01_Electronics/02_Principles-of-Electric-Circuits/)
- 🟨 [Electronics Fundamentals](01_Hardware/01_Electronics/03_Electronics-Fundamentals/)
- 🟨 [Digital Design](01_Hardware/01_Electronics/04_Digital-Design/)
- 🟨 🔗 [Computer Architecture](01_Hardware/01_Electronics/05_Computer-Architecture/)

### [Test Equipment](01_Hardware/02_Test-Equipment/)
- 🟨 [Multimeter](01_Hardware/02_Test-Equipment/01_Multimeter/)
- 🟨 [Logic / Protocol Analyzer](01_Hardware/02_Test-Equipment/02_Logic-Protocol-Analyzer/)
- 🟧 [Oscilloscope](01_Hardware/02_Test-Equipment/03_Oscilloscope/)

### [Prototyping Skills](01_Hardware/03_Prototyping-Skills/)
- 🟧 [Breadboarding](01_Hardware/03_Prototyping-Skills/01_Breadboarding/)
- 🟧 [Hardware Design Basics](01_Hardware/03_Prototyping-Skills/02_Hardware-Design-Basics/)
- 🟧 [PCB Design / EMC](01_Hardware/03_Prototyping-Skills/03_PCB-Design-EMC/)
- 🟧 [Soldering / Rework](01_Hardware/03_Prototyping-Skills/04_Soldering-Rework/)

### ⬜ [FPGA Development](01_Hardware/04_FPGA-Development/)


---

## 02 — Software

### [Programming Languages](02_Software/01_Programming-Languages/)
- 🟨 🔗 [C](02_Software/01_Programming-Languages/01_C/)
- 🟧 [C++](02_Software/01_Programming-Languages/02_Cpp/)
- 🟧 🔗 [Python](02_Software/01_Programming-Languages/03_Python/)
- ⬜ 🔗 [Assembly](02_Software/01_Programming-Languages/04_Assembly/)
- ⬜ [Rust](02_Software/01_Programming-Languages/05_Rust/)
- ⬜ [Zig](02_Software/01_Programming-Languages/06_Zig/)
- ⬜ [Go](02_Software/01_Programming-Languages/07_Go/)

### [Programming Fundamentals](02_Software/02_Programming-Fundamentals/)
- ⬜ [Basic Discrete Mathematics](02_Software/02_Programming-Fundamentals/00_Basic-Discrete-Mathematics/)
- 🟨 🔗 [Algorithms and Data Structures](02_Software/02_Programming-Fundamentals/01_Algorithms-and-Data-Structures/)
- 🟨 🔗 [Design Patterns](02_Software/02_Programming-Fundamentals/02_Design-Patterns/)
- 🟨 🔗 [State Machines](02_Software/02_Programming-Fundamentals/03_State-Machines/)
- 🟨 🔗 [Memory Management](02_Software/02_Programming-Fundamentals/04_Memory-Management/)

### [Microcontrollers](02_Software/03_Microcontrollers/)
- 🟨 🔗 [GPIO](02_Software/03_Microcontrollers/01_GPIO/)
- 🟨 🔗 [ADC / DAC](02_Software/03_Microcontrollers/02_ADC-DAC/)
- 🟨 🔗 [Timers / Counters](02_Software/03_Microcontrollers/03_Timers-Counters/)
- 🟨 🔗 [PWM](02_Software/03_Microcontrollers/04_PWM/)
- 🟨 🔗 [Watchdog](02_Software/03_Microcontrollers/05_Watchdog/)
- 🟨 🔗 [Interrupts](02_Software/03_Microcontrollers/06_Interrupts/)
- 🟨 🔗 [DMA](02_Software/03_Microcontrollers/07_DMA/)
- 🟨 🔗 [Clock Management](02_Software/03_Microcontrollers/08_Clock-Management/)
- 🟧 🔗 [Power Management](02_Software/03_Microcontrollers/09_Power-Management/)
- 🟧 🔗 [Bootloader / DFU](02_Software/03_Microcontrollers/10_Bootloader-DFU/)
- ⬜ 🔗 [RTC (Real Time Clock)](02_Software/03_Microcontrollers/11_RTC/)

### [Operating Systems](02_Software/04_Operating-Systems/)
- 🟧 🔗 [OS Fundamentals](02_Software/04_Operating-Systems/01_OS-Fundamentals/)
- **[Embedded Linux](02_Software/04_Operating-Systems/02_Embedded-Linux/)**
  - 🟧 [Linux Kernel](02_Software/04_Operating-Systems/02_Embedded-Linux/01_Linux-Kernel/)
  - 🟧 [Device Drivers](02_Software/04_Operating-Systems/02_Embedded-Linux/02_Device-Drivers/)
  - ⬜ [U-Boot](02_Software/04_Operating-Systems/02_Embedded-Linux/03_U-Boot/)
  - ⬜ [Buildroot / Yocto](02_Software/04_Operating-Systems/02_Embedded-Linux/04_Buildroot-Yocto/)
  - ⬜ [Threading / Parallelism](02_Software/04_Operating-Systems/02_Embedded-Linux/05_Threading-Parallelism/)
  - ⬜ [IPC](02_Software/04_Operating-Systems/02_Embedded-Linux/06_IPC/)
  - ⬜ [Qt Framework](02_Software/04_Operating-Systems/02_Embedded-Linux/07_Qt-Framework/)
  - ⬜ [High-Performance Computing](02_Software/04_Operating-Systems/02_Embedded-Linux/08_High-Performance-Computing/)
- **[Real-Time OS](02_Software/04_Operating-Systems/03_RTOS/)**
  - 🟨 🔗 [RTOS Basics](02_Software/04_Operating-Systems/03_RTOS/01_RTOS-Basics/)
  - 🟧 [FreeRTOS](02_Software/04_Operating-Systems/03_RTOS/02_FreeRTOS/)
  - 🟧 [Zephyr](02_Software/04_Operating-Systems/03_RTOS/03_Zephyr/)
  - ⬜ [QNX](02_Software/04_Operating-Systems/03_RTOS/04_QNX/)
  - ⬜ [µC/OS](02_Software/04_Operating-Systems/03_RTOS/05_uCOS/)
  - ⬜ [RT-Thread](02_Software/04_Operating-Systems/03_RTOS/06_RT-Thread/)
  - ⬜ [NuttX](02_Software/04_Operating-Systems/03_RTOS/07_NuttX/)
  - ⬜ [Mbed OS](02_Software/04_Operating-Systems/03_RTOS/08_Mbed-OS/)
  - ⬜ [VxWorks](02_Software/04_Operating-Systems/03_RTOS/09_VxWorks/)
  - ⬜ [Azure RTOS (ThreadX)](02_Software/04_Operating-Systems/03_RTOS/10_Azure-RTOS-ThreadX/)
  - 🟨 🔗 [RTA-OS (AUTOSAR OS)](02_Software/04_Operating-Systems/03_RTOS/11_RTAOS/)

### [Build System](02_Software/05_Build-System/)
- 🟨 🔗 [Compilers / GCC](02_Software/05_Build-System/01_Compilers-GCC/)
- 🟨 🔗 [Make / CMake](02_Software/05_Build-System/02_Make-CMake/)
  - ⬜ [CMake](02_Software/05_Build-System/02_Make-CMake/02_Cmake/)
- 🟧 [Bash Scripting](02_Software/05_Build-System/03_Bash-Scripting/)
- ⬜ [Docker](02_Software/05_Build-System/04_Docker/)

### [Debugging](02_Software/06_Debugging/)
- 🟨 🔗 [JTAG / SWD](02_Software/06_Debugging/01_JTAG-SWD/)
- 🟨 [GDB](02_Software/06_Debugging/02_GDB/)
- ⬜ [OpenOCD](02_Software/06_Debugging/03_OpenOCD/)

### [Version Control](02_Software/07_Version-Control/)
- 🟨 🔗 [Git](02_Software/07_Version-Control/01_Git/)
- ⬜ [SVN](02_Software/07_Version-Control/02_SVN/)

### [SDLC Models](02_Software/08_SDLC-Models/)
- 🟧 [Agile / SCRUM](02_Software/08_SDLC-Models/01_Agile-SCRUM/)
- 🟧 🔗 [V-Model](02_Software/08_SDLC-Models/02_V-Model/)

### [Testing](02_Software/09_Testing/)
- 🟨 [TDD and Unit Testing](02_Software/09_Testing/01_TDD-and-Unit-Testing/)
- 🟧 🔗 [CI/CD Pipelines](02_Software/09_Testing/02_CI-CD-Pipelines/)
- ⬜ 🔗 [SIL / HIL Testing](02_Software/09_Testing/03_SIL-HIL-Testing/)
- ⬜ 🔗 [Standards and Certifications](02_Software/09_Testing/04_Standards-and-Certifications/)

### [Memory Technologies and File Systems](02_Software/10_Memory-Technologies-and-File-Systems/)
- **[Flash Memory](02_Software/10_Memory-Technologies-and-File-Systems/01_Flash-Memory/)**
  - 🟧 🔗 [NOR / NAND](02_Software/10_Memory-Technologies-and-File-Systems/01_Flash-Memory/01_NOR-NAND/)
  - 🟧 [eMMC](02_Software/10_Memory-Technologies-and-File-Systems/01_Flash-Memory/02_eMMC/)
  - 🟧 [SD Card](02_Software/10_Memory-Technologies-and-File-Systems/01_Flash-Memory/03_SD-Card/)
- 🟧 🔗 [EEPROM](02_Software/10_Memory-Technologies-and-File-Systems/02_EEPROM/)
- 🟧 🔗 [SRAM / DRAM](02_Software/10_Memory-Technologies-and-File-Systems/03_SRAM-DRAM/)
- 🟧 🔗 [File Systems](02_Software/10_Memory-Technologies-and-File-Systems/04_File-Systems/)

### [Hardware Simulation / Emulation](02_Software/11_Hardware-Simulation-Emulation/)
- 🟧 [QEMU](02_Software/11_Hardware-Simulation-Emulation/01_QEMU/)
- 🟧 [Renode](02_Software/11_Hardware-Simulation-Emulation/02_Renode/)

### [Sensors and Actuators](02_Software/12_Sensors-and-Actuators/)
- ⬜ 🔗 [Sensors](02_Software/12_Sensors-and-Actuators/01_Sensors/)
- ⬜ 🔗 [Actuators](02_Software/12_Sensors-and-Actuators/02_Actuators/)

### [Digital Signal Processing](02_Software/13_Digital-Signal-Processing/)
- ⬜ 🔗 [DSP Basics and Filter Design](02_Software/13_Digital-Signal-Processing/01_DSP-Basics-and-Filter-Design/)
- ⬜ [Discrete Fourier Transform / FFT](02_Software/13_Digital-Signal-Processing/02_Discrete-Fourier-Transform-FFT/)

### [Control Theory](02_Software/14_Control-Theory/)
- ⬜ 🔗 [PID Controller](02_Software/14_Control-Theory/01_PID-Controller/)
- ⬜ 🔗 [MATLAB / Simulink](02_Software/14_Control-Theory/02_MATLAB-Simulink/)

### [Embedded Security](02_Software/15_Embedded-Security/)
- ⬜ [Hardware Hacking](02_Software/15_Embedded-Security/01_Hardware-Hacking/)
- ⬜ 🔗 [Cryptography](02_Software/15_Embedded-Security/02_Cryptography/)
- ⬜ 🔗 [Secure Boot and Firmware Update](02_Software/15_Embedded-Security/03_Secure-Boot-and-Firmware-Update/)

### ⬜ [Embedded GUI](02_Software/16_Embedded-GUI/)

### [IoT (Internet of Things)](02_Software/17_IoT/)
- ⬜ [Delta OTA Firmware Update](02_Software/17_IoT/01_Delta-OTA-Firmware-Update/)

### [Edge AI](02_Software/18_Edge-AI/)
- ⬜ 🔗 [AI and ML Basics](02_Software/18_Edge-AI/01_AI-and-ML-Basics/)
- ⬜ [TensorFlow Lite](02_Software/18_Edge-AI/02_TensorFlow-Lite/)
- ⬜ [TinyML](02_Software/18_Edge-AI/03_TinyML/)

### [AUTOSAR Classic](02_Software/19_AUTOSAR/)
- 🟨 🔗 ✚ [Layered Architecture](02_Software/19_AUTOSAR/01_Layered-Architecture/)
- 🟨 🔗 ✚ [Methodology and Templates](02_Software/19_AUTOSAR/02_Methodology-and-Templates/)
- 🟨 🔗 ✚ [Software Components and VFB](02_Software/19_AUTOSAR/03_Software-Components-and-VFB/)
- 🟨 🔗 ✚ [RTE](02_Software/19_AUTOSAR/04_RTE/)
- 🟨 🔗 ✚ [BSW General](02_Software/19_AUTOSAR/05_BSW-General/)
- 🟨 🔗 ✚ [ECU Configuration](02_Software/19_AUTOSAR/06_ECU-Configuration/)
- 🟨 🔗 ✚ [Mode Management](02_Software/19_AUTOSAR/07_Mode-Management/)
- 🟨 🔗 ✚ [Communication Stack](02_Software/19_AUTOSAR/08_Communication-Stack/)
- 🟨 🔗 ✚ [Memory Stack](02_Software/19_AUTOSAR/09_Memory-Stack/)
- 🟨 🔗 ✚ [Diagnostic Stack](02_Software/19_AUTOSAR/10_Diagnostic-Stack/)
- 🟨 🔗 ✚ [MCAL](02_Software/19_AUTOSAR/11_MCAL/)
- 🟨 🔗 ✚ [IO Hardware Abstraction and Complex Drivers](02_Software/19_AUTOSAR/12_IO-Hardware-Abstraction-and-CDD/)
- 🟨 🔗 ✚ [Watchdog Stack](02_Software/19_AUTOSAR/13_Watchdog-Stack/)
- 🟧 🔗 ✚ [Crypto Stack](02_Software/19_AUTOSAR/14_Crypto-Stack/)
- 🟧 🔗 ✚ [End-to-End Protection](02_Software/19_AUTOSAR/15_End-to-End-Protection/)
- 🟧 🔗 ✚ [Libraries](02_Software/19_AUTOSAR/16_Libraries/)
- 🟨 🔗 ✚ [Measurement and Calibration](02_Software/19_AUTOSAR/17_Measurement-and-Calibration/)
- 🟧 🔗 ✚ [Timing and Multicore](02_Software/19_AUTOSAR/18_Timing-and-Multicore/)


---

## 03 — Interfaces and Protocols

### [Basic Protocols](03_Interfaces-and-Protocols/01_Basic/)
- 🟨 🔗 [UART](03_Interfaces-and-Protocols/01_Basic/01_UART/)
- 🟨 🔗 [I2C](03_Interfaces-and-Protocols/01_Basic/02_I2C/)
- 🟨 🔗 [SPI](03_Interfaces-and-Protocols/01_Basic/03_SPI/)
- ⬜ [SDIO](03_Interfaces-and-Protocols/01_Basic/04_SDIO/)
- ⬜ [I3C](03_Interfaces-and-Protocols/01_Basic/05_I3C/)
- ⬜ [1-Wire](03_Interfaces-and-Protocols/01_Basic/06_1-Wire/)

### [High-Speed Protocols](03_Interfaces-and-Protocols/02_High-Speed/)
- 🟧 [Ethernet](03_Interfaces-and-Protocols/02_High-Speed/01_Ethernet/)
- 🟧 [USB](03_Interfaces-and-Protocols/02_High-Speed/02_USB/)
- ⬜ [PCIe](03_Interfaces-and-Protocols/02_High-Speed/03_PCIe/)

### [Wireless Protocols](03_Interfaces-and-Protocols/03_Wireless/)
- 🟧 [Bluetooth / BLE](03_Interfaces-and-Protocols/03_Wireless/01_Bluetooth/)
- 🟧 [Wi-Fi](03_Interfaces-and-Protocols/03_Wireless/02_Wi-Fi/)
- ⬜ [LoRa / LoRaWAN](03_Interfaces-and-Protocols/03_Wireless/03_LoRa/)
- ⬜ [Zigbee](03_Interfaces-and-Protocols/03_Wireless/04_Zigbee/)
- ⬜ [Thread](03_Interfaces-and-Protocols/03_Wireless/05_Thread/)
- ⬜ [Matter](03_Interfaces-and-Protocols/03_Wireless/06_Matter/)
- ⬜ [UWB](03_Interfaces-and-Protocols/03_Wireless/07_UWB/)

### [Industrial Protocols](03_Interfaces-and-Protocols/04_Industrial/)
- 🟧 [Modbus](03_Interfaces-and-Protocols/04_Industrial/01_Modbus/)
- ⬜ [Profinet](03_Interfaces-and-Protocols/04_Industrial/02_Profinet/)
- ⬜ [EtherCAT](03_Interfaces-and-Protocols/04_Industrial/03_EtherCAT/)
- 🟧 [MQTT](03_Interfaces-and-Protocols/04_Industrial/04_MQTT/)
- ⬜ [CoAP](03_Interfaces-and-Protocols/04_Industrial/05_CoAP/)
- ⬜ [RS-485](03_Interfaces-and-Protocols/04_Industrial/06_RS485/)

### [Automotive Protocols](03_Interfaces-and-Protocols/05_Automotive/)
- 🟧 🔗 [CAN](03_Interfaces-and-Protocols/05_Automotive/01_CAN/)
- ⬜ 🔗 [LIN](03_Interfaces-and-Protocols/05_Automotive/02_LIN/)
- ⬜ [MOST](03_Interfaces-and-Protocols/05_Automotive/03_MOST/)
- ⬜ 🔗 [FlexRay](03_Interfaces-and-Protocols/05_Automotive/04_FlexRay/)
- ⬜ 🔗 ✚ [SENT](03_Interfaces-and-Protocols/05_Automotive/05_SENT/)
- 🟧 🔗 ✚ [XCP](03_Interfaces-and-Protocols/05_Automotive/06_XCP/)
- 🟨 🔗 ✚ [UDS and OBD](03_Interfaces-and-Protocols/05_Automotive/07_UDS-and-OBD/)

### [Network Protocols](03_Interfaces-and-Protocols/06_Network/)
- ⬜ [TCP/IP](03_Interfaces-and-Protocols/06_Network/01_TCP-IP/)
- ⬜ [UDP](03_Interfaces-and-Protocols/06_Network/02_UDP/)
- ⬜ [Network Fundamentals](03_Interfaces-and-Protocols/06_Network/03_Network_Fundamentals/)

### [Cellular](03_Interfaces-and-Protocols/07_Cellular/)
- ⬜ [GSM / LTE](03_Interfaces-and-Protocols/07_Cellular/01_GSM-LTE/)
- ⬜ [LTE-M / 5G](03_Interfaces-and-Protocols/07_Cellular/02_LTE-M-5G/)
- ⬜ [NB-IoT](03_Interfaces-and-Protocols/07_Cellular/03_NB-IoT/)

### [Digital Audio Protocols](03_Interfaces-and-Protocols/08_Digital-Audio-Protocols/)
- ⬜ [I2S](03_Interfaces-and-Protocols/08_Digital-Audio-Protocols/01_I2S/)
- ⬜ [PCM](03_Interfaces-and-Protocols/08_Digital-Audio-Protocols/02_PCM/)

### [Display and Camera Protocols](03_Interfaces-and-Protocols/09_Display-and-Camera-Protocols/)
- ⬜ [SCCB](03_Interfaces-and-Protocols/09_Display-and-Camera-Protocols/01_SCCB/)
- ⬜ [MIPI CSI-2](03_Interfaces-and-Protocols/09_Display-and-Camera-Protocols/02_MIPI-CSI-2/)
- ⬜ [MIPI DSI](03_Interfaces-and-Protocols/09_Display-and-Camera-Protocols/03_MIPI-DSI/)
- ⬜ [HDMI](03_Interfaces-and-Protocols/09_Display-and-Camera-Protocols/04_HDMI/)


---

## 04 — Soft Skills

### 🟨 [Communication Skills](04_Soft-Skills/01_Communication-Skills/)

### 🟨 [Problem Solving and Critical Thinking](04_Soft-Skills/02_Problem-Solving-and-Critical-Thinking/)

### 🟨 [Teamwork and Collaboration](04_Soft-Skills/03_Teamwork-and-Collaboration/)

### 🟨 [Organizational and Time Management](04_Soft-Skills/04_Organizational-and-Time-Management/)

### 🟨 [Self-Driven and Independent](04_Soft-Skills/05_Self-Driven-and-Independent/)

### 🟨 [Adaptability and Patience](04_Soft-Skills/06_Adaptability-and-Patience/)


---

## 05 — Advanced Topics

### ⬜ [Advanced Discrete Mathematics](05_Advanced-Topics/01_Advanced-Discrete-Mathematics/)

### 🟨 🔗 [Automotive Concepts](05_Advanced-Topics/02_Automotive_Concepts/)

### [ECU Software Architecture](05_Advanced-Topics/03_ECU-Software-Architecture/)
- 🟨 🔗 ✚ [Architecture Overview](05_Advanced-Topics/03_ECU-Software-Architecture/01_Architecture-Overview/)
- 🟨 🔗 ✚ [Workspace and Build Pipeline](05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/)
- 🟨 🔗 ✚ [Configuration Process](05_Advanced-Topics/03_ECU-Software-Architecture/03_Configuration-Process/)
- 🟨 🔗 ✚ [Description Formats](05_Advanced-Topics/03_ECU-Software-Architecture/04_Description-Formats/)
- 🟨 🔗 ✚ [Code Generation](05_Advanced-Topics/03_ECU-Software-Architecture/05_Code-Generation/)
- 🟨 🔗 ✚ [Compiler and Linker](05_Advanced-Topics/03_ECU-Software-Architecture/06_Compiler-and-Linker/)
- 🟨 🔗 ✚ [Post-Build](05_Advanced-Topics/03_ECU-Software-Architecture/07_Post-Build/)
- 🟨 🔗 ✚ [Startup and Shutdown](05_Advanced-Topics/03_ECU-Software-Architecture/08_Startup-and-Shutdown/)
- 🟨 🔗 ✚ [OS and Scheduling](05_Advanced-Topics/03_ECU-Software-Architecture/09_OS-and-Scheduling/)
- 🟨 🔗 ✚ [RTE and Legacy Processes](05_Advanced-Topics/03_ECU-Software-Architecture/10_RTE-and-Legacy-Processes/)
- **[Basic Software](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/)**
  - 🟨 🔗 ✚ [Mode Management](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/01_Mode-Management/)
  - 🟨 🔗 ✚ [Memory Stack](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/02_Memory-Stack/)
  - 🟨 🔗 ✚ [CAN Stack](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/03_CAN-Stack/)
  - 🟨 🔗 ✚ [Com Services](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/04_Com-Services/)
  - 🟧 🔗 ✚ [Transport and Measurement Protocols](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/05_Transport-and-Measurement-Protocols/)
  - ⬜ 🔗 ✚ [Other Buses](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/06_Other-Buses/)
  - 🟧 🔗 ✚ [Protected Communication](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/07_Protected-Communication/)
  - 🟨 🔗 ✚ [Diagnostic Communication](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/08_Diagnostic-Communication/)
  - 🟨 🔗 ✚ [Fault Management](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/09_Fault-Management/)
  - 🟨 🔗 ✚ [MCAL](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/10_MCAL/)
  - 🟨 🔗 ✚ [IO Services](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/11_IO-Services/)
  - 🟧 🔗 ✚ [Complex Drivers](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/12_Complex-Drivers/)
  - 🟨 🔗 ✚ [Safety](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/13_Safety/)
  - 🟧 🔗 ✚ [Security](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/14_Security/)
  - 🟨 🔗 ✚ [Calibration and Measurement](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/15_Calibration-and-Measurement/)
  - 🟧 🔗 ✚ [Libraries](05_Advanced-Topics/03_ECU-Software-Architecture/11_Basic-Software/16_Libraries/)
- **[Application Software](05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/)**
  - 🟨 🔗 ✚ [Application Architecture](05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/01_Application-Architecture/)
  - 🟧 🔗 ✚ [Air System](05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/02_Air-System/)
  - 🟧 🔗 ✚ [Fuel and Injection](05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/03_Fuel-and-Injection/)
  - 🟧 🔗 ✚ [Combustion](05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/04_Combustion/)
  - 🟧 🔗 ✚ [Exhaust Aftertreatment](05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/05_Exhaust-Aftertreatment/)
  - 🟧 🔗 ✚ [Engine Coordination](05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/06_Engine-Coordination/)
  - 🟧 🔗 ✚ [Vehicle and Powertrain](05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/07_Vehicle-and-Powertrain/)
  - 🟧 🔗 ✚ [System Diagnosis](05_Advanced-Topics/03_ECU-Software-Architecture/12_Application-Software/08_System-Diagnosis/)
- 🟨 🔗 ✚ [End-to-End Flows](05_Advanced-Topics/03_ECU-Software-Architecture/13_End-to-End-Flows/)
- 🟨 🔗 ✚ [Multicore and Variants](05_Advanced-Topics/03_ECU-Software-Architecture/14_Multicore-and-Variants/)
- 🟨 🔗 ✚ [Integration Recipes](05_Advanced-Topics/03_ECU-Software-Architecture/15_Integration-Recipes/)
- 🟨 🔗 ✚ [Tool Inventory](05_Advanced-Topics/03_ECU-Software-Architecture/16_Tool-Inventory/)
- 🟧 🔗 ✚ [Simulation and CI](05_Advanced-Topics/03_ECU-Software-Architecture/17_Simulation-and-CI/)
- **[Package Atlas](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/)**
  - 🟧 🔗 ✚ [Application Supervisor](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/01_Application-Supervisor/)
  - 🟧 🔗 ✚ [Air System](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/02_Air-System/)
  - 🟧 🔗 ✚ [Combustion System](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/03_Combustion-System/)
  - 🟧 🔗 ✚ [Exhaust System](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/04_Exhaust-System/)
  - 🟧 🔗 ✚ [Engine and Torque](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/05_Engine-and-Torque/)
  - 🟧 🔗 ✚ [Fuel System](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/06_Fuel-System/)
  - 🟧 🔗 ✚ [Powertrain and Vehicle](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/07_Powertrain-and-Vehicle/)
  - 🟧 🔗 ✚ [Device Encapsulation](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/08_Device-Encapsulation/)
  - 🟧 🔗 ✚ [MCAL](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/09_MCAL/)
  - 🟧 🔗 ✚ [Complex Drivers](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/10_Complex-Drivers/)
  - 🟧 🔗 ✚ [Communication Stack](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/11_Communication-Stack/)
  - 🟧 🔗 ✚ [Infrastructure](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/12_Infrastructure/)
  - 🟧 🔗 ✚ [IO Services](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/13_IO-Services/)
  - 🟧 🔗 ✚ [Memory Stack](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/14_Memory-Stack/)
  - 🟧 🔗 ✚ [System Services](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/15_System-Services/)
  - 🟧 🔗 ✚ [RTE](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/16_RTE/)
  - 🟧 🔗 ✚ [AUTOSAR Libraries](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/17_AUTOSAR-Libraries/)
  - 🟧 🔗 ✚ [Software and Tool Configuration](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/18_Software-and-Tool-Configuration/)
  - 🟧 🔗 ✚ [Customer Shared Software](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/19_Customer-Shared-Software/)
  - 🟧 🔗 ✚ [Simulation Support](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/20_Simulation-Support/)
  - 🟧 🔗 ✚ [Workspace Folders](05_Advanced-Topics/03_ECU-Software-Architecture/18_Package-Atlas/21_Workspace-Folders/)


---

## 06 — Product Concepts

### 🟧 🔗 ✚ [Open-Toolchain ECU Platform](06_Product_Concepts/01_Open-Toolchain-ECU-Platform/)

<!-- index:end -->

---

Roadmap picture and text: [Embedded Engineering Roadmap](https://github.com/m3y54m/Embedded-Engineering-Roadmap) by
Meysam Parvizi, licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). The folder layout
follows it; priorities and the AUTOSAR and reference-package additions are changes made here.
