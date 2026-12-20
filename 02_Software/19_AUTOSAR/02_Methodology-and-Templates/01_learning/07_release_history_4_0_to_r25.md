---
id: ar-methodology-and-templates-n-07-release-history-4-0-to-r25
title: Release history from 4.0 to R25-11
kind: concept
packages: [NeoConf, NeoCanStack]
sources:
  spec:
    - { release: R4.1.3, document: TR_ReleaseOverviewAndRevHistory, section: "4" }
    - { release: R4.2.2, document: TR_ReleaseOverviewAndRevHistory, section: "3.1.1" }
    - { release: R4.3.0, document: TR_ClassicPlatformReleaseOverview, section: "3.1.1.1" }
    - { release: R4.4.0, document: TR_ClassicPlatformReleaseOverview, section: "3.1.1.1" }
    - { release: R19-11, document: TR_ClassicPlatformReleaseOverview, section: "1.2.3, 1.3.1, 1.3.2, 1.3.3, 1.3.4, 1.3.5, 1.3.6, 2.1.1.1" }
    - { release: R20-11, document: TR_ClassicPlatformReleaseOverview, section: "1.4.5, 2.1.1.1" }
    - { release: R21-11, document: TR_ClassicPlatformReleaseOverview, section: "2.1.1.1" }
    - { release: R22-11, document: TR_ClassicPlatformReleaseOverview, section: "2.1.1.1" }
    - { release: R23-11, document: TR_ReleaseOverview, section: "2.1.1" }
    - { release: R24-11, document: TR_ReleaseOverview, section: "2.1.1" }
    - { release: R25-11, document: TR_ReleaseOverview, section: "1.4.1, 1.4.4, 1.4.5, 2.1.1" }
    - { release: R19-11, document: TPS_XMLSchemaProductionRules, section: "3.10" }
  code:
    - { package: NeoCanStack, path: "NeoCanStack/CanIf/CanIf_BSWMD.arxml" }
    - { package: NeoConf, path: "NeoConf/__CONFIG/config_ecu_extr.arxml" }
status: reviewed
---

# Cornell Notes

## Topic: Release history from 4.0 to R25-11

### Cue Column
- How are AUTOSAR releases numbered before and after 2019, and what is the "internal release number"?
- Which life-cycle phases does a major release go through?
- Which headline concepts did 4.0, 4.1, 4.2, 4.3 and 4.4 bring?
- What changed in how the standard is packaged from R19-11 on?
- How do you tell which release an ARXML file or a BSW module is based on?
- Why can files of R4.0.2 and R22-11 be read by one tool?

### Notes Section

#### 1. Essence

```mermaid
gantt
    title Classic Platform releases in the local library
    dateFormat YYYY-MM-DD
    axisFormat %Y
    section 4.x numbering
    R4.0.1 to R4.0.3 :a1, 2009-12-18, 2011-12-22
    R4.1.1 to R4.1.3 :a2, 2013-03-15, 2014-03-31
    R4.2.1, R4.2.2 :a3, 2014-10-31, 2015-07-31
    R4.3.0, R4.3.1 :a4, 2016-11-30, 2017-12-08
    R4.4.0 :milestone, a5, 2018-10-31, 0d
    section Ryy-mm numbering
    R19-11 = 4.5.0 :milestone, b1, 2019-11-28, 0d
    R20-11 = 4.6.0 :milestone, b2, 2020-11-30, 0d
    R21-11 = 4.7.0 :milestone, b3, 2021-11-25, 0d
    R22-11 = 4.8.0 :milestone, b4, 2022-11-24, 0d
    R23-11 = 4.9.0 :milestone, b5, 2023-11-23, 0d
    R24-11 = 4.10.0 :milestone, b6, 2024-11-27, 0d
    R25-11 = 4.11.0 :milestone, b7, 2025-11-27, 0d
```
*Until 2018 a release line had several revisions; since R19-11 there is one release per year, each a minor release of the same internal 4.x line.*

The R4.0 dates come from the 4.0 overview, whose file name does not follow the usual
pattern: `AUTOSAR_Release4.0_Overview_RevHistory.pdf` in the R4.0.3 folder, sections 4 and 5.1.

**Two numbering schemes.** Up to 4.4.0 the Classic Platform used `R<major>.<minor>.<revision>`
— 4.2.1, 4.2.2. From November 2019 the platforms are released together as `Ryy-mm`,
year and month: R19-11 (Release Overview R19-11 1.3.1). The old three-digit number lives
on as the **internal release number**, which BSW modules still publish in their version
macros: R19-11 is 4.5.0, R20-11 4.6.0 and so on up to R25-11 = 4.11.0 (R19-11 1.3.2,
1.3.5; R25-11 1.4.5). Every one of these is a *minor* release: valid parts may only change
backward-compatibly, draft parts may still change freely. A *major* release may break
compatibility; a *revision* only fixes bugs (R19-11 1.3.2).

```mermaid
stateDiagram-v2
    [*] --> Development
    Development --> Evolution: initial release, e.g. 4.0.1
    Evolution --> Evolution: minor releases and revisions
    Evolution --> Maintenance: no new content
    Maintenance --> IssueNotice: no more revisions
    IssueNotice --> [*]
```
*The life cycle of a major release (R19-11 1.3.3): the whole 4.x line, including every Ryy-mm release so far, is still in Evolution.*

Specification items carry a life-cycle state too: `{Valid}` by default, `{Draft}` for
experimental content without compatibility promise, `{Obsolete}` for content that may be
removed (1.3.4).

**One schema namespace.** All 4.x and Ryy-mm schemas share the namespace
`http://autosar.org/schema/r4.0` (TPS_XMLSchemaProductionRules 3.10). Only the schema
*file* changes: release-named (`AUTOSAR_4-0-1.xsd` … `AUTOSAR_4-3-0.xsd`, checked in each
release's `AUTOSAR_MMOD_XMLSchema.zip`), then numbered. The Release Overviews list the
numbered ones; several belong to Adaptive or Foundation releases in between:

| Schema | Classic release | Notes |
|---|---|---|
| `AUTOSAR_00042`, `00043` | R4.3.0 line | published with Adaptive R17-03 / R17-10 |
| `AUTOSAR_00044`, `00045` | R4.3.1 line | 00044 is in the local R4.3.1 schema zip |
| `AUTOSAR_00046`, `00047` | R4.4.0 line | 00047 came with Adaptive R19-03 |
| `AUTOSAR_00048` … `00054` | R19-11 … R25-11 | one per yearly release |

That shared namespace is why one tool can read a 4.0.2 file next to an R22-11 file — as
long as it knows both schema variants.

**What each release brought** (headline concepts from the Release Overviews; one line
each, many more exist):

| Release | Date | Highlights |
|---|---|---|
| 4.0 | 2009-12, 2011-04, 2011-12 (revisions 1–3) | Memory partitioning, timing and program-flow supervision, E2E protection, multicore, debugging and log/trace; variant handling, timing model and harmonised ECUC parameter definitions in Methodology and Templates |
| 4.1 | 2013-03 to 2014-03 | Complex-driver concept completed, partial networking on Ethernet, J1939, pretended networking, rapid prototyping; *abstract system description*; new SWS BSW General; ECUC scope "local"/"ECU" |
| 4.2 | 2014-10, 2015-07 | CAN FD, decentralised configuration (the diagnostic extract becomes part of the system description), large-data COM, global time sync, SecOC, sender-receiver serialisation (transformers), post-build loadable and selectable configuration |
| 4.3 | 2016-11, 2017-12 | New crypto interface, V2X, SOME/IP transport protocol, hardware tests at startup and shutdown |
| 4.4 | 2018-10 | ARTI run-time interface, RTE implementation plug-ins, bus mirroring, TLS, MCAL multicore distribution, logical execution time, model query language |
| R19-11 | 2019-11 | IPsec, signal-to-service translation, BSW multicore distribution, FOTA, NV data enhancements |
| R20-11 | 2020-11 | 10BASE-T1S, *Classic Platform flexibility* (software clusters), IDS manager, vehicle network state management |
| R21-11 | 2021-11 | Memory stack rework, service discovery harmonisation, PNC rework, E2E for fields |
| R22-11 | 2022-11 | MACsec, CAN XL, secure time sync, DDS on CP, TSN |
| R23-11 | 2023-11 | Charging interface, CP firewall, secure SOME/IP ACL, time validation |
| R24-11 | 2024-11 | I2C driver, DDS protocols, TSN continued |
| R25-11 | 2025-11 | Vehicle data protocol, revised MACsec, COM handler, time sync over CAN protocol |

**Packaging changes** visible in the folders:

- R4.0 to R4.3.0 ship as `01_Standard` and `02_Auxiliary`; from R4.3.1 one folder per
  cluster (`BSWGeneral`, `Communication`, `MethodologyAndTemplates`, …).
- From R19-11 the release overview explains three standards — Classic (CP), Adaptive
  (AP) and Foundation (FO) — released together (1.2.3); application-domain folders such
  as `Powertrain` and `Chassis` present in R4.4.0 are gone in R19-11.
- From R20-11 the CP folders hold no meta-model or schema zip any more (they belong to the
  shared Foundation, to verify); a `Security` cluster appears.
- From R23-11 the file names carry the platform: `AUTOSAR_CP_TR_Methodology.pdf` (only a
  shared feature list in `General` keeps the old form).
- PDF counts per release folder stay between 169 (R4.0.3) and 226 (R24-11).

> [!NOTE]
> Folders without a revision digit (`R4.0`, `R4.1`, `R4.2`, `R4.3`, `R4.4`) hold the same
> release overview as the latest revision (identical checksums for 4.0.3, 4.1.3, 4.2.2,
> 4.3.1 and 4.4.0): treat them as copies.

#### 2. In the Reference Package
The package is a snapshot of this history. Its ARXML names 19 schema files from
`AUTOSAR_4-0-1.xsd` to `AUTOSAR_00052.xsd` (R23-11); the largest group is 4.2.2 (561
files), followed by 00047 and 00048 (R4.4.0 line and R19-11). The BSW implementations
declare their base release too: of 80, 50 say 4.2.2, 12 say 4.5.0 (R19-11), the rest
other 4.x releases or none (see [note 05](05_bsw_module_description_template.md)). Most modules, however, publish
4.5 in their version macros — see
[version checks](../../05_BSW-General/01_learning/07_version_checks.md). Specification
citations in this repository therefore default to R19-11 with 4.2.2 as fallback.

#### 4. Elsewhere

| Standard | Numbering | Cadence | Compatibility signal |
|---|---|---|---|
| AUTOSAR Classic | 4.x.y, then Ryy-mm (internal 4.x) | Yearly since 2019 | Minor release, `{Draft}` / `{Obsolete}` markers |
| AUTOSAR Adaptive | R17-03 … Ryy-mm | Yearly (twice a year at first) | Same Ryy-mm scheme since R19-11 |
| ASAM standards (A2L, XCP) | Version 1.7, 1.8 … | Irregular | Major/minor in the version |
| Linux kernel | 6.x | About every 9–10 weeks | Stable user-space ABI as a rule |

**Related**
- [02 ARXML and the meta-model](02_arxml_and_meta_model.md) · [05 BSW module description template](05_bsw_module_description_template.md)
- Background: [Why AUTOSAR](../../01_Layered-Architecture/01_learning/01_why_autosar.md) ·
  [Classic vs Adaptive](../../01_Layered-Architecture/01_learning/04_classic_vs_adaptive.md)
- Specific: [Component list and versions](../../../../05_Advanced-Topics/03_ECU-Software-Architecture/02_Workspace-and-Build-Pipeline/01_learning/06_component_list_and_versions.md)

### Summary Section
<!-- Written by me, from memory, after practising. -->
