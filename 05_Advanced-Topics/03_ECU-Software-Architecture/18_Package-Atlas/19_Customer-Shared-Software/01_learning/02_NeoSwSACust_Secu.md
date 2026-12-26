---
id: atlas-customer-shared-software-n-02-neoswsacust-secu
title: "NeoSwSACust_Secu — the security part of the shared software"
kind: package
packages: [NeoSwSACust_Secu, NeoSwSACust, NeoConf]
sources:
  code:
    - { package: NeoSwSACust_Secu, path: "NeoSwSACust_Secu" }
    - { package: NeoConf, path: "NeoConf/NeoSwSACust_Secu" }
status: reviewed
---

# Cornell Notes

## Topic: NeoSwSACust_Secu — the security part of the shared software

### Cue Column
- Why is this part separate from the other adapters?
- Who integrates it, and who owns the functions behind it?
- What do I do when I need more details?

### Notes Section

#### 1. Essence
Security functions protect an ECU against unwanted changes and false messages. Both the vehicle manufacturer and the ECU supplier have a part in
them, because the vehicle and the ECU must fit together. General topics:
[Embedded security](../../../../../02_Software/15_Embedded-Security/README.md) and
[Crypto stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md).

#### 2. In the Reference Package

##### Purpose
`NeoSwSACust_Secu` is the security part of the customer-shared software on the side of the supplier. The supplier of the ECU integrates it. This page names
the role and the owner only. What the functions do, how they are configured and how they are tested is not part of these notes.

##### Position
Cluster *Customer Shared Software*, layer: customer. Its neighbour [NeoSwSACust](01_NeoSwSACust.md) holds the adapters for the application.

```mermaid
flowchart LR
    C["Customer:<br/>requirements"] --> S["NeoSwSACust_Secu:<br/>integrated by the supplier"]
    P["NeoConf:<br/>project part"] --> S
    S --> E["Software of<br/>the ECU"]
    classDef app fill:#cfe8ff,color:#152f43
    classDef lib fill:#fff3b0,color:#3d3510
    classDef os fill:#e0e0e0,color:#222222
    classDef svc fill:#e6d9ff,color:#302448
    classDef drv fill:#ffd6d6,color:#512321
    class C lib
    class S,P os
    class E app
```
*The customer says what is needed. The supplier integrates it, and the project part lies in `NeoConf` as for every package.*

##### Folder tree
A few module folders, one for each connection. The names are left out here, because they would describe the functions.

##### Files by role
The kinds of files are the usual ones: C code with headers, and descriptions in XML and ARXML. The page on
[description formats](../../../04_Description-Formats/README.md) explains them.

##### Configuration and generated output
The project part is in `NeoConf/NeoSwSACust_Secu`, in a folder with the same name as the package. The normal
[configuration process](../../../03_Configuration-Process/README.md) reads it. The content is not described.

##### Interfaces in and out
The package connects parts of the customer with the software of the supplier. Which interfaces these are is project information.

##### Scheduling
Not described.

##### AUTOSAR mapping
The standard modules for this area are explained in the general topic
[Crypto stack](../../../../../02_Software/19_AUTOSAR/14_Crypto-Stack/README.md). Whether and how this package uses them is not described.

##### Related topics
- The common mechanism: [README of this cluster](../README.md)
- [Security in the basic software](../../../11_Basic-Software/README.md): structure of the supplier's own modules
- [NeoSwSACust](01_NeoSwSACust.md): the adapters for the application

**Who answers which question?** This is general practice, not a fact about the package.

| Question | Ask |
|---|---|
| What must the function do? | The customer, through the contact person of the project |
| Is it integrated and built correctly? | The integrator at the supplier |
| May I change a file here? | The security expert of the project, before you change anything |
| Where do I report a weak point? | The security process of the company, never a public ticket or note |

**Why a separate package helps**

1. The access rights can be stricter than for the other adapters.
2. A review has a clear border: every change in this package gets a security review.
3. A new delivery of the other functions does not touch it.

These are general reasons for such a split. The package itself does not state them.

#### 4. Elsewhere
No product is named here, because no public source was checked for this page.

### Summary Section
<!-- Written by me, from memory, after practising. -->
