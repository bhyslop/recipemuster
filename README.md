# <a id="rb.recipebottle"></a>Recipe Bottle

Containers give you control over what runs.
Getting that control to hold at the *edges* (knowing where an image actually came from, and constraining what it can reach once it runs; "Appendix: How This Is Normally Done" takes each in turn) is normally a standing job for a platform team.

[Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) collapses that cost.
It's a set of bash scripts with a deliberately tiny dependency surface: running it needs only `bash 3.2`, `curl`, `openssl`, `jq`, and a handful of standard tools (no Python runtime, no language package manager, no `gcloud` CLI), so there is nothing language-specific to install and almost nothing of its own to audit, patch, or trust.
A small team can stand up a hardened build pipeline and a sandboxed runtime without one; after initial setup, every cloud API call is `openssl` + `curl`.

It extends a container's control to its two edges:

- **[Foundry](Tools/rbk/GLOSSARY.md#rb.foundry)**: *where images come from.* Orchestrates Google Cloud Build to produce multiplatform images (x86 + ARM) with verifiable [SLSA provenance](Tools/rbk/GLOSSARY.md#rb.provenance), serves them from a role-managed private cloud registry, and can build on the [airgap](Tools/rbk/GLOSSARY.md#rb.airgap) pool, from which none of the addresses outside Google asked of it answered when measured, though Google's own services did (see "Appendix: Build Isolation").
- **[Crucible](Tools/rbk/GLOSSARY.md#rb.crucible)**: *what images can reach.* Runs untrusted containers, even images pulled unmodified "in the wild", behind enforced network isolation: DNS and IP filtering that a compromised workload cannot bypass.

The two compose, but neither requires the other.

> [!IMPORTANT]
> **Early-stage project. Security review is welcome in both domains.** The [foundry's](Tools/rbk/GLOSSARY.md#rb.foundry) Cloud Build configuration (including the [SLSA](Tools/rbk/GLOSSARY.md#rb.provenance) attestation chain, build isolation, and digest-pinned toolchains) has not yet had broad independent review.
> The [crucible](Tools/rbk/GLOSSARY.md#rb.crucible) runtime containment, a multi-container apparatus where the workload runs unprivileged in a network namespace it does not control, has also not had broad review, particularly the network isolation rules, privileged namespace setup, and egress enforcement.
> If you evaluate or deploy this, you are contributing to its hardening.
> Security-focused contributors and responsible disclosure are especially valued.

**Host platform scope.** [Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) is release-qualified on Linux and macOS with Docker.
Windows host support works and is exercised in testing, but is not yet part of the release-qualification baseline; treat it as supported-experimental for now.

**Project page**: [scaleinv.github.io/recipebottle](https://scaleinv.github.io/recipebottle)

<p align="center"><img src="diagrams/rbm0/rbm-abstract-drawio.svg" alt="Recipe Bottle architecture diagram" width="720"></p>

## Environment

### Supported Platforms

[Recipe Bottle's](Tools/rbk/GLOSSARY.md#rb.recipebottle) [crucible](Tools/rbk/GLOSSARY.md#rb.crucible) runtime is qualified for release against **Docker** as the container runtime, on two host families:

- **Linux host**: native Docker Engine (Docker CE / `docker.io`) running directly on the host kernel; no VM. Tested on Ubuntu LTS with cgroup v2 and a 6.x kernel.
- **macOS host**: Docker Desktop for Mac on a supported macOS release. Apple Silicon hosts use the Apple Virtualization framework or Docker VMM hypervisor backend.

Windows host support works ([Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) runs on Windows via Docker Desktop) but is not yet part of the release-qualification baseline; treat it as supported-experimental pending a green Windows test pass.
Podman support is architecturally accommodated by the spec but deferred; see "Podman Support" under "Appendix: Roadmap".

One dependency note for evaluators: [Recipe Bottle's](Tools/rbk/GLOSSARY.md#rb.recipebottle) regression and adversarial test suites, including the [theurge](Tools/rbk/GLOSSARY.md#rb.theurge) orchestrator, are written in Rust.
Validating the [crucible's](Tools/rbk/GLOSSARY.md#rb.crucible) containment yourself, or contributing, additionally needs `rustup` carrying the Rust channel the root `rust-toolchain.toml` pins, since the [theurge](Tools/rbk/GLOSSARY.md#rb.theurge) doors name that channel to cargo; running Recipe Bottle does not.

### Regimes and Tabtargets

All configuration flows through [regimes](Tools/rbk/GLOSSARY.md#rb.regime): structured `.env` files with typed validation, each with its own render and validate commands.
Some regimes are committed in the repo: [vessel](Tools/rbk/GLOSSARY.md#rb.vessel) definitions ([RBRV Regime](Tools/rbk/GLOSSARY.md#rb.rbrv-regime)), [nameplate](Tools/rbk/GLOSSARY.md#rb.nameplate) configurations ([RBRN Regime](Tools/rbk/GLOSSARY.md#rb.rbrn-regime)), [depot](Tools/rbk/GLOSSARY.md#rb.depot) identity ([RBRD Regime](Tools/rbk/GLOSSARY.md#rb.rbrd-regime)), repository-wide settings ([RBRR Regime](Tools/rbk/GLOSSARY.md#rb.rbrr-regime)), [payor](Tools/rbk/GLOSSARY.md#rb.payor) identity ([RBRP Regime](Tools/rbk/GLOSSARY.md#rb.rbrp-regime)), the [manor's](Tools/rbk/GLOSSARY.md#rb.manor) workforce-pool record ([RBRW Regime](Tools/rbk/GLOSSARY.md#rb.rbrw-regime)), and [per-Foedus](Tools/rbk/GLOSSARY.md#rb.foedus) federation trust ([RBRF Regime](Tools/rbk/GLOSSARY.md#rb.rbrf-regime)).
Others live on the filesystem outside revision control: [payor](Tools/rbk/GLOSSARY.md#rb.payor) OAuth credentials ([RBRO Regime](Tools/rbk/GLOSSARY.md#rb.rbro-regime)) and [station](Tools/rbk/GLOSSARY.md#rb.station) paths ([BURS](Tools/rbk/GLOSSARY.md#rb.burs)).

Every operation is launched through a [tabtarget](Tools/rbk/GLOSSARY.md#rb.tabtarget), a shell script in the `tt/` directory.
The critical property: tab completion finds the command you want.
Type `tt/rbw-<TAB>` and the shell narrows to all [Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) operations; type `tt/rbw-f<TAB>` to see just the [foundry](Tools/rbk/GLOSSARY.md#rb.foundry) build and [hallmark](Tools/rbk/GLOSSARY.md#rb.hallmark) commands.
Each [tabtarget](Tools/rbk/GLOSSARY.md#rb.tabtarget) is named `{colophon}.{frontispiece}[.{imprint}].sh`: the colophon routes to the right module, the frontispiece tells you what it does, and an optional imprint names the target it acts on.
Each [tabtarget](Tools/rbk/GLOSSARY.md#rb.tabtarget) moves to the root of your clone before it runs, so it runs alike from any directory, and resolves the paths it reads from that root, your [station](Tools/rbk/GLOSSARY.md#rb.station) file beside the clone among them.
The plain commands the onboarding tracks give, and any file path you hand a [tabtarget](Tools/rbk/GLOSSARY.md#rb.tabtarget), are written from that root too, so run everything from the root of your clone, as `tt/...`.

<a id="rb.log"></a>
A [tabtarget](Tools/rbk/GLOSSARY.md#rb.tabtarget) that logs writes three [log](Tools/rbk/GLOSSARY.md#rb.log) files to the directory named by `BURS_LOG_DIR` in your [BURS](Tools/rbk/GLOSSARY.md#rb.burs) station file: a stable-name file overwritten by every dispatch, a per-command file overwritten by the next run of the same command (tools like SlickEdit sense diffs between executions), and a timestamped historical file that is never overwritten, the one to read.
Disk space is cheap, so commands keep a [log](Tools/rbk/GLOSSARY.md#rb.log) by default and the diagnostic evidence is there when something fails.
A few commands are marked to keep no [log](Tools/rbk/GLOSSARY.md#rb.log), each for its own reason: those that can run before a [station](Tools/rbk/GLOSSARY.md#rb.station) file stands, the install that ingests the client secret file, the SSH door that needs its terminal, and the [nameplate](Tools/rbk/GLOSSARY.md#rb.nameplate) listing, held not worth a [log](Tools/rbk/GLOSSARY.md#rb.log).
A command that handles a secret and bears no mark keeps a [log](Tools/rbk/GLOSSARY.md#rb.log).
The onboarding tracks keep none, their teaching output being ephemeral; the guides `rbw-gPO`, `rbw-gPE`, `rbw-gPF` and `rbw-gPQ` do.

<a id="rb.transcript"></a>
A [transcript](Tools/rbk/GLOSSARY.md#rb.transcript) is a single file capturing key decision points and state transitions within a [tabtarget's](Tools/rbk/GLOSSARY.md#rb.tabtarget) execution.
Where [logs](Tools/rbk/GLOSSARY.md#rb.log) preserve full terminal output, a [transcript](Tools/rbk/GLOSSARY.md#rb.transcript) records the structured progress of sophisticated orchestration commands; it is the first thing to read when debugging a multi-step failure.

<a id="rb.output"></a>
The [output](Tools/rbk/GLOSSARY.md#rb.output) directory is a fixed-path staging area for each [tabtarget](Tools/rbk/GLOSSARY.md#rb.tabtarget) run: at the start of a dispatch the previous run's outputs move aside into a sibling `previous/` directory, so one prior run's artifacts survive.
Commands that produce artifacts write them here.
Concurrent bash sessions share this path, so parallel commands can overwrite each other's [output](Tools/rbk/GLOSSARY.md#rb.output).

To begin, run the onboarding walkthrough:

```
tt/rbw-o.ONBOARDING.sh
```

## Foundry

The [foundry](Tools/rbk/GLOSSARY.md#rb.foundry) orchestrates Google Cloud Build to produce container images with [SLSA](Tools/rbk/GLOSSARY.md#rb.provenance) attestation, software bills of material, multi-architecture builds, and digest-pinned toolchains, so every image has a verifiable origin story.
Every build draws each base image from a copy captured into the project-owned [depot](Tools/rbk/GLOSSARY.md#rb.depot) registry, on either pool, the preflight refusing a base the registry holds no copy of; builds can also run on the [airgap](Tools/rbk/GLOSSARY.md#rb.airgap) pool (see "Appendix: Build Isolation").

### Depot

The facility where container images are built and stored. It has its own GCP project with an artifact registry and two build worker pools, funded under the [manor's](Tools/rbk/GLOSSARY.md#rb.manor) billing account.
The [payor](Tools/rbk/GLOSSARY.md#rb.payor) [levies](Tools/rbk/GLOSSARY.md#rb.levy) a [depot](Tools/rbk/GLOSSARY.md#rb.depot), and the [governor](Tools/rbk/GLOSSARY.md#rb.governor) administers access to it.
Each [depot](Tools/rbk/GLOSSARY.md#rb.depot) operates as an independent supply-chain boundary with its own credentials, builds, and registry.

Each [depot](Tools/rbk/GLOSSARY.md#rb.depot) supports two build egress profiles:

- **[Tethered](Tools/rbk/GLOSSARY.md#rb.tethered)**: the build worker pool whose configuration carries no egress option, so a build there can fetch from the internet as well as from the registry of the [depot](Tools/rbk/GLOSSARY.md#rb.depot).
- **[Airgap](Tools/rbk/GLOSSARY.md#rb.airgap)**: the build worker pool whose configuration sets `egressOption` to `NO_PUBLIC_EGRESS`, the setting Google offers to remove its access to the public internet.

See "Appendix: Build Isolation" for what each profile keeps out and what it does not.

### Manor

The [payor's](Tools/rbk/GLOSSARY.md#rb.payor) administrative seat. It holds the billing account and the OAuth client.
[Depot](Tools/rbk/GLOSSARY.md#rb.depot) projects are created and funded under the [manor's](Tools/rbk/GLOSSARY.md#rb.manor) authority.
The [manor](Tools/rbk/GLOSSARY.md#rb.manor) has its own GCP project, distinct from any [depot](Tools/rbk/GLOSSARY.md#rb.depot) project.
From the [manor](Tools/rbk/GLOSSARY.md#rb.manor) the [payor](Tools/rbk/GLOSSARY.md#rb.payor) [instaurates](Tools/rbk/GLOSSARY.md#rb.instaurate) the identity substrate (the one organization-level workforce pool that every [depot's](Tools/rbk/GLOSSARY.md#rb.depot) federated sign-in trusts) and [affiances](Tools/rbk/GLOSSARY.md#rb.affiance) each external identity provider as a [foedus](Tools/rbk/GLOSSARY.md#rb.foedus) beneath it; the [manor](Tools/rbk/GLOSSARY.md#rb.manor) also homes the [terrier](Tools/rbk/GLOSSARY.md#rb.terrier) that records which [citizens](Tools/rbk/GLOSSARY.md#rb.citizen) hold which [mantles](Tools/rbk/GLOSSARY.md#rb.mantle).

### Payor

[Establishes](Tools/rbk/GLOSSARY.md#rb.establish) a [manor](Tools/rbk/GLOSSARY.md#rb.manor) and funds [depot](Tools/rbk/GLOSSARY.md#rb.depot) projects through it; authenticates via OAuth.
The [payor](Tools/rbk/GLOSSARY.md#rb.payor) is the only role requiring manual Google Cloud Console interaction: [establishing](Tools/rbk/GLOSSARY.md#rb.establish) the [manor](Tools/rbk/GLOSSARY.md#rb.manor), configuring OAuth, and [installing](Tools/rbk/GLOSSARY.md#rb.install) credentials via browser flow.
All other roles are [mantles](Tools/rbk/GLOSSARY.md#rb.mantle) worn by federated [citizens](Tools/rbk/GLOSSARY.md#rb.citizen): the [payor](Tools/rbk/GLOSSARY.md#rb.payor) founds the identity trust they sign in against and [girds](Tools/rbk/GLOSSARY.md#rb.gird) the first [governor](Tools/rbk/GLOSSARY.md#rb.governor).

### Governor

Administers a [depot](Tools/rbk/GLOSSARY.md#rb.depot): admits operators and manages access.
The [governor](Tools/rbk/GLOSSARY.md#rb.governor) is a [mantle](Tools/rbk/GLOSSARY.md#rb.mantle): a federated [citizen](Tools/rbk/GLOSSARY.md#rb.citizen) wears it, [girded](Tools/rbk/GLOSSARY.md#rb.gird) by the [payor](Tools/rbk/GLOSSARY.md#rb.payor) as the [depot's](Tools/rbk/GLOSSARY.md#rb.depot) founding act or [brevetted](Tools/rbk/GLOSSARY.md#rb.brevet) by a standing governor thereafter.
The [governor](Tools/rbk/GLOSSARY.md#rb.governor) [brevets](Tools/rbk/GLOSSARY.md#rb.brevet) [citizens](Tools/rbk/GLOSSARY.md#rb.citizen) onto [governor](Tools/rbk/GLOSSARY.md#rb.governor), [director](Tools/rbk/GLOSSARY.md#rb.director) and [retriever](Tools/rbk/GLOSSARY.md#rb.retriever) [mantles](Tools/rbk/GLOSSARY.md#rb.mantle), [unseats](Tools/rbk/GLOSSARY.md#rb.unseat) a [mantle](Tools/rbk/GLOSSARY.md#rb.mantle) no longer needed, [attaints](Tools/rbk/GLOSSARY.md#rb.attaint) a [citizen](Tools/rbk/GLOSSARY.md#rb.citizen) entirely, and [rehearses](Tools/rbk/GLOSSARY.md#rb.rehearse) the [terrier](Tools/rbk/GLOSSARY.md#rb.terrier) roster.

### Director

Builds and publishes [vessel](Tools/rbk/GLOSSARY.md#rb.vessel) images into a [depot](Tools/rbk/GLOSSARY.md#rb.depot).
Each [director](Tools/rbk/GLOSSARY.md#rb.director) credential is scoped to one [depot](Tools/rbk/GLOSSARY.md#rb.depot).
The [director](Tools/rbk/GLOSSARY.md#rb.director) manages the image lifecycle: [ordain](Tools/rbk/GLOSSARY.md#rb.ordain) a [hallmark](Tools/rbk/GLOSSARY.md#rb.hallmark), [vouch](Tools/rbk/GLOSSARY.md#rb.vouch) the [provenance](Tools/rbk/GLOSSARY.md#rb.provenance) of any still pending, [rekon](Tools/rbk/GLOSSARY.md#rb.rekon) a [hallmark's](Tools/rbk/GLOSSARY.md#rb.hallmark) registry presence, [wrest](Tools/rbk/GLOSSARY.md#rb.wrest) a specific image directly, [abjure](Tools/rbk/GLOSSARY.md#rb.abjure) superseded artifacts, and [jettison](Tools/rbk/GLOSSARY.md#rb.jettison) individual tags.

### Retriever

Pulls and runs [vessel](Tools/rbk/GLOSSARY.md#rb.vessel) images from a [depot](Tools/rbk/GLOSSARY.md#rb.depot).
This is the most constrained role, with read-only access to the [depot](Tools/rbk/GLOSSARY.md#rb.depot) registry.
The [retriever](Tools/rbk/GLOSSARY.md#rb.retriever) [summons](Tools/rbk/GLOSSARY.md#rb.summon) images for local use, [tallies](Tools/rbk/GLOSSARY.md#rb.tally) [hallmarks](Tools/rbk/GLOSSARY.md#rb.hallmark) by health, and [plumbs](Tools/rbk/GLOSSARY.md#rb.plumb) their [provenance](Tools/rbk/GLOSSARY.md#rb.provenance).

### Vessel

A specification for a container image, built from source ([conjure](Tools/rbk/GLOSSARY.md#rb.conjure)), mirrored from upstream ([annex](Tools/rbk/GLOSSARY.md#rb.annex)), or pushed from local ([graft](Tools/rbk/GLOSSARY.md#rb.graft)).
Each [vessel](Tools/rbk/GLOSSARY.md#rb.vessel) is a directory under `rbmm_moorings/rbmv_vessels/` containing at minimum an `rbrv.env` configuration file; [conjure](Tools/rbk/GLOSSARY.md#rb.conjure) [vessels](Tools/rbk/GLOSSARY.md#rb.vessel) also include a Dockerfile.
A [conjure](Tools/rbk/GLOSSARY.md#rb.conjure) [vessel](Tools/rbk/GLOSSARY.md#rb.vessel) can also be [kludged](Tools/rbk/GLOSSARY.md#rb.kludge) (built locally for development, each base image pulled from the public upstream its [vessel](Tools/rbk/GLOSSARY.md#rb.vessel) declares), which is an operation rather than a fourth mode.

### Hallmark

A specific build instance of a [vessel](Tools/rbk/GLOSSARY.md#rb.vessel), identified by its build mode and build time.
Each [hallmark](Tools/rbk/GLOSSARY.md#rb.hallmark) stands in the [depot](Tools/rbk/GLOSSARY.md#rb.depot) registry as a set of artifacts, its [ark](Tools/rbk/GLOSSARY.md#rb.ark), led by the container image (`image`), the [software bill of materials](Tools/rbk/GLOSSARY.md#rb.sbom) ([`about`](Tools/rbk/GLOSSARY.md#rb.ark-about-artifact)), and the provenance verification record ([`vouch`](Tools/rbk/GLOSSARY.md#rb.vouch)); [rekon](Tools/rbk/GLOSSARY.md#rb.rekon) shows a [hallmark's](Tools/rbk/GLOSSARY.md#rb.hallmark) full [ark](Tools/rbk/GLOSSARY.md#rb.ark) census.
[Hallmark](Tools/rbk/GLOSSARY.md#rb.hallmark) values are recorded into [nameplate](Tools/rbk/GLOSSARY.md#rb.nameplate) [regime](Tools/rbk/GLOSSARY.md#rb.regime) files to pin a [nameplate](Tools/rbk/GLOSSARY.md#rb.nameplate) to specific image versions.

### Foundry Lifecycle

[Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) uses a role-based security model with four operator roles:

| Role | Authenticates via | Purpose |
| --- | --- | --- |
| **[Payor](Tools/rbk/GLOSSARY.md#rb.payor)** | OAuth (browser flow) | Creates and funds GCP infrastructure, founds the [manor](Tools/rbk/GLOSSARY.md#rb.manor), [girds](Tools/rbk/GLOSSARY.md#rb.gird) the first [governor](Tools/rbk/GLOSSARY.md#rb.governor) |
| **[Governor](Tools/rbk/GLOSSARY.md#rb.governor)** | Federated sign-in → [governor](Tools/rbk/GLOSSARY.md#rb.governor) [mantle](Tools/rbk/GLOSSARY.md#rb.mantle) | Admits [citizens](Tools/rbk/GLOSSARY.md#rb.citizen) to the mantles of a [depot](Tools/rbk/GLOSSARY.md#rb.depot) |
| **[Director](Tools/rbk/GLOSSARY.md#rb.director)** | Federated sign-in → [director](Tools/rbk/GLOSSARY.md#rb.director) [mantle](Tools/rbk/GLOSSARY.md#rb.mantle) | Submits builds, manages images, verifies [provenance](Tools/rbk/GLOSSARY.md#rb.provenance) |
| **[Retriever](Tools/rbk/GLOSSARY.md#rb.retriever)** | Federated sign-in → [retriever](Tools/rbk/GLOSSARY.md#rb.retriever) [mantle](Tools/rbk/GLOSSARY.md#rb.mantle) | Pulls images for local use |

The [payor](Tools/rbk/GLOSSARY.md#rb.payor) stands apart: it authenticates with its own OAuth refresh token, the system's sole durable secret.
Every other role is a [mantle](Tools/rbk/GLOSSARY.md#rb.mantle): a standing office a federated operator [avows](Tools/rbk/GLOSSARY.md#rb.avow) into to open a [sederunt](Tools/rbk/GLOSSARY.md#rb.sederunt), then [dons](Tools/rbk/GLOSSARY.md#rb.don) for the work at hand.
**Zero service-account keys exist anywhere in the system.**

This model **requires a GCP organization and an external OIDC identity provider**: the founding cost of corporate-acceptable identity, and the one prerequisite federation does not waive.
A qualifying organization is free via Google Cloud Identity once you verify ownership of a **DNS domain**, and a conformant IdP tenant (Microsoft Entra, Keycloak, Okta, …) provisions in minutes, so the real prerequisite is controlling a domain, not paying Google.
That one-time founding hour buys short-lived sign-in, central revocation at the identity provider, and no static secret at rest.

#### Establishment and Provisioning

The [payor](Tools/rbk/GLOSSARY.md#rb.payor) begins by [establishing](Tools/rbk/GLOSSARY.md#rb.establish) a GCP project and OAuth consent screen through the Google Cloud Console, then [installs](Tools/rbk/GLOSSARY.md#rb.install) the downloaded client credentials via a browser authorization flow.

With [payor](Tools/rbk/GLOSSARY.md#rb.payor) credentials in place, the [payor](Tools/rbk/GLOSSARY.md#rb.payor) [instaurates](Tools/rbk/GLOSSARY.md#rb.instaurate) the [manor's](Tools/rbk/GLOSSARY.md#rb.manor) identity substrate, [affiances](Tools/rbk/GLOSSARY.md#rb.affiance) an external identity provider as a [foedus](Tools/rbk/GLOSSARY.md#rb.foedus), then [levies](Tools/rbk/GLOSSARY.md#rb.levy) a [depot](Tools/rbk/GLOSSARY.md#rb.depot) and raises its three [mantle](Tools/rbk/GLOSSARY.md#rb.mantle) service accounts.
The [payor's](Tools/rbk/GLOSSARY.md#rb.payor) last founding act is to [gird](Tools/rbk/GLOSSARY.md#rb.gird) the first [governor](Tools/rbk/GLOSSARY.md#rb.governor), seating a federated [citizen](Tools/rbk/GLOSSARY.md#rb.citizen) in the governor mantle.

Before the first build can run, the [depot](Tools/rbk/GLOSSARY.md#rb.depot) needs its supply-chain infrastructure in place: upstream base images and the cohort of builder tool images must be [captured](Tools/rbk/GLOSSARY.md#rb.capture) into the registry as [lodes](Tools/rbk/GLOSSARY.md#rb.lode).

<a id="rb.capture"></a>
A [capture](Tools/rbk/GLOSSARY.md#rb.capture) mirrors an upstream artifact into the registry of your [depot](Tools/rbk/GLOSSARY.md#rb.depot) as a [lode](Tools/rbk/GLOSSARY.md#rb.lode), so builds draw from project-owned copies rather than depending on third-party registry availability at build time.
Each artifact kind (base image, builder toolset, OS substrate, VM disk image) has its own capture operation, but every capture produces the same thing: a [lode](Tools/rbk/GLOSSARY.md#rb.lode) with a provenance record, named by its [touchmark](Tools/rbk/GLOSSARY.md#rb.touchmark).

<a id="rb.presage"></a>
Before an [immure](Tools/rbk/GLOSSARY.md#rb.immure) you can look first: [presage](Tools/rbk/GLOSSARY.md#rb.presage) shows what it would capture for one quay family, without capturing anything.

<a id="rb.reliquary"></a>
The [reliquary](Tools/rbk/GLOSSARY.md#rb.reliquary) is the dated cohort of builder tool images (`gcloud`, `gcrane`, `syft`, and their peers) in the registry of the [depot](Tools/rbk/GLOSSARY.md#rb.depot), [captured](Tools/rbk/GLOSSARY.md#rb.capture) together as one co-versioned [lode](Tools/rbk/GLOSSARY.md#rb.lode) by [conclave](Tools/rbk/GLOSSARY.md#rb.conclave).
Cloud Build jobs run their steps from its members rather than pulling tools from upstream, and each [vessel](Tools/rbk/GLOSSARY.md#rb.vessel) pins the [reliquary](Tools/rbk/GLOSSARY.md#rb.reliquary) it builds with through [yoke](Tools/rbk/GLOSSARY.md#rb.yoke), which records its [touchmark](Tools/rbk/GLOSSARY.md#rb.touchmark) into the [vessel](Tools/rbk/GLOSSARY.md#rb.vessel) [regime](Tools/rbk/GLOSSARY.md#rb.regime).

#### Admission and Access

A standing [governor](Tools/rbk/GLOSSARY.md#rb.governor) populates the [depot](Tools/rbk/GLOSSARY.md#rb.depot): it [brevets](Tools/rbk/GLOSSARY.md#rb.brevet) a [citizen](Tools/rbk/GLOSSARY.md#rb.citizen) onto a [director](Tools/rbk/GLOSSARY.md#rb.director) mantle for build work and onto a [retriever](Tools/rbk/GLOSSARY.md#rb.retriever) mantle for image pulls, and [unseats](Tools/rbk/GLOSSARY.md#rb.unseat) a mantle no longer needed; each admission is recorded as a [muniment](Tools/rbk/GLOSSARY.md#rb.muniment) in the [manor's](Tools/rbk/GLOSSARY.md#rb.manor) [terrier](Tools/rbk/GLOSSARY.md#rb.terrier).
At runtime the [citizen](Tools/rbk/GLOSSARY.md#rb.citizen) [avows](Tools/rbk/GLOSSARY.md#rb.avow) to open a [sederunt](Tools/rbk/GLOSSARY.md#rb.sederunt), then [dons](Tools/rbk/GLOSSARY.md#rb.don) whichever mantle the operation calls for.

<a id="rb.attribution"></a>
[Attribution](Tools/rbk/GLOSSARY.md#rb.attribution) prints the data access attribution trail of the [depot](Tools/rbk/GLOSSARY.md#rb.depot): recent registry audit entries, each naming the acting [mantle](Tools/rbk/GLOSSARY.md#rb.mantle) service account and the federated [citizen](Tools/rbk/GLOSSARY.md#rb.citizen) behind it, the durable record that every act traces to a person.

#### Build and Retrieve

The [director](Tools/rbk/GLOSSARY.md#rb.director) [ordains](Tools/rbk/GLOSSARY.md#rb.ordain) [hallmarks](Tools/rbk/GLOSSARY.md#rb.hallmark) for each [vessel](Tools/rbk/GLOSSARY.md#rb.vessel): [conjuring](Tools/rbk/GLOSSARY.md#rb.conjure) from source, [annexing](Tools/rbk/GLOSSARY.md#rb.annex) from upstream, or [grafting](Tools/rbk/GLOSSARY.md#rb.graft) from local builds.
Each [ordain](Tools/rbk/GLOSSARY.md#rb.ordain) chains its own metadata and [vouch](Tools/rbk/GLOSSARY.md#rb.vouch) stages, and the [director](Tools/rbk/GLOSSARY.md#rb.director) can [vouch](Tools/rbk/GLOSSARY.md#rb.vouch) any [hallmark](Tools/rbk/GLOSSARY.md#rb.hallmark) still pending in one batch; the [retriever](Tools/rbk/GLOSSARY.md#rb.retriever) [tallies](Tools/rbk/GLOSSARY.md#rb.tally) [hallmarks](Tools/rbk/GLOSSARY.md#rb.hallmark) by health status.

Build results become durable by being written into committed [regime](Tools/rbk/GLOSSARY.md#rb.regime) lines: each chain-link verb ([yoke](Tools/rbk/GLOSSARY.md#rb.yoke), [feoff](Tools/rbk/GLOSSARY.md#rb.feoff), [anoint](Tools/rbk/GLOSSARY.md#rb.anoint), [mitre](Tools/rbk/GLOSSARY.md#rb.mitre)) resolves a fresh build fact into the configuration lines it owns, which the operator then commits.
The chain is what lets every later build and every [charge](Tools/rbk/GLOSSARY.md#rb.charge) draw on a pinned, reviewable record instead of a floating reference, a [hallmark](Tools/rbk/GLOSSARY.md#rb.hallmark) being [mitred](Tools/rbk/GLOSSARY.md#rb.mitre) into its [nameplate's](Tools/rbk/GLOSSARY.md#rb.nameplate) [regime](Tools/rbk/GLOSSARY.md#rb.regime) file to complete the chain from build to runtime.

The [retriever](Tools/rbk/GLOSSARY.md#rb.retriever) [summons](Tools/rbk/GLOSSARY.md#rb.summon) a [hallmark's](Tools/rbk/GLOSSARY.md#rb.hallmark) images locally for use.

[Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) builds container images on Google Cloud Build (GCB) and stores them in Google Artifact Registry (GAR):

- Isolated build environments on Cloud Build, every builder tool image drawn from a captured [reliquary](Tools/rbk/GLOSSARY.md#rb.reliquary)
- Multi-architecture support via `docker buildx` with binfmt emulation
- [SLSA provenance](Tools/rbk/GLOSSARY.md#rb.provenance) attestation and verification
- [Software Bills of Material (SBOM)](Tools/rbk/GLOSSARY.md#rb.sbom) for every build
- Build metadata (the [SBOM](Tools/rbk/GLOSSARY.md#rb.sbom), the build info and the build recipe) kept in an [Ark About Artifact](Tools/rbk/GLOSSARY.md#rb.ark-about-artifact) beside the image
- Upstream base images [captured](Tools/rbk/GLOSSARY.md#rb.capture) into the [depot's](Tools/rbk/GLOSSARY.md#rb.depot) registry as [lodes](Tools/rbk/GLOSSARY.md#rb.lode), so builds do not depend on a third-party registry for their base
- `gcloud` never runs on the [station](Tools/rbk/GLOSSARY.md#rb.station): REST calls via `curl` and `jq` drive all remote operations, and the Google-supplied `gcloud` binary is confined to Cloud Build step containers on the server side

Each build's source context is packaged as an [Ark Pouch Artifact](Tools/rbk/GLOSSARY.md#rb.ark-pouch-artifact), the security boundary between the [station](Tools/rbk/GLOSSARY.md#rb.station) and build infrastructure.

## Crucible

The distinctive case [Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) addresses is *running untrusted code*: third-party tooling, experimental packages, binaries with uncertain [provenance](Tools/rbk/GLOSSARY.md#rb.provenance).
Containers excel at packaging known applications, but running unvetted code poses security risks that ordinary container deployment does not solve.
[Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) assembles a [crucible](Tools/rbk/GLOSSARY.md#rb.crucible) (three cooperating containers where a [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) enforces network policy) without requiring modifications to existing container images.
The [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) runs unmodified, in a network namespace prepared by a privileged [Pentacle Container](Tools/rbk/GLOSSARY.md#rb.pentacle-container), with all egress flowing through the [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) gateway.

The [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container), [Pentacle Container](Tools/rbk/GLOSSARY.md#rb.pentacle-container) and [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) run together as one unit defined by a [nameplate](Tools/rbk/GLOSSARY.md#rb.nameplate).
The [crucible](Tools/rbk/GLOSSARY.md#rb.crucible) is the local safety orchestration, the apparatus that makes running untrusted code practical.
[Charging](Tools/rbk/GLOSSARY.md#rb.charge) starts all three containers; [quenching](Tools/rbk/GLOSSARY.md#rb.quench) stops and cleans them up.

### Nameplate

[Per-Crucible](Tools/rbk/GLOSSARY.md#rb.crucible) configuration tying a [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) and [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) together into a runnable unit.
The [nameplate](Tools/rbk/GLOSSARY.md#rb.nameplate) moniker (e.g. `tadmor`) identifies the unit across all operations.
Each [nameplate](Tools/rbk/GLOSSARY.md#rb.nameplate) declares its [vessel](Tools/rbk/GLOSSARY.md#rb.vessel) selections, [hallmark](Tools/rbk/GLOSSARY.md#rb.hallmark) pins, and the network policy that the [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) enforces.

### Containers

- **[Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container)**: enforces the network policies, via `iptables` and `dnsmasq`.
  The [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) applies two layers of egress policy: DNS-level filtering (only allowed domain names resolve) and IP-level filtering (only allowed CIDR ranges pass).
  A compromised [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) cannot bypass either layer: the [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) is the sole gateway between the [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) and the outside network.
- **[Pentacle Container](Tools/rbk/GLOSSARY.md#rb.pentacle-container)**: establishes the network namespace shared with the [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container).
  The [Pentacle Container](Tools/rbk/GLOSSARY.md#rb.pentacle-container) runs privileged to create the network topology and remains as the namespace anchor.
  Security policies are enforced from the first packet because the [Sentry Container's](Tools/rbk/GLOSSARY.md#rb.sentry-container) rules are already live when the [Pentacle Container](Tools/rbk/GLOSSARY.md#rb.pentacle-container) prepares the namespace the [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) will share.
- **[Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container)**: your workload, running unmodified in a controlled network environment.
  The [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) has no direct network access: all traffic routes through the [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) gateway in a namespace prepared by the [Pentacle Container](Tools/rbk/GLOSSARY.md#rb.pentacle-container).
  Any existing container image can run as a [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) without modification.

### Enclave

The isolated network connecting a [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) to its [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container), the [Bottle Container's](Tools/rbk/GLOSSARY.md#rb.bottle-container) only path to the outside world.
All [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) traffic routes through the [Enclave Network](Tools/rbk/GLOSSARY.md#rb.enclave-network) to the [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) gateway; the [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) has no interface on any other network.
The [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) alone also stands on the [Transit Network](Tools/rbk/GLOSSARY.md#rb.transit-network) (the uplink that reaches the [station](Tools/rbk/GLOSSARY.md#rb.station) and the world beyond), so the [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) is the only container straddling both networks, and everything that leaves the [Enclave Network](Tools/rbk/GLOSSARY.md#rb.enclave-network) crosses its policy.

### Crucible Lifecycle

[Charge](Tools/rbk/GLOSSARY.md#rb.charge) the [crucible](Tools/rbk/GLOSSARY.md#rb.crucible) for a [nameplate](Tools/rbk/GLOSSARY.md#rb.nameplate) to start the [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container), [Pentacle Container](Tools/rbk/GLOSSARY.md#rb.pentacle-container), and [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) together; once the [charge](Tools/rbk/GLOSSARY.md#rb.charge) returns, the [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) is ready for interactive use.
[Rack](Tools/rbk/GLOSSARY.md#rb.rack) the [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) to shell in, [hail](Tools/rbk/GLOSSARY.md#rb.hail) the [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) to inspect the gateway, or [scry](Tools/rbk/GLOSSARY.md#rb.scry) the network to observe traffic across [crucible](Tools/rbk/GLOSSARY.md#rb.crucible) containers.
When finished, [quench](Tools/rbk/GLOSSARY.md#rb.quench) the [crucible](Tools/rbk/GLOSSARY.md#rb.crucible) to stop and clean up all three containers.
To inspect an image's supply chain, [plumb](Tools/rbk/GLOSSARY.md#rb.plumb) its [provenance](Tools/rbk/GLOSSARY.md#rb.provenance): the full view shows the [SBOM](Tools/rbk/GLOSSARY.md#rb.sbom), build info, and Dockerfile; the compact view summarizes its trust posture.

### Reference Nameplates

Shipped [nameplates](Tools/rbk/GLOSSARY.md#rb.nameplate) demonstrating different [crucible](Tools/rbk/GLOSSARY.md#rb.crucible) configurations.
Each pairs a [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) with a [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) [vessel](Tools/rbk/GLOSSARY.md#rb.vessel) and defines the network policy for that deployment target.

- **[ccyolo](Tools/rbk/GLOSSARY.md#rb.ccyolo)**: the Claude Code sandbox, for network-contained AI development.
  Its images are built locally and never in the cloud, so it needs no cloud account, [manor](Tools/rbk/GLOSSARY.md#rb.manor) or [depot](Tools/rbk/GLOSSARY.md#rb.depot).
- **[tadmor](Tools/rbk/GLOSSARY.md#rb.tadmor)**: adversarial testing for daily iteration, the [ifrit](Tools/rbk/GLOSSARY.md#rb.ifrit) under a restrictive allowlist, consuming locally built [hallmarks](Tools/rbk/GLOSSARY.md#rb.hallmark).
- **[moriah](Tools/rbk/GLOSSARY.md#rb.moriah)**: adversarial testing for the airgap supply chain, the same escape attempts as [tadmor](Tools/rbk/GLOSSARY.md#rb.tadmor) against a [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) built end to end on the [airgap](Tools/rbk/GLOSSARY.md#rb.airgap) pool.
- **[srjcl](Tools/rbk/GLOSSARY.md#rb.srjcl)**: a Jupyter notebook server, its egress fenced to Anthropic's API.
- **[pluml](Tools/rbk/GLOSSARY.md#rb.pluml)**: a PlantUML diagram server, its egress disabled.
- **[nineveh](Tools/rbk/GLOSSARY.md#rb.nineveh)**: a Kroki diagram render server for Graphviz, PlantUML and D2, its egress disabled.
- **[fdkyclk](Tools/rbk/GLOSSARY.md#rb.fdkyclk)**: the Keycloak synthetic-federation test identity provider, which proves federated sign-in end to end without a corporate identity tenant.

The [fdkyclk](Tools/rbk/GLOSSARY.md#rb.fdkyclk) identity provider is synthetic, and no security boundary.
Its asserter signing key and client secret are committed in the repository by design, so the federation-admission path is proven deterministically with no human and no corporate tenant.
It is safe only as an isolated local test-bed: no production federation may trust its issuer, reuse its committed key, secret or realm, or drop its `fdkyclk-test-` subject namespacing, since anyone holding the repository can forge its assertions.

<a id="rb.howthisisnormallydone"></a>
## Appendix: How This Is Normally Done

The two controls [Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) provides are not novel: they are what a platform team normally assembles from dedicated infrastructure.
This appendix names that conventional stack, so the comparison stays honest and the trade-off stays legible.

<a id="rb.controlledcontainerbuilds"></a>
### Controlled container builds

Knowing where an image came from, and proving it, is the domain of software supply-chain security.
The stabilized toolchain pairs build provenance ([SLSA](https://slsa.dev)) with cryptographic signing ([Sigstore](https://www.sigstore.dev)/cosign), a [software bill of materials](Tools/rbk/GLOSSARY.md#rb.sbom) ([Syft](https://github.com/anchore/syft)), vulnerability scanning, and deploy-time admission control ([Kyverno](https://kyverno.io), OPA Gatekeeper) that rejects unsigned or unattested images.
Reaching SLSA Build Level 2 with this stack is a matter of weeks; the [foundry](Tools/rbk/GLOSSARY.md#rb.foundry) reaches **Level 3** with none of it resident on the [station](Tools/rbk/GLOSSARY.md#rb.station).

<a id="rb.restrictingaccess"></a>
### Restricting access

Constraining what a workload can reach on the internet is the domain of network egress control.
At the corporate-network tier this is a [secure web gateway](https://www.paloaltonetworks.com/cyberpedia/what-is-secure-web-gateway), increasingly bundled into [SASE](https://www.checkpoint.com/cyber-hub/network-security/what-is-secure-access-service-edge-sase/) alongside a CASB and firewall.
At the container tier it is [Kubernetes NetworkPolicy](https://kubernetes.io/docs/concepts/services-networking/network-policies/), usually upgraded to [Cilium](https://cilium.io/use-cases/egress-gateway/) or Calico for DNS-aware, deny-by-default egress.
That "deny-by-default, allow only where needed" posture is exactly the [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) model.

**Honest scope.** These are multi-tenant corporate systems, centrally administered and kept alive by a standing team.
[Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) puts the same two controls in reach of a small team or a solo developer; it is not a fleet-scale replacement for a secure web gateway or a service mesh, and does not try to be.
The value is the control, at a cost a small team can carry.

## Appendix: Adversarial Test Method

The [crucible's](Tools/rbk/GLOSSARY.md#rb.crucible) containment is validated through coordinated escape testing using two components:

- **[Ifrit](Tools/rbk/GLOSSARY.md#rb.ifrit)**: adversarial attack [vessel](Tools/rbk/GLOSSARY.md#rb.vessel) purpose-built to run inside a [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container), seeking escape.
  The [ifrit](Tools/rbk/GLOSSARY.md#rb.ifrit) carries its own Rust attack binary for raw packet construction, strace (syscall boundary probing), and a minimal footprint. Those tools were chosen to probe every surface the [Sentry Container's](Tools/rbk/GLOSSARY.md#rb.sentry-container) containment exposes.
  Named for the djinn imprisoned in a bottle.
- **[Theurge](Tools/rbk/GLOSSARY.md#rb.theurge)**: test orchestrator running on the host, outside the [crucible](Tools/rbk/GLOSSARY.md#rb.crucible).
  The [theurge](Tools/rbk/GLOSSARY.md#rb.theurge) [charges](Tools/rbk/GLOSSARY.md#rb.charge) a [crucible](Tools/rbk/GLOSSARY.md#rb.crucible) with the [ifrit](Tools/rbk/GLOSSARY.md#rb.ifrit) as its [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container), then dispatches curated, reproducible, version-controlled attack scripts targeting specific surfaces: DNS exfiltration, ICMP covert channels, cloud metadata probing, namespace breakout, and direct IP bypass attempts.
  Each attack runs inside the [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) while the [theurge](Tools/rbk/GLOSSARY.md#rb.theurge) simultaneously observes the [Sentry Container's](Tools/rbk/GLOSSARY.md#rb.sentry-container) network from outside, confirming that blocked traffic is actually blocked, not merely unrequested.

A [sortie](Tools/rbk/GLOSSARY.md#rb.sortie) is one named escape attempt in the [ifrit's](Tools/rbk/GLOSSARY.md#rb.ifrit) repertoire: a single attack vector, carried through end to end, returning its own verdict on whether the [Sentry Container's](Tools/rbk/GLOSSARY.md#rb.sentry-container) containment held.
[Sorties](Tools/rbk/GLOSSARY.md#rb.sortie) are deliberately self-contained and reproducible (one vector apiece, so a verdict names exactly which surface was tried), and run either as the full suite the [theurge](Tools/rbk/GLOSSARY.md#rb.theurge) dispatches, or singly against a [crucible](Tools/rbk/GLOSSARY.md#rb.crucible) already [charged](Tools/rbk/GLOSSARY.md#rb.charge) when one surface is under investigation.

The escape tests were developed through adversarial Claude Code sessions with full visibility into the [Sentry Container's](Tools/rbk/GLOSSARY.md#rb.sentry-container) source, configuration, and the [Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) specification.
The [ifrit](Tools/rbk/GLOSSARY.md#rb.ifrit) [vessel](Tools/rbk/GLOSSARY.md#rb.vessel) is the delivery vehicle; the intelligence came from the authoring process.
Every test that passes is evidence the containment holds, not proof.
The test suite grows as new attack surfaces are identified.

<a id="rb.provenance"></a>
## Appendix: Supply Chain Provenance

Supply chain provenance is a cryptographically signed record of how a container image was produced (what source, what builder, what steps), so that consumers can verify an image came from trusted infrastructure and was not tampered with in transit or at rest.

[Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) achieves [SLSA](https://slsa.dev) v1.0 Build Level 3 for [conjure](Tools/rbk/GLOSSARY.md#rb.conjure) builds, auto-generated by Google Cloud Build.
The [vouch](Tools/rbk/GLOSSARY.md#rb.vouch) step independently verifies each build's DSSE envelope signature against Google's attestor public keys from `projects/verified-builder` KMS, using Python standard library and `openssl` only, with no third-party verifier.

Provenance guarantees are mode-aware:

| [Vessel](Tools/rbk/GLOSSARY.md#rb.vessel) Mode | Trust Basis | [Vouch](Tools/rbk/GLOSSARY.md#rb.vouch) Verdict |
| --- | --- | --- |
| **[conjure](Tools/rbk/GLOSSARY.md#rb.conjure)** | Full SLSA v1.0 Level 3: signed build provenance from GCB | DSSE envelope signature verification |
| **[annex](Tools/rbk/GLOSSARY.md#rb.annex)** | Digest-pin comparison: image in GAR matches pinned upstream reference | Digest-pin match |
| **[graft](Tools/rbk/GLOSSARY.md#rb.graft)** | Locally built and pushed, with no Cloud Build for the image push | `GRAFTED` (explicit no-provenance marker) |

Deliberately excluded: no `slsa-verifier` binary, no `gcloud` CLI on the [station](Tools/rbk/GLOSSARY.md#rb.station), no `jq` in the verification path.
The [vouch](Tools/rbk/GLOSSARY.md#rb.vouch) verifier reconstructs Pre-Authenticated Encoding (PAE), decodes the base64url payload and signature, and verifies via `openssl dgst` against embedded attestor keys, a minimal, auditable trust chain.

<a id="rb.sbom"></a>
## Appendix: Software Bill of Materials

A Software Bill of Materials ([SBOM](Tools/rbk/GLOSSARY.md#rb.sbom)) is a machine-readable inventory of every component inside a container image: every OS package, every library, every binary, with versions.
Without one, a container image is an opaque filesystem whose contents you discover by running it, which is exactly the wrong time to find out it ships a vulnerable dependency.

[Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) generates an [SBOM](Tools/rbk/GLOSSARY.md#rb.sbom) for every build using [Syft](https://github.com/anchore/syft), scanning each per-platform image as the [Ark About Artifact](Tools/rbk/GLOSSARY.md#rb.ark-about-artifact) is assembled.
Each architecture gets its own [SBOM](Tools/rbk/GLOSSARY.md#rb.sbom), kept with the build info and the build recipe in the [hallmark's](Tools/rbk/GLOSSARY.md#rb.hallmark) [Ark About Artifact](Tools/rbk/GLOSSARY.md#rb.ark-about-artifact) in GAR.

An [SBOM](Tools/rbk/GLOSSARY.md#rb.sbom) enables three hygiene practices that opaque images cannot support:

- **CVE triage before deployment**: when a vulnerability is announced, search your [SBOMs](Tools/rbk/GLOSSARY.md#rb.sbom) rather than scanning running containers
- **Pre-deployment audit**: know what you are granting network access to before a [crucible](Tools/rbk/GLOSSARY.md#rb.crucible) is [charged](Tools/rbk/GLOSSARY.md#rb.charge)
- **Build-over-build drift detection**: compare [SBOMs](Tools/rbk/GLOSSARY.md#rb.sbom) across [hallmarks](Tools/rbk/GLOSSARY.md#rb.hallmark) to see what changed between builds

The [plumb](Tools/rbk/GLOSSARY.md#rb.plumb) command surfaces [SBOM](Tools/rbk/GLOSSARY.md#rb.sbom) contents: the full view shows package inventories; the compact view gives a trust-posture summary.

<a id="rb.buildisolation"></a>
## Appendix: Build Isolation

[Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) supports two build egress profiles, [tethered](Tools/rbk/GLOSSARY.md#rb.tethered) and [airgap](Tools/rbk/GLOSSARY.md#rb.airgap), each a worker pool of the [depot](Tools/rbk/GLOSSARY.md#rb.depot).
The [airgap](Tools/rbk/GLOSSARY.md#rb.airgap) pool carries the one setting Google offers to remove a private pool's access to the public internet ([Cloud Build: private pools in a private network](https://docs.cloud.google.com/build/docs/private-pools/use-in-private-network)).
That setting is the whole of the boundary: it shuts the public internet, and leaves Google's own services open.

**What the [airgap](Tools/rbk/GLOSSARY.md#rb.airgap) pool keeps out, and what it does not.** Measured on one depot's pool, none of the addresses outside Google asked of it answered, Docker Hub's own registry among them.
Addresses Google fronts did answer: its storage, its APIs, its registries, names under its Cloud Run, App Engine and Cloud Functions domains, and its mirror of Docker Hub.
A build step there read a public object from another owner's bucket, and so did a `RUN` instruction of a Dockerfile built there; Google's storage answered a request carrying data toward a bucket that does not exist with its own `NoSuchBucket` error.
Whether data can be written out through a Google service is not known: no write to a bucket outside the [depot](Tools/rbk/GLOSSARY.md#rb.depot) was tried.
Google names the service perimeter, not the pool's setting, as the guard against data exfiltration ([Cloud Build: private pools in a private network](https://docs.cloud.google.com/build/docs/private-pools/use-in-private-network)), and [Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) builds no perimeter (see "VPC Service Controls" under "Appendix: Roadmap").

**What enters a build, and by what road.** A build on the [airgap](Tools/rbk/GLOSSARY.md#rb.airgap) pool takes its images from the [depot](Tools/rbk/GLOSSARY.md#rb.depot): when measured, every step image, the build context and the base of an airgap build came from the [depot's](Tools/rbk/GLOSSARY.md#rb.depot) registry, and a container builder created from a copy held there started on the pool.
Builder tool images are [captured](Tools/rbk/GLOSSARY.md#rb.capture) as a co-versioned [lode](Tools/rbk/GLOSSARY.md#rb.lode), the [reliquary](Tools/rbk/GLOSSARY.md#rb.reliquary), and pinned by digest for every later build, the container builder among them.
That is a rule of [Recipe Bottle's](Tools/rbk/GLOSSARY.md#rb.recipebottle) own steps, not of the pool.
The worker starts each build holding images Google placed there, and Cloud Build checks Google's mirror for an image asked for by its Docker Hub name ([Artifact Registry: cached Docker Hub images](https://docs.cloud.google.com/artifact-registry/docs/pull-cached-dockerhub-images)).
When measured, such an image came in through the worker's Docker daemon whenever the mirror held it, and that pull left no audit entry in the [depot's](Tools/rbk/GLOSSARY.md#rb.depot) registry; inside a container builder the same name was asked of Docker Hub directly, and failed.

**What the [airgap](Tools/rbk/GLOSSARY.md#rb.airgap) pool does not govern: the base image contents.** Base images like `debian-slim` were themselves built with full internet access: `apt-get install` already ran inside them.
The pool's setting governs what *your* build steps can reach, never what the base images hold.
Base images are vetted separately: digest-pinned at [capture](Tools/rbk/GLOSSARY.md#rb.capture) time and held as [lodes](Tools/rbk/GLOSSARY.md#rb.lode) in the [depot's](Tools/rbk/GLOSSARY.md#rb.depot) registry.
A [tethered](Tools/rbk/GLOSSARY.md#rb.tethered) build of the base image followed by a build of your application on the [airgap](Tools/rbk/GLOSSARY.md#rb.airgap) pool is the expected pattern: the base image is a known input, captured before your own layers are built.

**Regulatory alignment.** Whether a build on the [airgap](Tools/rbk/GLOSSARY.md#rb.airgap) pool evidences any framework's control (FedRAMP, SOC 2, SLSA) is not known: no assessment has been made.

<a id="rb.eventualconsistency"></a>
## Appendix: Eventual Consistency and the Missing Completion Contract

[Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) is built on cloud APIs, and cloud APIs are *eventually consistent*: when you mutate state (grant a role, delete a [service account](Tools/rbk/GLOSSARY.md#rb.mantle), link billing), the change does not take effect everywhere at once.
It propagates across replicas over seconds, occasionally minutes.
For systems that are read on essentially every API call across the globe, choosing fast, always-available reads over instantly-consistent ones is a defensible engineering tradeoff, and we grant it without complaint.

The defensible part is the consistency *model*.
The indefensible part is what the term quietly omits: a **completion contract**.
When a mutating call returns, it tells you nothing about whether the work is finished; there is no terminal-state signal you can poll to learn that the change has settled.
This is not a law of physics.
The pattern for providing it is well understood and widely shipped: Google's own API design guidelines define long-running operations with a `done` flag and a terminal state, and Azure's Resource Manager specifies an async-operation contract end to end.
The giants deliver it excellently in places, and then withhold it on exactly the operations that race: IAM propagation, billing linkage, identity lifecycle.
The capability exists; it is selectively absent where it would matter most.

Without a completion contract, every consumer independently reinvents the same retry-poll-tolerate scaffolding to compensate.
The honest version of that scaffolding polls for an *observable terminal state*; the dishonest version, which the gap quietly encourages, is a blind `sleep N`, a guessed magic number standing in for a signal that should have existed.
[Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) holds the honest line where it can: it polls for the real state, requires *consecutive* confirming reads before believing a transition (debouncing the flap rather than trusting the first answer), and bounds every wait with a timeout so a never-settling operation fails loudly instead of hanging.

The sharpest instance is service-account deletion.
The delete returns an empty success with no operation handle, and the account is not actually removed: it is *soft-deleted*, recoverable for thirty days.
So even the simplest question, "is it gone; can I reuse the name?", has no clean answer: a read of the just-deleted account flaps between "present" and "absent" across replicas while the tombstone propagates, and no API will tell you when the name is safe to reuse.
[Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) copes by treating a deleted service account as durably gone only after several consecutive "not found" reads; the ["already exists" after a delete](Tools/rbk/GLOSSARY.md#rb.staledeleteread) diagnostic, at the end of this appendix, gives the symptom this produces.

Plainly: this is not a hard distributed-systems problem.
It is a completion contract the vendors chose not to provide, dressed in distributed-systems vocabulary.
"Eventual consistency" accurately describes the read path; here it is also a polite way of saying *we will not tell you when we are finished*.
We depend on Google Cloud and expect to keep depending on it. Building atop eventually-consistent APIs with no completion contract is still crappy engineering on the vendor's part, on exactly the surfaces where getting it right would cost them nothing in their consistency model.

<a id="rb.staledeleteread"></a>
### "Already Exists" After a Delete

An operation that fails with "already exists" immediately after you deleted a same-named service account is almost always meeting the read flap described above, not leftover local state.
Wait a few seconds and retry rather than hunting for a stale resource.
A deleted [depot](Tools/rbk/GLOSSARY.md#rb.depot) project is another matter: it stands in a thirty-day pending deletion, so choose a new depot moniker rather than wait.

<a id="rb.disappearingupstream"></a>
## Appendix: Registry Churn and Disappearing Upstream Images

The [foundry](Tools/rbk/GLOSSARY.md#rb.foundry) builds on images pulled from upstream registries.
Most are durable: an image pinned by digest stays fetchable, and a published checksum lets you re-verify the bytes later.
Some are not.
The sharpest case we have hit is Quay's `quay.io/podman/machine-os` family, the disk images a `podman machine` boots: Quay churns them rapidly (new images every few hours, retention measured in days), so a reference that resolved this morning can be gone by tomorrow.
For Quay's own use that is fine, and we grant it; for anyone who needs a *reproducible* build it is a trap.
The indefensible part is not the churn but what comes with it: no durable reference.
Quay retains no digest you can pin and publishes no checksum to verify against later, so a pinned build does not fail loudly when its base ages out; it breaks asynchronously, downstream, on someone else's clock.
That is not hypothetical; it is the failure that motivated this work.

The response is the **[lode](Tools/rbk/GLOSSARY.md#rb.lode)**: a project-owned copy captured once into the [depot's](Tools/rbk/GLOSSARY.md#rb.depot) own registry, so the bytes a build depends on cannot be pulled out from under it.
Recipe Bottle grades its confidence honestly rather than uniformly: where the upstream is durable a [lode](Tools/rbk/GLOSSARY.md#rb.lode) is *verified-against-published*, its bytes still re-checkable against the source; where it is not (as with the podman machine-os images), the [lode](Tools/rbk/GLOSSARY.md#rb.lode) carries the weaker but honest grade *recorded-at-acquisition*, attesting the exact digest captured and claiming nothing beyond it, because the upstream permits nothing beyond it.
A registry that ships images with no durable reference has decided reproducibility is not its concern; holding our own copy, and grading our confidence in it honestly, is the only sound way to build on an upstream that will not hold still.

<a id="rb.roadmap"></a>
## Appendix: Roadmap

The following features are not yet implemented but are under consideration:

- <a id="rb.awsnativebuilder"></a>**AWS-Native Builder** - A second [foundry](Tools/rbk/GLOSSARY.md#rb.foundry) realized on AWS, with CodeBuild and ECR standing where Cloud Build and Artifact Registry stand today and the same roles and admission verbs on AWS primitives; variations from the Google backend are expected, build provenance among them.
- <a id="rb.crucibleconduit"></a>**Crucible Conduit for Cloud Services** - An encrypted tunnel, its local end a dedicated vessel rather than the [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container), that lets [Bottle Containers](Tools/rbk/GLOSSARY.md#rb.bottle-container) reach cloud AI services (AWS Bedrock, Vertex AI, Azure OpenAI) without listing floating cloud IP ranges in the CIDR allowlist.
- <a id="rb.bottlecredentialcustody"></a>**Bottle Credential Custody** - Move the service secrets a [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) workload uses (cloud API keys, IAM keys, SSH keys) off the [station](Tools/rbk/GLOSSARY.md#rb.station) and into the [Bottle Container](Tools/rbk/GLOSSARY.md#rb.bottle-container) itself, so a compromised [station](Tools/rbk/GLOSSARY.md#rb.station), holding only permission to [charge](Tools/rbk/GLOSSARY.md#rb.charge), cannot leak them.
- <a id="rb.vpcservicecontrols"></a>**VPC Service Controls** - A Google Cloud service perimeter around the [depot](Tools/rbk/GLOSSARY.md#rb.depot) project, which Google names as the guard against data exfiltration ([Cloud Build: private pools in a private network](https://docs.cloud.google.com/build/docs/private-pools/use-in-private-network)); Google's mirror of Docker Hub stands outside a perimeter unless an egress rule opens it ([Artifact Registry: securing with VPC Service Controls](https://docs.cloud.google.com/artifact-registry/docs/securing-with-vpc-sc)). [Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle) builds none today.
- <a id="rb.cosignsigning"></a>**Cosign Container Signing** - Cryptographic image signatures independent of registry trust.
- <a id="rb.cdnawareipgating"></a>**CDN-Aware IP Gating** - Precise IP-level gating for allowed domains served by shared CDN address ranges (e.g. Cloudflare), where the [Sentry Container's](Tools/rbk/GLOSSARY.md#rb.sentry-container) CIDR allowlist is necessarily coarse.
- <a id="rb.podmansupport"></a>**Podman Support** - Podman as an alternative container runtime to Docker.
- <a id="rb.crucibletocrucible"></a>**Crucible-to-Crucible Networking** - A direct network path between the [Bottle Containers](Tools/rbk/GLOSSARY.md#rb.bottle-container) of different Crucibles, which today cannot reach each other's published entry ports.

## Appendix: Reference Project

This repository is the reference implementation of [Recipe Bottle](Tools/rbk/GLOSSARY.md#rb.recipebottle).
The annotated tree below maps its files to the concepts defined above.

| Path | Description |
| --- | --- |
| `Project Root/` |  |
| `├── CLAUDE.md` | [Claude Code](https://claude.com/claude-code) context for sessions working in this tree |
| `├── tt/` | [Tabtargets](Tools/rbk/GLOSSARY.md#rb.tabtarget): `tt/rbw-<TAB>` for all operations |
| `├── Tools/` |  |
| `│   ├── buk/` | Bash Utility Kit: portable CLI infrastructure |
| `│   └── rbk/` | Recipe Bottle Kit: domain logic, with the project's glossary, `GLOSSARY.md` |
| `└── rbmm_moorings/` | Consumer config root: [BURC](Tools/rbk/GLOSSARY.md#rb.burc) + Recipe Bottle [regimes](Tools/rbk/GLOSSARY.md#rb.regime) + [vessels](Tools/rbk/GLOSSARY.md#rb.vessel) |
| `    ├── burc.env` | [BURC](Tools/rbk/GLOSSARY.md#rb.burc): project structure (tabtarget, tools, temp/output dirs) |
| `    ├── rbrp.env` | [RBRP Regime](Tools/rbk/GLOSSARY.md#rb.rbrp-regime): [manor](Tools/rbk/GLOSSARY.md#rb.manor) identity (billing account, OAuth client, [payor](Tools/rbk/GLOSSARY.md#rb.payor) email) |
| `    ├── rbrr.env` | [RBRR Regime](Tools/rbk/GLOSSARY.md#rb.rbrr-regime): repository-wide configuration shared across all operations |
| `    ├── rbrd.env` | [RBRD Regime](Tools/rbk/GLOSSARY.md#rb.rbrd-regime): [depot](Tools/rbk/GLOSSARY.md#rb.depot) identity (frozen at [levy](Tools/rbk/GLOSSARY.md#rb.levy)) |
| `    ├── rbrw.env` | [RBRW Regime](Tools/rbk/GLOSSARY.md#rb.rbrw-regime): [manor](Tools/rbk/GLOSSARY.md#rb.manor) workforce-pool record |
| `    ├── rbmf_foedera/` | [Foedus](Tools/rbk/GLOSSARY.md#rb.foedus) library: one trust per subdirectory |
| `    │   ├── rbef_entrada/` | [RBRF Regime](Tools/rbk/GLOSSARY.md#rb.rbrf-regime): Microsoft Entra [foedus](Tools/rbk/GLOSSARY.md#rb.foedus) |
| `    │   └── rbef_keycloak/` | [RBRF Regime](Tools/rbk/GLOSSARY.md#rb.rbrf-regime): [fdkyclk](Tools/rbk/GLOSSARY.md#rb.fdkyclk) synthetic-test [foedus](Tools/rbk/GLOSSARY.md#rb.foedus) |
| `    ├── rben_ccyolo/` | [Nameplate](Tools/rbk/GLOSSARY.md#rb.nameplate): [ccyolo](Tools/rbk/GLOSSARY.md#rb.ccyolo) Claude Code sandbox |
| `    │   └── rbrn.env` | [RBRN Regime](Tools/rbk/GLOSSARY.md#rb.rbrn-regime): [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) + Claude Code, Anthropic allowlist |
| `    ├── rben_tadmor/` | [Nameplate](Tools/rbk/GLOSSARY.md#rb.nameplate): [tadmor](Tools/rbk/GLOSSARY.md#rb.tadmor) adversarial testing |
| `    │   └── rbrn.env` | [RBRN Regime](Tools/rbk/GLOSSARY.md#rb.rbrn-regime): [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) + [ifrit](Tools/rbk/GLOSSARY.md#rb.ifrit), restrictive allowlist |
| `    ├── rben_moriah/` | [Nameplate](Tools/rbk/GLOSSARY.md#rb.nameplate): [moriah](Tools/rbk/GLOSSARY.md#rb.moriah) airgap-built adversarial testing |
| `    │   └── rbrn.env` | [RBRN Regime](Tools/rbk/GLOSSARY.md#rb.rbrn-regime): [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) + [ifrit](Tools/rbk/GLOSSARY.md#rb.ifrit), restrictive allowlist |
| `    ├── rben_srjcl/` | [Nameplate](Tools/rbk/GLOSSARY.md#rb.nameplate): Jupyter notebook |
| `    │   └── rbrn.env` | [RBRN Regime](Tools/rbk/GLOSSARY.md#rb.rbrn-regime): [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) + Jupyter, Anthropic API allowlist |
| `    ├── rben_pluml/` | [Nameplate](Tools/rbk/GLOSSARY.md#rb.nameplate): PlantUML diagram server |
| `    │   └── rbrn.env` | [RBRN Regime](Tools/rbk/GLOSSARY.md#rb.rbrn-regime): [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) + PlantUML, no-egress allowlist |
| `    ├── rben_nineveh/` | [Nameplate](Tools/rbk/GLOSSARY.md#rb.nameplate): [nineveh](Tools/rbk/GLOSSARY.md#rb.nineveh) Kroki render server |
| `    │   └── rbrn.env` | [RBRN Regime](Tools/rbk/GLOSSARY.md#rb.rbrn-regime): [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) + Kroki, no-egress allowlist |
| `    ├── rben_fdkyclk/` | [Nameplate](Tools/rbk/GLOSSARY.md#rb.nameplate): [fdkyclk](Tools/rbk/GLOSSARY.md#rb.fdkyclk) Keycloak test IdP |
| `    │   └── rbrn.env` | [RBRN Regime](Tools/rbk/GLOSSARY.md#rb.rbrn-regime): [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) + Keycloak, no-egress, [station](Tools/rbk/GLOSSARY.md#rb.station) entry |
| `    └── rbmv_vessels/` | [Vessel](Tools/rbk/GLOSSARY.md#rb.vessel) definitions |
| `        ├── common-sentry-context/` | Shared [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) and [Pentacle Container](Tools/rbk/GLOSSARY.md#rb.pentacle-container) build context |
| `        │   ├── Dockerfile` | debian-slim + iptables + dnsmasq |
| `        │   ├── rbjs_sentry.sh` | [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) runtime: policy engine |
| `        │   └── rbjp_pentacle.sh` | [Pentacle Container](Tools/rbk/GLOSSARY.md#rb.pentacle-container) runtime: namespace setup |
| `        ├── rbev_sentry_deb_tether/` | [conjure](Tools/rbk/GLOSSARY.md#rb.conjure): [Sentry Container](Tools/rbk/GLOSSARY.md#rb.sentry-container) (tethered) |
| `        │   └── rbrv.env` | [RBRV Regime](Tools/rbk/GLOSSARY.md#rb.rbrv-regime): [conjure](Tools/rbk/GLOSSARY.md#rb.conjure) mode, tether egress |
| `        ├── rbev_bottle_ccyolo/` | [conjure](Tools/rbk/GLOSSARY.md#rb.conjure): [ccyolo](Tools/rbk/GLOSSARY.md#rb.ccyolo) Claude Code sandbox |
| `        │   ├── build-context/` | Dockerfile + entrypoint: Claude Code + SSH entry |
| `        │   └── rbrv.env` | [RBRV Regime](Tools/rbk/GLOSSARY.md#rb.rbrv-regime): [conjure](Tools/rbk/GLOSSARY.md#rb.conjure) mode |
| `        ├── rbti0/` | Shared [ifrit](Tools/rbk/GLOSSARY.md#rb.ifrit) build context (tether + airgap variants) |
| `        │   ├── Dockerfile.tether` | Rust binary + network attack tools (tether build) |
| `        │   ├── Dockerfile.airgap` | Same image built `FROM` the forge's [hallmark](Tools/rbk/GLOSSARY.md#rb.hallmark) in the [depot](Tools/rbk/GLOSSARY.md#rb.depot) ([airgap](Tools/rbk/GLOSSARY.md#rb.airgap) build) |
| `        │   ├── Cargo.toml` | Ifrit crate manifest |
| `        │   └── src/` | [Ifrit](Tools/rbk/GLOSSARY.md#rb.ifrit) attack-binary source |
| `        ├── common-ifrit-forge-context/` | Build context for the [ifrit](Tools/rbk/GLOSSARY.md#rb.ifrit) forge: warms cargo cache + pre-stages apt deps |
| `        │   └── Dockerfile` | Forge image; consumed by `Dockerfile.airgap` as its base |
| `        ├── rbev_bottle_ifrit_tether/` | [conjure](Tools/rbk/GLOSSARY.md#rb.conjure) (tether): [ifrit](Tools/rbk/GLOSSARY.md#rb.ifrit) attack binary |
| `        │   └── rbrv.env` | [RBRV Regime](Tools/rbk/GLOSSARY.md#rb.rbrv-regime): [conjure](Tools/rbk/GLOSSARY.md#rb.conjure) mode, tether egress |
| `        ├── rbev_bottle_ifrit_airgap/` | [conjure](Tools/rbk/GLOSSARY.md#rb.conjure) (airgap): [ifrit](Tools/rbk/GLOSSARY.md#rb.ifrit) attack binary, [ordained](Tools/rbk/GLOSSARY.md#rb.ordain) `FROM` the forge's [hallmark](Tools/rbk/GLOSSARY.md#rb.hallmark) |
| `        │   └── rbrv.env` | [RBRV Regime](Tools/rbk/GLOSSARY.md#rb.rbrv-regime): [conjure](Tools/rbk/GLOSSARY.md#rb.conjure) mode, airgap egress |
| `        ├── rbev_bottle_ifrit_forge/` | [conjure](Tools/rbk/GLOSSARY.md#rb.conjure) (tether): build-time forge fixture for the airgap [ifrit](Tools/rbk/GLOSSARY.md#rb.ifrit) |
| `        │   └── rbrv.env` | [RBRV Regime](Tools/rbk/GLOSSARY.md#rb.rbrv-regime): [conjure](Tools/rbk/GLOSSARY.md#rb.conjure) mode, tether egress |
| `        ├── rbev_bottle_plantuml/` | [annex](Tools/rbk/GLOSSARY.md#rb.annex): upstream image pinned by digest |
| `        │   └── rbrv.env` | [RBRV Regime](Tools/rbk/GLOSSARY.md#rb.rbrv-regime): [annex](Tools/rbk/GLOSSARY.md#rb.annex) mode, digest reference |
| `        ├── rbev_bottle_kroki/` | [annex](Tools/rbk/GLOSSARY.md#rb.annex): Kroki render server for [nineveh](Tools/rbk/GLOSSARY.md#rb.nineveh) |
| `        │   └── rbrv.env` | [RBRV Regime](Tools/rbk/GLOSSARY.md#rb.rbrv-regime): [annex](Tools/rbk/GLOSSARY.md#rb.annex) mode, digest reference |
| `        ├── rbev_bottle_fdkyclk/` | [conjure](Tools/rbk/GLOSSARY.md#rb.conjure): Keycloak test IdP for [fdkyclk](Tools/rbk/GLOSSARY.md#rb.fdkyclk) |
| `        │   └── rbrv.env` | [RBRV Regime](Tools/rbk/GLOSSARY.md#rb.rbrv-regime): [conjure](Tools/rbk/GLOSSARY.md#rb.conjure) mode |
| `        ├── rbev_bottle_anthropic_jupyter/` | [conjure](Tools/rbk/GLOSSARY.md#rb.conjure): Jupyter notebook server |
| `        │   └── rbrv.env` | [RBRV Regime](Tools/rbk/GLOSSARY.md#rb.rbrv-regime): [conjure](Tools/rbk/GLOSSARY.md#rb.conjure) mode |
| `        ├── rbev_graft_demo/` | [graft](Tools/rbk/GLOSSARY.md#rb.graft): teaching vessel for the graft onboarding track |
| `        │   └── rbrv.env` | [RBRV Regime](Tools/rbk/GLOSSARY.md#rb.rbrv-regime): [graft](Tools/rbk/GLOSSARY.md#rb.graft) mode |
| `        └── rbev_busybox/` | [conjure](Tools/rbk/GLOSSARY.md#rb.conjure): small proof vessel for cheap build checks |

## License

Copyright 2026 Scale Invariant, Inc.

Licensed under the Apache License, Version 2.0.

## Glossary

Every term this file links is defined in the project's glossary, `Tools/rbk/GLOSSARY.md`, in alphabetical order.
