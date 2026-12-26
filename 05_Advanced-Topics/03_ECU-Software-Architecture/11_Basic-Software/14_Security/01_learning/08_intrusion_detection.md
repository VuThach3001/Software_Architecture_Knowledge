---
id: ecu-bsw-security-n-08-intrusion-detection
title: Intrusion detection
kind: concept
packages: [NeoSecServices]
sources:
  spec:
    - { release: R20-11, document: SWS_IntrusionDetectionSystemManager, section: "1, 4.1, 5.1.1, 7.1, 7.3.2, 7.5, 7.7, 7.8.2.1" }
  code:
    - { package: NeoSecServices, path: "NeoSecServices" }
status: reviewed
---

# Cornell Notes

## Topic: Intrusion detection

### Cue Column
- What does detection add when protection already exists?
- What makes a good security event?
- Which attack slips through a simple limit per minute?
- Why can a very good detector still produce mostly false alarms?

### Notes Section

#### 1. Essence

```mermaid
flowchart LR
  subgraph CAR["In each vehicle"]
    S1["ECU sensor"] --> M["Manager in the ECU<br/>filters"]
    M --> R["Reporter<br/>collects"]
  end
  R --> B["Backend<br/>compares many vehicles"]
  B --> A["Security team<br/>judges"]
  A --> U["Reaction:<br/>update, new key, advice"]
  U -.-> CAR
  classDef app fill:#cfe8ff,color:#17324d
  classDef svc fill:#e6d9ff,color:#302448
  classDef out fill:#e0e0e0,color:#222222
  class S1 app
  class M,R svc
  class B,A,U out
```
*Information flows to the right and becomes less in quantity and richer in meaning. The reaction flows back.*

Protection tries to prevent an attack. **Detection** assumes that prevention will fail one day. It gives the
manufacturer a chance to notice, understand and repair. UN R155 asks manufacturers to monitor their vehicles
for attacks, so detection is a duty of the organisation and not only a feature of an ECU.

The AUTOSAR part inside an ECU is the Intrusion Detection System Manager (IdsM). It exists since R20-11. Its filters
and buffers are explained in the
[Crypto stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md) topic. This note looks at the design
around it.

##### Where to look

A sensor is any piece of software that already notices something unusual as part of its job.

| Place | Example of an observation | A harmless cause |
|---|---|---|
| Message authentication | The check of a message failed | A partner just restarted |
| Diagnostics | Several failed logins | A technician with an old tool |
| Software update | A signature did not match | A transfer error |
| Secure boot | A block was changed | An ageing memory cell |
| Network interface | A message nobody expects | A new variant with an incomplete description |

The right column is the main difficulty. The AUTOSAR specification states the same assumption: events also
occur in normal operation without any attack. One event is a hint and not a proof.

##### What makes a good event

1. **Specific.** "Signature of the update wrong" is better than "security error".
2. **With context.** A few extra bytes, such as the message concerned, help the analysis.
3. **Without secrets and personal data.** A report must not contain keys. Location or driver data need a legal basis.
4. **Limited.** An attacker may try to hide one event behind thousands of others.
5. **Comparable.** The same event has the same identifier and meaning in all ECUs.
6. **Trustworthy.** A time stamp helps to order events. A signature shows the backend that the report was not
   changed on its way.

##### Who reacts?

An ECU could react at once, for example by ignoring a sender. This is risky. A false alarm would then switch off
a function during a drive, and an attacker could trigger the reaction on purpose. The usual division is:

- The **ECU** uses only fixed, tested reactions of the protection itself, such as rejecting a message.
- The **backend** decides about everything else, with data from many vehicles and with people.

The architect plans the way back as well. Detection without an update process only produces a list of problems.

#### 2. In the Reference Package

IdsM is a public AUTOSAR module name. It belongs to
[`NeoSecServices`](../../../18_Package-Atlas/17_AUTOSAR-Libraries/README.md), cluster 17 AUTOSAR Libraries. In the
AUTOSAR model its neighbours are the sensors above and beside it, PduR for reports and Dem for local storage.

This note does not say which events a particular build observes, filters or reports, or how it is protected.

#### 3. Worked Example

**Two limits for one event.** The event is "check of a message failed". All numbers are invented. A healthy vehicle
shows about 3 such events per day, never more than 2 in one minute.

| Situation | Events | Rule A: at least 5 in one minute | Rule B: at least 20 in one day |
|---|---|---|---|
| Healthy | 3 per day | silent | silent |
| Fast attack | 30 per minute for 4 minutes, 120 in total | **reports** in the first minute | **reports** in the first minute |
| Slow attack | 1 every 10 minutes, 144 per day | silent | **reports** after 20 events |

The slow attack stays under rule A for ever. Rule B finds it, but only at the 20th event, about 190 minutes after
the first. Rule B alone is not enough either. A single burst of 10 events in one minute stays below its limit of 20, and only
rule A reports it. A short window sees haste and a long window sees patience, so the two complement each other.

**The view of the fleet.** 200,000 vehicles are on the road. The detector is good: only 0.1 % of the healthy vehicles
send a false report on a given day. On this day, 4 vehicles are really attacked and all 4 report.

- False reports: 200,000 × 0.001 = **200**.
- Real reports: **4**.
- Share of real ones: 4 / 204 ≈ **2 %**.

49 of 50 reports are false although the detector is right in 99.9 % of the healthy cases. The reason is that real
attacks are rare. This is the *base rate* effect. The backend improves the result by comparing. The 200 false reports are
spread over many regions and causes. If the 4 real ones have the same event, the same software release and the
same hour, they stand out.

#### 4. Elsewhere

IT networks use the same model with a central log system and a security operations centre. A gateway can also watch
the traffic of all buses, without a change in the other ECUs. It sees messages, but not a failed login inside an
ECU. AUTOSAR Classic has a firewall module since R23-11. It filters network traffic by rules, so it blocks and does not only
report.

**Related**
- [03 · Crypto services](03_crypto_services.md): failed checks as a source of events
- [07 · Software update](07_software_update.md): the reaction
- [Fault management](../../09_Fault-Management/README.md): faults instead of attacks
- [Crypto stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
