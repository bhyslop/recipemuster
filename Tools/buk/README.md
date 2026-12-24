# Bash Utility Kit (BUK)

A portable bash infrastructure for building maintainable command-line tools, with configuration management, dispatch routing and validation.

## Overview

BUK provides a three-layer architecture for bash-based CLI tools:

1. **BUK Core** (`Tools/buk/*.sh`): portable utilities with no project-specific knowledge.
2. **BURC** (`mymm_moorings/burc.env`): project-level configuration defining repository structure.
3. **BURS** (`../station-files/burs.env`): developer and machine-level configuration, never committed.

This separation lets one BUK serve any repository, configured through the assignment files of its [Config Regimes](GLOSSARY.md#bu.config-regime) rather than code modification.

## Core Concepts

### The Door Road

A Tabtarget reaches its workbench by a road of three files: it names the workbench, the trampoline `tt/z-coachman.sh` resolves the name, and the shared script `Tools/buk/bul0/bul_turnpike.sh` validates the [Config Regimes](GLOSSARY.md#bu.config-regime) and hands the workbench to dispatch.

**The configuration word**: a Tabtarget names its workbench by the workbench's path relative to the tools directory [BURC\_TOOLS\_DIR](GLOSSARY.md#bu.burc-tools-dir) names, the first word of its configuration line.

**Examples**:

- `buk/buw0/buw0_workbench.sh`: the BUK workbench.
- `myk/myw_workbench.sh`: a consumer's workbench (`myw` is a naming specimen throughout this file, standing for your own prefix).
- `../myv/myw_workbench.sh`: a workbench standing outside the tools directory, named by a path that climbs out of it, the interim form until it moves beneath that directory.

**Creation**: the `buw-tt-c*` doors write the configuration line of a Tabtarget from the workbench path they are handed.

### Workbenches

Dispatch runs one coordinator script for every Tabtarget, its [formulary](GLOSSARY.md#bu.formulary), and the [workbench](GLOSSARY.md#bu.workbench) is the kind that routes a kit's commands.

**Examples**:

- `Tools/buk/buw0/buw0_workbench.sh`: the BUK workbench, which manages BUK itself.
- `Tools/myk/myw_workbench.sh`: a consumer's workbench (naming specimen).

`Tools/buk/buw0/buw0_workbench.sh` is the whole pattern in under eighty lines, and the rules it follows are stated in Module Contract below.

**Key Characteristics**:

- Routes by zipper lookup, never by a hand-written `case`.
- Kindles BUK's dispatch and zipper modules, then its own zipper.
- Delegates every command to an executable CLI module.
- Crash-fast error handling (`set -euo pipefail`).

### Testbenches

A [testbench](GLOSSARY.md#bu.testbench) is the other kind of [formulary](GLOSSARY.md#bu.formulary), routing a kit's tests as a [workbench](GLOSSARY.md#bu.workbench) routes its commands.

**Two-Layer Dispatch**:

```
tt/myt-s.Scenario.sh → Trampoline → Gate → BUD → myt_testbench.sh
                                                       │
                                                       ▼ invokes
                                             tt/myw-p.Provision.sh → Trampoline → Gate → BUD → myw_workbench.sh
                                                       │                                    ▲
                                                       ▼ assesses                           │
                                                  [pass/fail]                          environment
                                                                                          gate
```

The names in the diagram are naming specimens.

### Zipper

A zipper is a module obeying the Module Contract below whose kindle enrolls each colophon with its implementing module and command, citing the colophon by the constant its toolkit declares for it.
Testbenches use those constants instead of hardcoded colophon strings.

**Naming Pattern**: `{prefix}z_zipper.sh`, in the `Tools/{toolkit}/` subdirectory.

**Examples**:

- `Tools/buk/buz0/buz_zipper.sh`: the base registry every zipper enrolls into.
- `Tools/buk/buw0/buwz_zipper.sh`: the BUK workbench zipper, a complete zipper to copy.

**Key Functions**:

- `buz_enroll colophon module command channel description` enrolls one colophon; all five arguments are required, and a channel outside the four values the contract below names is refused.
- `buz_exec_lookup colophon base_dir [args...]` is the workbench's dispatch: it execs `base_dir/module command`, with the folio in `BUZ_FOLIO`.

**Design Rationale**:

- Symbolic constants eliminate hardcoded colophon strings in tests.
- Parallel arrays keep one row per enrolled colophon.
- Each toolkit's zipper owns its colophon registry.

### TabTargets

#### The TabTarget Pattern

A TabTarget is a design pattern for CLI discoverability that trades argument flexibility for command visibility.
The key insight: `ls tt/` shows all available commands, and `tt/prefix-<TAB>` narrows to a category.

**Essential characteristics**, independent of any implementation:

- Shell scripts in a dedicated directory, conventionally `tt/`.
- The filename encodes the command's identity and its embedded parameters.
- Tokens are parsed by a configurable delimiter, typically `.`.
- The script delegates immediately to a dispatch mechanism.
- It contains no business logic, being purely a routing layer.

BUK implements the pattern as bash dispatch, and the rest of this section describes that implementation.

#### BUK TabTarget Implementation

In BUK, TabTargets are lightweight shell scripts in the `tt/` directory that delegate to workbenches through the trampoline and the shared script.

**Naming Pattern**: `{colophon}.{frontispiece}[.{imprint}...].sh`

**Location**: the `tt/` directory at the project root, configurable through [BURC\_TABTARGET\_DIR](GLOSSARY.md#bu.burc-tabtarget-dir).

**Token Delimiter**: configurable through [BURC\_TABTARGET\_DELIMITER](GLOSSARY.md#bu.burc-tabtarget-delimiter), typically `.`.

#### TabTarget Anatomy

TabTarget filenames encode structured information in publishing terminology:

- The [colophon](GLOSSARY.md#bu.colophon), which routes the command.
- The [frontispiece](GLOSSARY.md#bu.frontispiece), which a human reads.
- The [imprint](GLOSSARY.md#bu.imprint), where one stands, which picks the target.

**Simple example** (no imprint):

```
buw-tt-rc.RollCall.sh
├── Colophon: buw-tt-rc      (workbench routes on this)
├── Frontispiece: RollCall    (human reads this)
└── Extension: sh
```

**Parameterized example** (with imprint):

```
rbw-cr.Rack.tadmor.sh
├── Colophon: rbw-cr         (workbench routes on this)
├── Frontispiece: Rack        (human reads this)
├── Imprint: tadmor          (passed to implementation)
└── Extension: sh
```

Multiple tabtargets can share the same colophon and frontispiece but differ by imprint:

```
rbw-cC.Charge.tadmor.sh    → same command, different targets
rbw-cC.Charge.srjcl.sh
rbw-cC.Charge.pluml.sh
```

**Examples**:

- `tt/buw-tt-rc.RollCall.sh`: call the roll of the doors standing (no imprint).
- `tt/buw-rcv.ValidateConfigRegime.sh`: validate BURC, the project's [Config Regime](GLOSSARY.md#bu.config-regime) (no imprint).
- `tt/rbw-cr.Rack.tadmor.sh`: rack a bottle on tadmor (with imprint).

**Creation**: the `buw-tt-c*` doors create tabtargets:

- `buw-tt-cbl`: batch, keeping a Station Log, the default.
- `buw-tt-cbn`: batch, keeping no Station Log, for secret-handling operations and for a door that runs before a station file stands.
- `buw-tt-cbo`: batch, for a door whose command writes its own record.
- `buw-tt-cil`: interactive, keeping a Station Log, for shells.
- `buw-tt-cin`: interactive, keeping no Station Log, for secret entry.

These doors write every tabtarget a repository stands, a kit's and your own alike.
A kit's door carries nothing of the repository it stands in, so the door they write is the door the kit ships, flags and all.

**Which form a door takes is a fact of the door, never of the roster.** A zipper enrolls how a door is routed, its module, its command and its channel, and not how its dispatch keeps a record, so neither the roll call nor any listing drawn from the zipper can say it.
The kit that ships a door names each of its doors that takes a form other than the default, in its own README.
BUK's own are the six doors validating and rendering its [Config Regimes](GLOSSARY.md#bu.config-regime), `buw-rcv`, `buw-rcr`, `buw-rsv`, `buw-rsr`, `buw-rev` and `buw-rer`, which keep no Station Log because they run before a station file stands.
A door minted in the default form where its kit names another form still runs; it is only recorded where its kit asked otherwise.

**Token Parsing**: dispatch splits the filename into tokens on [BURC\_TABTARGET\_DELIMITER](GLOSSARY.md#bu.burc-tabtarget-delimiter):

| Filename | Colophon | Frontispiece | Imprint(s) |
| --- | --- | --- | --- |
| `buw-tt-rc.RollCall.sh` | `buw-tt-rc` | `RollCall` | none |
| `rbw-cr.Rack.tadmor.sh` | `rbw-cr` | `Rack` | `tadmor` |

The first token, the colophon, is what the workbench routes on.

**Key Benefits**:

1. **Tab completion**: type `tt/buw-` then press TAB to see all BUK commands.
2. **Self-documenting**: the frontispiece describes what the command does.
3. **Discoverability**: `ls tt/` shows all available commands.
4. **Parameterization**: imprints encode target-specific variants.
5. **Lightweight**: no logic in tabtargets, just delegation.

**Design Rationale**:

- Colophons route through the workbench to implementations.
- Frontispieces serve as inline documentation for humans.
- Imprints allow the same command to target different instances.
- Delegating through the shared script ensures validation happens on every invocation.

### Config Regimes

A Config Regime is a structured configuration system consisting of:

- An [assignment](GLOSSARY.md#bu.assignment): a shell-sourceable file (`.env`) holding the actual values.
- A config regime module: a script whose kindle enrolls every variable's type, constraints and one-line purpose, the delivered home of the config regime's own documentation, and which validates and renders them.

Each [Config Regime](GLOSSARY.md#bu.config-regime) has a unique uppercase prefix (`BURC_`, `BURS_`, `RBRN_`, `RBRR_`) that keeps its variables from colliding with another's.

A config regime module performs three operations:

- [Regime Kindle](GLOSSARY.md#bu.regime-kindle), which every other operation stands behind.
- [Regime Validate](GLOSSARY.md#bu.regime-validate), which refuses a wrong value.
- [Regime Render](GLOSSARY.md#bu.regime-render), which shows an operator the values in force.

**File Naming Pattern**:

- **Assignment**: `{regime}.env`, concise because it is frequently sourced.
- **Support files**: `{regime}_{full_word}.{ext}`, readable and self-documenting.

| Config Regime | Assignment | Config Regime Module |
| --- | --- | --- |
| BURC | `mymm_moorings/burc.env` | `Tools/buk/bur0/burc_regime.sh` |
| BURS | `../station-files/burs.env` | `Tools/buk/bur0/burs_regime.sh` |

**Type System**: `Tools/buk/buv0/buv_validation.sh` enrolls each variable under a type, and validates it against that type and its constraints.

- **Scalar types**: `string`, `secret`, `xname`, `gname`, `fqin`, `bool`, `enum`, `decimal`, `odref`, `ipv4`, `port`.
- **List types**: `list_string`, `list_ipv4`, `list_gname`, `list_cidr`, `list_domain`.

**Why Config Regimes?**

1. **Separation of concerns**: code is portable, and configuration adapts it.
2. **Type safety**: validation catches errors early.
3. **Documentation**: each variable's purpose is enrolled beside its type.
4. **Tooling**: generic validators and renderers reduce boilerplate.
5. **Scalability**: multiple [Config Regimes](GLOSSARY.md#bu.config-regime) coexist without conflicts.

## Architecture

```
Project Root/
├── mymm_moorings/                     # Moorings: the project's bootstrap config (name is yours; naming specimen)
│   └── burc.env                       # BURC assignment (project structure config)
│
├── tt/                                # TabTargets (tab-completion-friendly commands)
│   ├── z-coachman.sh                  # The trampoline every tabtarget execs into
│   ├── buw-tt-rc.RollCall.sh          # Call the roll of the doors standing
│   ├── buw-rcv.ValidateConfigRegime.sh # Validate BURC
│   └── myw-p.Provision.sh             # your command (naming specimen)
│
├── Tools/                             # BURC_TOOLS_DIR: installed kits and your own toolkits
│   ├── buk/                           # BUK core utilities (installed from a parcel)
│   │   ├── bul0/bul_turnpike.sh       # The shared script the trampoline execs
│   │   ├── bul0/bul_trampoline.sh     # The trampoline's template, copied to tt/z-coachman.sh
│   │   ├── bud0/bud_dispatch.sh       # Dispatch system
│   │   ├── buc0/buc_command.sh        # Command utilities
│   │   ├── buv0/buv_validation.sh     # Validation (type system)
│   │   ├── buw0/buw0_workbench.sh     # BUK workbench
│   │   ├── buw0/buwz_zipper.sh        # BUK workbench zipper
│   │   ├── bur0/burc_regime.sh        # BURC config regime module
│   │   ├── bur0/burs_regime.sh        # BURS config regime module
│   │   ├── bur0/burs_template.sh      # BURS field list and defaults
│   │   └── README.md                  # This file
│   │
│   └── myk/                           # your toolkit (naming specimen)
│       ├── myw_workbench.sh
│       ├── myz_zipper.sh
│       └── myp_cli.sh
│
├── .vvm/                              # Identity record naming the parcel installed here
│
└── ../station-files/                  # Developer machine configs (NOT in git; a sibling of the root)
    └── burs.env                       # BURS assignment (station config)
```

Which step creates each directory:

| Directory | Created by |
| --- | --- |
| `mymm_moorings/` | you, by hand, before the install |
| `tt/` | you, by hand, before the install; `z-coachman.sh` in it is yours to write, and the `buw-tt-c*` doors write every tabtarget in it, a kit's and your own |
| `Tools/` | you, by hand, before the install; the install writes into it and refuses where it does not stand |
| `Tools/buk/` | the parcel install |
| `.vvm/` | the parcel install |
| `Tools/myk/` | you: your own workbench, zipper and CLI modules, written against the Module Contract below |
| `../station-files/` | you, or a station door the starter kit templates (see Installation below); outside the repository |

**Execution Flow**:

1. You invoke a tabtarget: `tt/buw-tt-rc.RollCall.sh`.
2. The tabtarget says its configuration on one line, naming its workbench first, `buk/buw0/buw0_workbench.sh`, and execs the trampoline, `tt/z-coachman.sh`, with its own basename ahead of it.
3. The trampoline changes to the repository root, reads [BURC\_TOOLS\_DIR](GLOSSARY.md#bu.burc-tools-dir) from `mymm_moorings/burc.env`, and execs the shared script `Tools/buk/bul0/bul_turnpike.sh` with the workbench path joined onto the tools directory, `Tools/buk/buw0/buw0_workbench.sh`, ahead of the configuration, the [BURD\_SEAT](GLOSSARY.md#bu.burd-seat) and the moorings directory, exporting nothing.
4. The shared script loads and enforces BURC and BURS, the station file's absence stopping it with the setup it needs, and execs dispatch with the workbench as coordinator.
5. Dispatch parses the colophon, frontispiece and imprints from the filename, creates the temporary and output directories, sets up the Station Log, and runs `buw0_workbench.sh` with the colophon as its command.
6. The workbench kindles its zipper, and `buz_exec_lookup` execs the CLI module enrolled for `buw-tt-rc`.
7. Dispatch writes the transcript and propagates the exit status.

The trampoline is the only file that knows the moorings directory's name.
The kit reads [BURD\_CONFIG\_DIR](GLOSSARY.md#bu.burd-config-dir) rather than any fixed name, which is what lets one BUK serve every repository; so the trampoline is yours to write, and no door generates it.

## Installation

BUK arrives from a parcel: the parcel's install door writes it under the tools directory of a repository that already stands, and commits nothing.
The ordered road that stands such a repository up, with a ready template for every file placed by hand but the trampoline, the bootstrap seed among them, is the parcel starter kit's.
That kit stands beside this one in the parcel it arrived in; read its README before your first install.

What follows is the contract BUK places on a repository, each requirement stated once here and in full where the pointer leads.

- **A config regime file**, `burc.env`, in a moorings directory of your naming at the repository root. It declares exactly the twelve variables `Tools/buk/bur0/burc_regime.sh` enrolls, and its validator refuses fewer or more; the install door reads three of them, [BURC\_PROJECT\_ROOT](GLOSSARY.md#bu.burc-project-root), [BURC\_TOOLS\_DIR](GLOSSARY.md#bu.burc-tools-dir) and [BURC\_MANAGED\_KITS](GLOSSARY.md#bu.burc-managed-kits). See Config Regimes above.
- **The trampoline**, `tt/z-coachman.sh`, which is yours to write and no door generates. Copy it from this kit's template, `Tools/buk/bul0/bul_trampoline.sh`, which stands under `kits/buk/` in the parcel before the install has laid it, and fill the template's one substitution. It holds the moorings directory's name, the one place the kit learns it, changes to the repository root, and reads [BURC\_TOOLS\_DIR](GLOSSARY.md#bu.burc-tools-dir) from the `burc.env` there to exec the shared script with the workbench a tabtarget names, handing it the moorings directory by argument and exporting nothing. See The Door Road and Architecture above.
- **Tabtargets**, one per door you use. The creation doors write every one, a kit's and your own alike, and only the first tabtarget is placed by hand, in exactly the shape those doors emit. See TabTargets above.
- **The doors you use, and no more.** A workbench routes whatever tabtargets stand and sweeps nothing at dispatch, so a partial roster is a smaller installation rather than a broken one. The roll call, `tt/buw-tt-rc.RollCall.sh`, reads every zipper the kits your `burc.env` declares carry. It lists each enrolled door not yet standing, with what it does and how it takes its folio, and names in red each standing door whose colophon no installed kit enrolls, the trace a kit edition leaves when it drops or renames a door. Stand the doors you want with the creation doors. Remove a door the roll call names, or install the kit edition that enrolls it. The source tree proves its own roster complete by test. See Zipper above.
- **The substrate's suite, only where the kennel kit is installed.** BUK holds no Rust, and its self-test crate and suite collar ship with the kennel kit, never with BUK. Where the kennel kit is installed, its own README says how to wean that suite.
- **A station file**, per machine and never committed, at the path [BURC\_STATION\_FILE](GLOSSARY.md#bu.burc-station-file) names from the repository root. Its fields and defaults stand in `Tools/buk/bur0/burs_template.sh`, and every door run before it exists stops and prints the fields it needs. See Config Regimes above.

Your own workbench's tabtargets are then made with the `buw-tt-c*` doors naming its path beneath the tools directory, `myk/myw_workbench.sh`.

## Components

### Module Prefix Registry

BUK modules use `bu{x}_` prefixes, where `{x}` identifies the module.

| Prefix | Purpose |
| --- | --- |
| `bubc_` | Bootstrap constants |
| `bubg_` | Generated constants: the surface forms of the words BUK governs |
| `buc_` | Command utilities, output formatting |
| `bud_` | Dispatch: environment setup, invokes the workbench |
| `bue_` | Exergue: stamps a build with the source position it was struck from |
| `buf_` | Fact-file primitives |
| `bug_` | Git utilities |
| `buh_` | Handbook: always-visible user interaction |
| `bul_` | The shared script the trampoline execs, and the trampoline's template |
| `bupe_` | Parcel emplacement into a station that can dispatch |
| `bupr_` | Shared rendering for config regime CLI modules |
| `buq_` | Tabtarget structural qualification |
| `burc_` | Project-level config regime |
| `burd_` | Dispatch runtime config regime |
| `bure_` | Environment config regime: ambient overrides |
| `burs_` | Station-level config regime |
| `buur_` | Roll call: the installed kits' enrollments against the doors standing |
| `buut_` | TabTarget creation |
| `buv_` | Type system, validation |
| `buw0_` | BUK self-management workbench |
| `buwz_` | BUK workbench zipper |
| `bux_` | Dispatch test fixtures |
| `buym_` | Yelp: formatted string capture |
| `buz_` | Colophon registry through parallel arrays |

### BURD: Dispatch Runtime

**File**: `Tools/buk/bud0/bud_dispatch.sh`

[BURD Regime](GLOSSARY.md#bu.burd-regime) is what dispatch knows of the one run it is making, assembled afresh each time and handed to everything beneath it.

**Key Responsibilities**:

- Parse the tabtarget filename into tokens.
- Set up the environment: temporary directories, output directories, the Station Log.
- Source BURS, the station configuration.
- Resolve the color policy.
- Write the dispatch file once, in the temporary directory and copied into the output directory, before the workbench starts.
- Invoke the workbench with its context: the pointer to the dispatch file and the kit directory.
- Capture and propagate the exit status.
- Write the execution transcript.

Dispatch writes the variables below to its dispatch file, which the command module sources for the workbench and every command it runs, and exports them beside it.

#### Invocation Identity

Which run this is, and where it was reached from:

- When, and over what source: [BURD\_NOW\_STAMP](GLOSSARY.md#bu.burd-now-stamp) and [BURD\_GIT\_CONTEXT](GLOSSARY.md#bu.burd-git-context).
- From where: [BURD\_CONFIG\_DIR](GLOSSARY.md#bu.burd-config-dir) and [BURD\_SEAT](GLOSSARY.md#bu.burd-seat).
- The file that carries all of it: [BURD\_BURD\_FILE](GLOSSARY.md#bu.burd-burd-file).

#### Token Explosion

The tabtarget's filename is split on [BURC\_TABTARGET\_DELIMITER](GLOSSARY.md#bu.burc-tabtarget-delimiter).
For `rbw-cr.Rack.tadmor.sh`, the first three tokens are `rbw-cr`, `Rack` and `tadmor`.
The first is the command the workbench is handed, and the third is the one token that crosses into [BURD Regime](GLOSSARY.md#bu.burd-regime).

That token is [BURD\_TOKEN\_3](GLOSSARY.md#bu.burd-token-3), and the filename whole is [BURD\_TARGET](GLOSSARY.md#bu.burd-target).

The workbench receives the colophon for routing, and a command receives its imprint as its folio.
The frontispiece is for human readability and is typically not used at runtime.

#### Directories

- Where the run writes: [BURD\_TEMP\_DIR](GLOSSARY.md#bu.burd-temp-dir), [BURD\_OUTPUT\_DIR](GLOSSARY.md#bu.burd-output-dir) and [BURD\_TRANSCRIPT](GLOSSARY.md#bu.burd-transcript).
- Where the run reads its tools: [BURD\_TOOLS\_DIR](GLOSSARY.md#bu.burd-tools-dir) and [BURD\_BUK\_DIR](GLOSSARY.md#bu.burd-buk-dir).

#### Station Log Paths

A dispatch that keeps a Station Log names its three files in [BURD\_LOG\_LAST](GLOSSARY.md#bu.burd-log-last), [BURD\_LOG\_SAME](GLOSSARY.md#bu.burd-log-same) and [BURD\_LOG\_HIST](GLOSSARY.md#bu.burd-log-hist), told apart under The Three-Member Pattern below.

#### Control Variables

Set these variables of [BURE Regime](GLOSSARY.md#bu.bure-regime) before invoking a tabtarget to modify dispatch behavior:

- [BURE\_VERBOSE](GLOSSARY.md#bu.bure-verbose), for how much a run says.
- [BURE\_COLOR](GLOSSARY.md#bu.bure-color), for whether it says it in color.
- [BURE\_HYPERLINKS](GLOSSARY.md#bu.bure-hyperlinks), for whether a link is clickable or spelled out.

Two dispatch modes are not ambient controls: they are static properties of a tabtarget, said by the `buuc_` words on its configuration line, which exports nothing, and never set from the environment, a launching harness stripping any inherited copy so each launched context chooses its own mode.
Dispatch carries the two as [BURD\_NO\_LOG](GLOSSARY.md#bu.burd-no-log) and [BURD\_INTERACTIVE](GLOSSARY.md#bu.burd-interactive).

#### The Three-Member Pattern

A dispatch that keeps a Station Log writes three files under [BURS\_LOG\_DIR](GLOSSARY.md#bu.burs-log-dir), one record read three ways:

| Member | Variable | Lifecycle | Purpose |
| --- | --- | --- | --- |
| **Historical** | [BURD\_LOG\_HIST](GLOSSARY.md#bu.burd-log-hist) | Never overwritten | This dispatch alone, every line stamped; the only race-free member |
| **Latest** | [BURD\_LOG\_LAST](GLOSSARY.md#bu.burd-log-last) | Overwritten by every dispatch | The most recent dispatch through the directory, whichever tabtarget ran |
| **Same-name** | [BURD\_LOG\_SAME](GLOSSARY.md#bu.burd-log-same) | Overwritten per tabtarget | The most recent dispatch of this one tabtarget, normalized so two runs over unchanged work differ nowhere |

The first two are overwritten by the next dispatch that shares their name, so the historical member is the one to read, and the dispatch prints all three paths.

**Filename Conventions**:

- Historical: `hist-{tabtarget}-{stamp}.{ext}`, for example `hist-buw-tt-ll-sh-20250101-143022-1234-567.txt`.
- Latest: `{BURC_LOG_LAST}.{ext}`, for example `last.txt`.
- Same-name: `same-{tabtarget}.{ext}`, for example `same-buw-tt-ll-sh.txt`.

The Station Log stands in the directory [BURS\_LOG\_DIR](GLOSSARY.md#bu.burs-log-dir) names in the station configuration.

### BUC: Command Utilities

**File**: `Tools/buk/buc0/buc_command.sh`

Common command-line utilities: output at each verbosity level, documentation of commands and their environment, error handling that dies through `buc_die_now`, and the `buc_execute` entry every CLI module ends on.

### BUV: Validation

**File**: `Tools/buk/buv0/buv_validation.sh`

The type system for Config Regimes.
The kindle of a [Config Regime](GLOSSARY.md#bu.config-regime) opens its scope with `buv_regime_enroll`, may group its variables with `buv_group_enroll`, and enrolls each variable under its type with one `buv_{type}_enroll` call; the module then validates, renders and locks what it enrolled.

```bash
buv_regime_enroll MYR
buv_group_enroll "Paths"
buv_string_enroll  MYR_ROOT_DIR  1  512  "Root of the thing"
buv_xname_enroll   MYR_LOG_NAME  1   64  "Log file stem"
buv_enum_enroll    MYR_MODE      "Run mode" fast slow
buv_scope_sentinel MYR MYR_
buv_lock MYR
```

`buv_scope_sentinel` refuses any variable carrying the prefix that was not enrolled, and any that stands exported where its level declares no hand-off, `buv_vet` validates every enrolled variable in a scope, `buv_report` and `buv_render` display them, and `buv_lock` makes them readonly.

### BUW: BUK Workbench

**File**: `Tools/buk/buw0/buw0_workbench.sh`

The self-management workbench for BUK itself.

**TabTarget Subsystem** (`buw-tt-*`):

- `buw-tt-cbl <workbench> <name>...`: create batch tabtargets keeping a Station Log, the default.
- `buw-tt-cbn <workbench> <name>...`: create batch tabtargets keeping no Station Log.
- `buw-tt-cbo <workbench> <name>...`: create batch tabtargets whose command writes its own record.
- `buw-tt-cil <workbench> <name>...`: create interactive tabtargets keeping a Station Log.
- `buw-tt-cin <workbench> <name>...`: create interactive tabtargets keeping no Station Log.
- `buw-tt-rc`: the roll call, naming each standing door whose colophon no installed kit enrolls (in red) and each enrolled colophon with no door standing. It judges a door only where the door execs a trampoline and the workbench its configuration names stands in a kit [BURC\_MANAGED\_KITS](GLOSSARY.md#bu.burc-managed-kits) declares; a kit whose workbench keeps no zipper enrolls nothing, so a door over it is named.

**Config Regime Management**:

- `buw-rcv` and `buw-rcr`: validate and render BURC.
- `buw-rsv` and `buw-rsr`: validate and render BURS.
- `buw-rev` and `buw-rer`: validate and render BURE.
- `buw-SI`: write this machine's station file from the kit's station template.

**Parcel**:

- `buw-pe <parcel-dir>`: emplace an extracted parcel into this station.

## Creating a New Workbench

To create a new workbench:

1. **Study the delivered workbench** as a template: `Tools/buk/buw0/buw0_workbench.sh`, the workbench, kindling and routing; `Tools/buk/buw0/buwz_zipper.sh`, its zipper, enrolling each colophon to a CLI module; and `Tools/buk/bur0/burs_cli.sh`, a CLI module the zipper enrolls.
2. **Create the workbench, its zipper and its CLI modules** in `Tools/{prefix}/`, following the Module Contract below.
3. **Create tabtargets** with `buw-tt-cbl`, or the variant that fits, naming the workbench by its path beneath the tools directory: `tt/buw-tt-cbl.CreateTabTargetBatchLogging.sh myw/myw_workbench.sh myw-cmd.CommandName`.

## Module Contract

Every BUK module follows these rules, and a module of your own that follows them dispatches, kindles and documents itself the way BUK's do.
Each rule names a delivered module that shows it; when in doubt, read that module.

`myk`, `myw`, `myz` and `myp` below are naming specimens standing for your own prefix.

### Every module

| Rule | Shown in |
| --- | --- |
| The file is `{prefix}_{word}.sh`, and `set -euo pipefail` runs before any other statement | `Tools/buk/bur0/burs_regime.sh` |
| A public function is named `{prefix}_{word}`; a private one is named `z{prefix}_{word}` | `Tools/buk/buz0/buz_zipper.sh` (`buz_enroll` public, `zbuz_kindle` private) |
| Locals are declared `local`, named `z_{word}`, and made `local -r` when never reassigned | `Tools/buk/buz0/buz_zipper.sh` (`buz_enroll`) |
| Every expansion is braced and quoted: `"${z_name}"`, never `$z_name` | `Tools/buk/buz0/buz_zipper.sh` |
| A failure dies through `buc_die_now "message"`, never `echo` and `exit` | `Tools/buk/buz0/buz_zipper.sh` (`buz_enroll`) |
| The code runs under bash 3.2, the macOS default shell | `Tools/buk/buz0/buz_zipper.sh` (`buz_emit_const_str` states why its interface is per-pair) |

### A sourced module

A module other files `source` carries state only once it is kindled, so sourcing it defines functions and nothing more.

| Rule | Shown in |
| --- | --- |
| It guards against a second inclusion at the top, in the form shown below the table. Each process sources a module from one place, so a second inclusion is a wrong sourcing hierarchy and dies. A file sourced before `buc_command.sh` dies through its own `printf` to stderr and `exit 1`; a generated constant file alone returns quietly, being sourced by every module that cites it | `Tools/buk/bur0/burs_regime.sh`; `Tools/buk/buc0/buc_command.sh` (ahead of its own die); `Tools/buk/bub0/bubg_breviary.sh` (generated, returns) |
| A module holding state defines `z{prefix}_kindle`, which dies if already kindled, sets up that state, and ends `readonly Z<PREFIX>_KINDLED=1` | `Tools/buk/bur0/burs_regime.sh` (`zburs_kindle`) |
| It defines `z{prefix}_sentinel`, which dies unless `Z<PREFIX>_KINDLED` is `1` | `Tools/buk/bur0/burs_regime.sh` (`zburs_sentinel`) |
| Every function that reads kindled state calls the sentinel first | `Tools/buk/buz0/buz_zipper.sh` (`buz_enroll` calls `zbuz_sentinel`) |
| A kindle that needs another module kindled calls that module's sentinel first | `Tools/buk/buw0/buwz_zipper.sh` (`zbuwz_kindle` calls `zbuz_sentinel`) |
| Kindling is the caller's explicit act, in dependency order | `Tools/buk/buw0/buw0_workbench.sh` |

The inclusion guard:

```bash
test -z "${Z<PREFIX>_SOURCED:-}" || buc_die_now "Module <prefix> multiply sourced - check sourcing hierarchy"
Z<PREFIX>_SOURCED=1
```

### A CLI module

A CLI module is what a zipper enrolls.
It is executed, never sourced, and it must be committed executable.

| Rule | Shown in |
| --- | --- |
| It sources `buc_command.sh` and `buym_yelp.sh` from `${BURD_BUK_DIR}` | `Tools/buk/bur0/burs_cli.sh` |
| Each command is a function `{prefix}_{verb}`, and a helper that is not a command is `z`-prefixed, since the help listing shows every function carrying the prefix | `Tools/buk/bur0/burs_cli.sh`; the listing is `zbuc_show_help` in `Tools/buk/buc0/buc_command.sh` |
| Each command opens with `buc_doc_brief "what it does"`, then a `buc_doc_shown` guard that returns early, so the help listing can call it without running it | `Tools/buk/bur0/burs_cli.sh` (`burs_validate`) |
| A furnish function `z{prefix}_furnish` opens with its `buc_doc_env_row` lines and a `buc_doc_env_done` guard that returns early, then sources and kindles what the commands need | `Tools/buk/bur0/burs_cli.sh` (`zburs_furnish`) |
| The last line of code is `buc_execute {prefix}_ "Title" z{prefix}_furnish "$@"` | `Tools/buk/bur0/burs_cli.sh` |

### A zipper

| Rule | Shown in |
| --- | --- |
| It is a sourced module named `{prefix}z_zipper.sh`, with the guard, kindle and sentinel above | `Tools/buk/buw0/buwz_zipper.sh` |
| It sources, beneath its guard, the file declaring a constant for each colophon it enrolls | `Tools/buk/buw0/buwz_zipper.sh` |
| Its kindle calls `zbuz_sentinel`, then one `buz_enroll` per colophon: the colophon by its constant, CLI module filename, command function, channel, description | `Tools/buk/buw0/buwz_zipper.sh` |
| The channel says how the command receives its folio: `buz_none` for none, `buz_imprint` for the tabtarget filename's third token, `buz_param1` for the first argument, and `buz_passthrough` for no folio and every argument as typed, which a door forwarding its arguments to a program of its own takes; the command reads its folio from `BUZ_FOLIO` | `Tools/buk/buw0/buwz_zipper.sh`; decoded in `buz_exec_lookup`, `Tools/buk/buz0/buz_zipper.sh` |

`buz_tome_seat` is needed only by a project that prints its doors from the registry, through `buz_emit_roll` or `buz_emit_context`; a zipper that only dispatches may omit it.

### A workbench

| Rule | Shown in |
| --- | --- |
| It sources `buc_command.sh`, `buym_yelp.sh`, `buv_validation.sh`, `burd_regime.sh` and `buz_zipper.sh` from BUK, then its own zipper | `Tools/buk/buw0/buw0_workbench.sh` |
| It kindles `zbuv_kindle`, `zburd_kindle`, `zbuz_kindle`, then its own zipper's kindle | `Tools/buk/buw0/buw0_workbench.sh` |
| It routes by calling `zburd_sentinel`, then `buz_exec_lookup "${z_command}" "<directory holding its CLI modules>" "$@"` | `Tools/buk/buw0/buw0_workbench.sh` (`buw0_route`) |

A consumer workbench, whole, in the shape `Tools/buk/buw0/buw0_workbench.sh` takes:

```bash
#!/bin/bash
set -euo pipefail

MYW_SCRIPT_DIR="${BASH_SOURCE[0]%/*}"

source "${BURD_BUK_DIR}/buc0/buc_command.sh"
source "${BURD_BUK_DIR}/buy0/buym_yelp.sh"
source "${BURD_BUK_DIR}/buv0/buv_validation.sh"
source "${BURD_BUK_DIR}/bur0/burd_regime.sh"
source "${BURD_BUK_DIR}/buz0/buz_zipper.sh"
source "${MYW_SCRIPT_DIR}/myz_zipper.sh"

buc_context "${0##*/}"

zbuv_kindle
zburd_kindle
zbuz_kindle
zmyz_kindle

myw_main() {
  local z_command="${1:-}"
  shift || true
  test -n "${z_command}" || buc_die_now "No command specified"

  zburd_sentinel
  buz_exec_lookup "${z_command}" "${MYW_SCRIPT_DIR}" "$@"
}

myw_main "$@"
```

## Reference Implementation: BURC and BURS

BURC and BURS are BUK's own Config Regimes, serving both as the configuration BUK operates by and as the canonical demonstration of the Config Regime pattern.

### BURC

[BURC Regime](GLOSSARY.md#bu.burc-regime) is what a project says of itself to BUK, one file committed with the repository.

**Assignment File**: `mymm_moorings/burc.env`

**Variables**:

- The repository's layout: [BURC\_PROJECT\_ROOT](GLOSSARY.md#bu.burc-project-root), [BURC\_TOOLS\_DIR](GLOSSARY.md#bu.burc-tools-dir) and [BURC\_TABTARGET\_DIR](GLOSSARY.md#bu.burc-tabtarget-dir).
- The separator the filename of a Tabtarget is split on: [BURC\_TABTARGET\_DELIMITER](GLOSSARY.md#bu.burc-tabtarget-delimiter).
- The way to the station's own settings: [BURC\_STATION\_FILE](GLOSSARY.md#bu.burc-station-file).
- The repository's [endonym](GLOSSARY.md#bu.endonym): `BURC_ENDONYM`.
- The kits installed here, a [catena](GLOSSARY.md#bu.catena): [BURC\_MANAGED\_KITS](GLOSSARY.md#bu.burc-managed-kits).
- Where dispatches work, and where each worktree's [loosebox](GLOSSARY.md#bu.loosebox) stands: [BURC\_TEMP\_ROOT\_DIR](GLOSSARY.md#bu.burc-temp-root-dir), [BURC\_OUTPUT\_ROOT\_DIR](GLOSSARY.md#bu.burc-output-root-dir) and [BURC\_LOOSEBOX\_ROOT\_DIR](GLOSSARY.md#bu.burc-loosebox-root-dir).
- How the files of the Station Log are named: [BURC\_LOG\_LAST](GLOSSARY.md#bu.burc-log-last) and [BURC\_LOG\_EXT](GLOSSARY.md#bu.burc-log-ext).

`BURC_ENDONYM` states the repository's [endonym](GLOSSARY.md#bu.endonym) in its own assignment file, derived from nothing: the head `buon_`, then a lowercase letter, then lowercase letters and digits.
It is required, with no default, and a value not wearing the head is refused.

The install door still reads [BURC\_MANAGED\_KITS](GLOSSARY.md#bu.burc-managed-kits) comma-separated, so author it with commas until the door reads the whitespace shape.

**Example**:

```bash
BURC_STATION_FILE=../station-files/burs.env
BURC_TABTARGET_DIR=tt
BURC_TABTARGET_DELIMITER=.
BURC_TOOLS_DIR=Tools
BURC_PROJECT_ROOT=..
BURC_ENDONYM=buon_myproj
BURC_MANAGED_KITS=buk
BURC_TEMP_ROOT_DIR=../temp-buk
BURC_OUTPUT_ROOT_DIR=../output-buk
BURC_LOOSEBOX_ROOT_DIR=../boxes-buk
BURC_LOG_LAST=last
BURC_LOG_EXT=txt
```

BURC lets projects organize their directories differently while using the same BUK utilities.

### BURS

[BURS Regime](GLOSSARY.md#bu.burs-regime) is what one machine says of itself to BUK, one file beside the clones that share it.

**Assignment File**: `../station-files/burs.env`, at the path [BURC\_STATION\_FILE](GLOSSARY.md#bu.burc-station-file) names.

**Variables**:

- Who works here: [BURS\_USER](GLOSSARY.md#bu.burs-user).
- The station's own tag: `BURS_TINCTURE`.
- Where the Station Log stands: [BURS\_LOG\_DIR](GLOSSARY.md#bu.burs-log-dir).
- Stores a kit may ask for: [BURS\_TACKROOM](GLOSSARY.md#bu.burs-tackroom) and [BURS\_HAYLOFT](GLOSSARY.md#bu.burs-hayloft).

`BURS_TINCTURE` is a per-station tag of one to three lowercase alphanumeric characters, a letter leading and no hyphen, stable for the station's life and unique across the stations sharing a record.

**Example**:

```bash
BURS_USER=alice
BURS_TINCTURE=a1
BURS_LOG_DIR=../station-log-buk
BURS_TACKROOM=../tackroom-buk
```

Each developer keeps their own station file, so where the Station Log stands and the other station preferences differ from machine to machine.

## Design Philosophy

### Portability

BUK serves any project unchanged: install it from a parcel, configure it through the assignment files of its [Config Regimes](GLOSSARY.md#bu.config-regime), and it works.
No modification to BUK code is needed.

### Immutability

The `Tools/buk/` directory stays the same across projects.
All project-specific behavior comes from configuration, not code changes.

### Configuration as Data

Config Regimes treat configuration as structured data with types, validation and documentation.
This eliminates an entire class of runtime errors.

### Discoverability

TabTargets and tab completion make commands discoverable.
Type `tt/buw-<TAB>` to see all BUK commands.

### Fail Fast

Every Tabtarget reaches the shared script `bul_turnpike.sh` through the trampoline, and the shared script validates [Config Regimes](GLOSSARY.md#bu.config-regime) before execution.
This catches configuration errors immediately, with helpful error messages.

### Exit Status Propagation

TabTarget systems must faithfully propagate the exit status of the executed command back to the invoking shell.
This is critical for:

- **CI/CD pipelines**, which rely on exit codes to determine success or failure.
- **Shell scripts**, which chain commands with `&&` or check `$?`.
- **Make rules**, which depend on prerequisite command success.

BUK achieves reliable status propagation through:

1. **`exec` in TabTargets**: replaces the shell process entirely, so the exit status flows directly to the caller without an intermediate shell's interference.
2. **`exec` in the trampoline**: the same benefit one layer down: the trampoline and the shared script `bul_turnpike.sh` each exec what follows, so no wrapper shell masks the exit code.
3. **Pipeline status capture in dispatch**: when output is piped through `tee` into the Station Log, dispatch captures the command's own exit code rather than the pipeline's final status, which would be the exit code of `tee`.

**Anti-patterns to avoid**:

```bash
# BAD: semicolon masks exit status
command; echo "done"

# BAD: final command in pipeline determines status
command | tee logfile  # Returns tee's status, not command's

# GOOD: capture pipeline status explicitly
command | tee logfile; exit ${PIPESTATUS[0]}
```

### Coding Standards

Every BUK module follows the Module Contract above, which states each rule beside a delivered module that shows it.

## Future Directions

BUK's current scope covers portable CLI infrastructure and configuration management.
The following directions represent potential extensions that maintain portability while addressing enterprise development patterns and standards enforcement.

### Standards Installation and Awareness

Vision: inject enterprise bash practices into development workflows from session start, with the Module Contract as the anchor standard.
Rather than relying on LLM training defaults, developers work with pre-configured awareness of anti-patterns and best practices.
This prevents bad suggestions before they appear.

May eventually involve:

- Integration with `CLAUDE.md` to document enterprise bash standards.
- Session initialization that establishes standards context.
- Real-time guidance on pattern compliance.

### Hidden Configuration Workbench

Vision: a wholly internal workbench, separate from the portable BUK toolkit, that manages Claude Code-specific configuration and behavior using BUK's tabtarget, dispatch and config regime infrastructure internally.

May eventually involve:

- Project-specific hooks and configuration management.
- Behavior tuning that adjusts tool proclivities without per-session instruction.
- Hidden config files and internal tools not published with the portable BUK toolkit.

### Code Validation Skills

Vision: skills that validate bash code against enterprise standards in real time, catching deviations early, anchored by the Module Contract.

May eventually involve:

- Skills like `/validate-bash` and `/check-module-contract`.
- Integration with workbench validation functions.
- Forensic output for code review and standards enforcement.

## Contributing

When extending BUK:

1. **Follow the Module Contract** above.
2. **Maintain portability**: no project-specific logic in `Tools/buk/`.
3. **Use Config Regimes**: configuration belongs in the assignment files of [Config Regimes](GLOSSARY.md#bu.config-regime), not code.
4. **Document the config regime**: enroll every variable's type, constraints and purpose in its config regime module (`{regime}_regime.sh`).
5. **Add validation**: use the BUV type system for every config variable.

## License

Copyright 2025 Scale Invariant, Inc.

Licensed under the Apache License, Version 2.0.

## Author

Brad Hyslop \<bhyslop@scaleinvariant.org\>

## Glossary

Every word and variable this file links is defined in the kit's glossary, `Tools/buk/GLOSSARY.md`, beside this file.
