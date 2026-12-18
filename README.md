# <a id="rb.recipebottle"></a>Recipe Bottle

Containers give you control over what runs.
Getting that control to hold at the *edges* ([knowing where an image actually came from](#rb.controlledcontainerbuilds), and [constraining what it can reach once it runs](#rb.restrictingaccess)) is normally a standing job for a platform team.

[Recipe Bottle](#rb.recipebottle) collapses that cost.
It's a set of bash scripts with a deliberately tiny dependency surface: running it needs only `bash 3.2`, `curl`, `openssl`, `jq`, and a handful of standard tools (no Python runtime, no language package manager, no `gcloud` CLI), so there is nothing language-specific to install and almost nothing of its own to audit, patch, or trust.
A small team can stand up a hardened build pipeline and a sandboxed runtime without one; after initial setup, every cloud API call is `openssl` + `curl`.

It extends a container's control to its two edges:

- **[Foundry](#rb.foundry)**: *where images come from.* Orchestrates Google Cloud Build to produce multiplatform images (x86 + ARM) with verifiable [SLSA provenance](#rb.provenance), serves them from a role-managed private cloud registry, and can build on the [airgap](#rb.airgap) pool, from which none of the addresses outside Google asked of it answered when measured, though Google's own services did (see [build isolation](#rb.buildisolation)).
- **[Crucible](#rb.crucible)**: *what images can reach.* Runs untrusted containers, even images pulled unmodified "in the wild", behind enforced network isolation: DNS and IP filtering that a compromised workload cannot bypass.

The two compose, but neither requires the other.

> [!IMPORTANT]
> **Early-stage project. Security review is welcome in both domains.** The [foundry's](#rb.foundry) Cloud Build configuration (including the [SLSA](#rb.provenance) attestation chain, [build isolation](#rb.buildisolation), and digest-pinned toolchains) has not yet had broad independent review.
> The [crucible](#rb.crucible) runtime containment, a multi-container apparatus where the workload runs unprivileged in a network namespace it does not control, has also not had broad review, particularly the network isolation rules, privileged namespace setup, and egress enforcement.
> If you evaluate or deploy this, you are contributing to its hardening.
> Security-focused contributors and responsible disclosure are especially valued.

**Host platform scope.** [Recipe Bottle](#rb.recipebottle) is release-qualified on Linux and macOS with Docker.
Windows host support works and is exercised in testing, but is not yet part of the release-qualification baseline; treat it as supported-experimental for now.

**Project page**: [scaleinv.github.io/recipebottle](https://scaleinv.github.io/recipebottle)

<p align="center"><img src="diagrams/rbm0/rbm-abstract-drawio.svg" alt="Recipe Bottle architecture diagram" width="720"></p>

## Environment

### Supported Platforms

[Recipe Bottle's](#rb.recipebottle) [crucible](#rb.crucible) runtime is qualified for release against **Docker** as the container runtime, on two host families:

- **Linux host**: native Docker Engine (Docker CE / `docker.io`) running directly on the host kernel; no VM. Tested on Ubuntu LTS with cgroup v2 and a 6.x kernel.
- **macOS host**: Docker Desktop for Mac on a supported macOS release. Apple Silicon hosts use the Apple Virtualization framework or Docker VMM hypervisor backend.

Windows host support works ([Recipe Bottle](#rb.recipebottle) runs on Windows via Docker Desktop) but is not yet part of the release-qualification baseline; treat it as supported-experimental pending a green Windows test pass.
Podman support is architecturally accommodated by the spec but deferred; see [Podman Support](#rb.podmansupport).

One dependency note for evaluators: [Recipe Bottle's](#rb.recipebottle) regression and adversarial test suites, including the [theurge](#rb.theurge) orchestrator, are written in Rust.
Validating the [crucible's](#rb.crucible) containment yourself, or contributing, additionally needs `rustup` carrying the Rust channel the root `rust-toolchain.toml` pins, since the [theurge](#rb.theurge) doors name that channel to cargo; running Recipe Bottle does not.

### Regimes and Tabtargets

All configuration flows through [regimes](#rb.regime): structured `.env` files with typed validation, each with its own render and validate commands.
Some regimes are committed in the repo: [vessel](#rb.vessel) definitions ([RBRV](#rb.rbrv)), [nameplate](#rb.nameplate) configurations ([RBRN](#rb.rbrn)), [depot](#rb.depot) identity ([RBRD](#rb.rbrd)), repository-wide settings ([RBRR](#rb.rbrr)), [payor](#rb.payor) identity ([RBRP](#rb.rbrp)), the [manor's](#rb.manor) workforce-pool record ([RBRW](#rb.rbrw)), and [per-Foedus](#rb.foedus) federation trust ([RBRF](#rb.rbrf)).
Others live on the filesystem outside revision control: [payor](#rb.payor) OAuth credentials ([RBRO](#rb.rbro)) and [station](#rb.station) paths ([BURS](#rb.burs)).

Every operation is launched through a [tabtarget](#rb.tabtarget), a shell script in the `tt/` directory.
The critical property: tab completion finds the command you want.
Type `tt/rbw-<TAB>` and the shell narrows to all [Recipe Bottle](#rb.recipebottle) operations; type `tt/rbw-f<TAB>` to see just the [foundry](#rb.foundry) build and [hallmark](#rb.hallmark) commands.
Each [tabtarget](#rb.tabtarget) is named `{colophon}.{frontispiece}[.{imprint}].sh`: the colophon routes to the right module, the frontispiece tells you what it does, and an optional imprint names the target it acts on.
Each [tabtarget](#rb.tabtarget) moves to the root of your clone before it runs, so it runs alike from any directory, and resolves the paths it reads from that root, your [station](#rb.station) file beside the clone among them.
The plain commands the onboarding tracks give, and any file path you hand a [tabtarget](#rb.tabtarget), are written from that root too, so run everything from the root of your clone, as `tt/...`.

<a id="rb.log"></a>
A [tabtarget](#rb.tabtarget) that logs writes three [log](#rb.log) files to the directory named by `BURS_LOG_DIR` in your [BURS](#rb.burs) station file: a stable-name file overwritten by every dispatch, a per-command file overwritten by the next run of the same command (tools like SlickEdit sense diffs between executions), and a timestamped historical file that is never overwritten, the one to read.
Disk space is cheap, so commands keep a [log](#rb.log) by default and the diagnostic evidence is there when something fails.
A few commands are marked to keep no [log](#rb.log), each for its own reason: those that can run before a [station](#rb.station) file stands, the install that ingests the client secret file, the SSH door that needs its terminal, and the [nameplate](#rb.nameplate) listing, held not worth a [log](#rb.log).
A command that handles a secret and bears no mark keeps a [log](#rb.log).
The onboarding tracks keep none, their teaching output being ephemeral; the guides `rbw-gPO`, `rbw-gPE`, `rbw-gPF` and `rbw-gPQ` do.

<a id="rb.transcript"></a>
A [transcript](#rb.transcript) is a single file capturing key decision points and state transitions within a [tabtarget's](#rb.tabtarget) execution.
Where [logs](#rb.log) preserve full terminal output, a [transcript](#rb.transcript) records the structured progress of sophisticated orchestration commands; it is the first thing to read when debugging a multi-step failure.

<a id="rb.output"></a>
The [output](#rb.output) directory is a fixed-path staging area for each [tabtarget](#rb.tabtarget) run: at the start of a dispatch the previous run's outputs move aside into a sibling `previous/` directory, so one prior run's artifacts survive.
Commands that produce artifacts write them here.
Concurrent bash sessions share this path, so parallel commands can overwrite each other's [output](#rb.output).

To begin, run the onboarding walkthrough:

```
tt/rbw-o.ONBOARDING.sh
```

## Foundry

<a id="rb.foundry"></a>
**Foundry**

Recipe Bottle's remote build orchestration system for producing, attesting, and distributing container images via Google Cloud Build and Google Artifact Registry.
The [foundry](#rb.foundry) encompasses [RB Depots](#rb.depot), [vessels](#rb.vessel), and [hallmark](#rb.hallmark) tracking.
Three vessel modes determine how images enter the [depot](#rb.depot): conjure (build from source with SLSA provenance, with or without public egress as each vessel elects), annex (digest-pinned upstream mirror), and graft (local push).
Peer to [crucible](#rb.crucible), which handles local runtime containment.

The [foundry](#rb.foundry) orchestrates Google Cloud Build to produce container images with [SLSA](#rb.provenance) attestation, software bills of material, multi-architecture builds, and digest-pinned toolchains, so every image has a verifiable origin story.
Builds can run on the [airgap](#rb.airgap) pool (see [build isolation](#rb.buildisolation)), and a build there draws every base image from a copy captured into the project-owned [depot](#rb.depot) registry, the preflight refusing a base the registry holds no copy of.

### Depot

The facility where container images are built and stored. It has its own GCP project with an artifact registry and two build worker pools, funded under the [manor's](#rb.manor) billing account.
The [payor](#rb.payor) [levies](#rb.levy) a [depot](#rb.depot), and the [governor](#rb.governor) administers access to it.
Each [depot](#rb.depot) operates as an independent supply-chain boundary with its own credentials, builds, and registry.

Each [depot](#rb.depot) supports two build egress profiles:

<a id="rb.tethered"></a>
**Tethered**

The build worker pool of a [depot](#rb.depot) whose configuration carries no egress option, and the build egress mode a [vessel](#rb.vessel) names to build there.
Google states that a private pool configured without that option has public egress enabled ([Cloud Build: private pool config file schema](https://docs.cloud.google.com/build/docs/private-pools/private-pool-config-file-schema)).
A build there can fetch from the internet as well as from the depot's registry: a base image comes from a [lode](#rb.lode) where its [vessel](#rb.vessel) anchors one, and from its upstream registry at build time where the anchor stands empty.
Every capture of a [lode](#rb.lode) runs here.
What a build on this pool can reach has not been measured.

<a id="rb.airgap"></a>
**Airgap**

The build worker pool of a [depot](#rb.depot) whose configuration sets `egressOption` to `NO_PUBLIC_EGRESS`, and the build egress mode a [vessel](#rb.vessel) names to build there.
Google states that the setting removes the pool's access to the public internet ([Cloud Build: private pools in a private network](https://docs.cloud.google.com/build/docs/private-pools/use-in-private-network)), and its pages name no Google service the pool still reaches.
Measured on one depot's pool, none of the addresses outside Google asked of it answered, Docker Hub's own registry among them, while these addresses Google fronts did: its storage, its APIs, its registries, names under its Cloud Run, App Engine and Cloud Functions domains, and its mirror of Docker Hub, which served an image manifest over plain HTTPS.
In the same measurement a build step there read a public object from another owner's bucket, and so did a `RUN` instruction of a Dockerfile built there.
Not known: whether data can be written out through a Google service, and by which road the pool reaches Google.
Every [vouch](#rb.vouch) runs here, and so does each [ordain](#rb.ordain) whose [vessel](#rb.vessel) names it.

See [Build Isolation](#rb.buildisolation) for what each profile keeps out and what it does not.

### Manor

The [payor's](#rb.payor) administrative seat. It holds the billing account and the OAuth client.
[Depot](#rb.depot) projects are created and funded under the [manor's](#rb.manor) authority.
The [manor](#rb.manor) has its own GCP project, distinct from any [depot](#rb.depot) project.
From the [manor](#rb.manor) the [payor](#rb.payor) [instaurates](#rb.instaurate) the identity substrate (the one organization-level workforce pool that every [depot's](#rb.depot) federated sign-in trusts) and [affiances](#rb.affiance) each external identity provider as a [foedus](#rb.foedus) beneath it; the [manor](#rb.manor) also homes the [terrier](#rb.terrier) that records which [citizens](#rb.citizen) hold which [mantles](#rb.mantle).

### Payor

[Establishes](#rb.establish) a [manor](#rb.manor) and funds [depot](#rb.depot) projects through it; authenticates via OAuth.
The [payor](#rb.payor) is the only role requiring manual Google Cloud Console interaction: [establishing](#rb.establish) the [manor](#rb.manor), configuring OAuth, and [installing](#rb.install) credentials via browser flow.
All other roles are [mantles](#rb.mantle) worn by federated [citizens](#rb.citizen): the [payor](#rb.payor) founds the identity trust they sign in against and [girds](#rb.gird) the first [governor](#rb.governor).

### Governor

Administers a [depot](#rb.depot): admits operators and manages access.
The [governor](#rb.governor) is a [mantle](#rb.mantle): a federated [citizen](#rb.citizen) wears it, [girded](#rb.gird) by the [payor](#rb.payor) as the [depot's](#rb.depot) founding act or [brevetted](#rb.brevet) by a standing governor thereafter.
The [governor](#rb.governor) [brevets](#rb.brevet) [citizens](#rb.citizen) onto [governor](#rb.governor), [director](#rb.director) and [retriever](#rb.retriever) [mantles](#rb.mantle), [unseats](#rb.unseat) a [mantle](#rb.mantle) no longer needed, [attaints](#rb.attaint) a [citizen](#rb.citizen) entirely, and [rehearses](#rb.rehearse) the [terrier](#rb.terrier) roster.

### Director

Builds and publishes [vessel](#rb.vessel) images into a [depot](#rb.depot).
Each [director](#rb.director) credential is scoped to one [depot](#rb.depot).
The [director](#rb.director) manages the image lifecycle: [ordain](#rb.ordain) a [hallmark](#rb.hallmark), [vouch](#rb.vouch) the [provenance](#rb.provenance) of any still pending, [rekon](#rb.rekon) a [hallmark's](#rb.hallmark) registry presence, [wrest](#rb.wrest) a specific image directly, [abjure](#rb.abjure) superseded artifacts, and [jettison](#rb.jettison) individual tags.

### Retriever

Pulls and runs [vessel](#rb.vessel) images from a [depot](#rb.depot).
This is the most constrained role, with read-only access to the [depot](#rb.depot) registry.
The [retriever](#rb.retriever) [summons](#rb.summon) images for local use, [tallies](#rb.tally) [hallmarks](#rb.hallmark) by health, and [plumbs](#rb.plumb) their [provenance](#rb.provenance).

### Vessel

A specification for a container image, built from source ([conjure](#rb.conjure)), mirrored from upstream ([annex](#rb.annex)), or pushed from local ([graft](#rb.graft)).
Each [vessel](#rb.vessel) is a directory under `rbmm_moorings/rbmv_vessels/` containing at minimum an `rbrv.env` configuration file; [conjure](#rb.conjure) [vessels](#rb.vessel) also include a Dockerfile.
A [conjure](#rb.conjure) [vessel](#rb.vessel) can also be [kludged](#rb.kludge) (built locally for development, each base image pulled from the public upstream its [vessel](#rb.vessel) declares), which is an operation rather than a fourth mode.

### Hallmark

A specific build instance of a [vessel](#rb.vessel), identified by its build mode and build time.
Each [hallmark](#rb.hallmark) stands in the [depot](#rb.depot) registry as a set of artifacts, its [ark](#rb.ark), led by the container image (`image`), the [software bill of materials](#rb.sbom) ([`about`](#rb.about)), and the provenance verification record ([`vouch`](#rb.vouch)); [rekon](#rb.rekon) shows a [hallmark's](#rb.hallmark) full [ark](#rb.ark) census.
[Hallmark](#rb.hallmark) values are recorded into [nameplate](#rb.nameplate) [regime](#rb.regime) files to pin a [nameplate](#rb.nameplate) to specific image versions.

### Foundry Lifecycle

[Recipe Bottle](#rb.recipebottle) uses a role-based security model with four operator roles:

| Role | Authenticates via | Purpose |
| --- | --- | --- |
| **[Payor](#rb.payor)** | OAuth (browser flow) | Creates and funds GCP infrastructure, founds the [manor](#rb.manor), [girds](#rb.gird) the first [governor](#rb.governor) |
| **[Governor](#rb.governor)** | Federated sign-in → [governor](#rb.governor) [mantle](#rb.mantle) | Admits [citizens](#rb.citizen) to the mantles of a [depot](#rb.depot) |
| **[Director](#rb.director)** | Federated sign-in → [director](#rb.director) [mantle](#rb.mantle) | Submits builds, manages images, verifies [provenance](#rb.provenance) |
| **[Retriever](#rb.retriever)** | Federated sign-in → [retriever](#rb.retriever) [mantle](#rb.mantle) | Pulls images for local use |

The [payor](#rb.payor) stands apart: it authenticates with its own OAuth refresh token, the system's sole durable secret.
Every other role is a [mantle](#rb.mantle): a standing office a federated operator [avows](#rb.avow) into to open a [sederunt](#rb.sederunt), then [dons](#rb.don) for the work at hand.
**Zero service-account keys exist anywhere in the system.**

This model **requires a GCP organization and an external OIDC identity provider**: the founding cost of corporate-acceptable identity, and the one prerequisite federation does not waive.
A qualifying organization is free via Google Cloud Identity once you verify ownership of a **DNS domain**, and a conformant IdP tenant (Microsoft Entra, Keycloak, Okta, …) provisions in minutes, so the real prerequisite is controlling a domain, not paying Google.
That one-time founding hour buys short-lived sign-in, central revocation at the identity provider, and no static secret at rest.

#### Establishment and Provisioning

The [payor](#rb.payor) begins by [establishing](#rb.establish) a GCP project and OAuth consent screen through the Google Cloud Console, then [installs](#rb.install) the downloaded client credentials via a browser authorization flow.

With [payor](#rb.payor) credentials in place, the [payor](#rb.payor) [instaurates](#rb.instaurate) the [manor's](#rb.manor) identity substrate, [affiances](#rb.affiance) an external identity provider as a [foedus](#rb.foedus), then [levies](#rb.levy) a [depot](#rb.depot) and raises its three [mantle](#rb.mantle) service accounts.
The [payor's](#rb.payor) last founding act is to [gird](#rb.gird) the first [governor](#rb.governor), seating a federated [citizen](#rb.citizen) in the governor mantle.

Before the first build can run, the [depot](#rb.depot) needs its supply-chain infrastructure in place: the cohort of builder tool images must be [captured](#rb.capture) into the registry as a [lode](#rb.lode), and an upstream base image must be [captured](#rb.capture) too before a build on the [airgap](#rb.airgap) pool can take it.

#### Admission and Access

A standing [governor](#rb.governor) populates the [depot](#rb.depot): it [brevets](#rb.brevet) a [citizen](#rb.citizen) onto a [director](#rb.director) mantle for build work and onto a [retriever](#rb.retriever) mantle for image pulls, and [unseats](#rb.unseat) a mantle no longer needed; each admission is recorded as a [muniment](#rb.muniment) in the [manor's](#rb.manor) [terrier](#rb.terrier).
At runtime the [citizen](#rb.citizen) [avows](#rb.avow) to open a [sederunt](#rb.sederunt), then [dons](#rb.don) whichever mantle the operation calls for.

#### Build and Retrieve

The [director](#rb.director) [ordains](#rb.ordain) [hallmarks](#rb.hallmark) for each [vessel](#rb.vessel): [conjuring](#rb.conjure) from source, [annexing](#rb.annex) from upstream, or [grafting](#rb.graft) from local builds.
Each [ordain](#rb.ordain) chains its own metadata and [vouch](#rb.vouch) stages, and the [director](#rb.director) can [vouch](#rb.vouch) any [hallmark](#rb.hallmark) still pending in one batch; the [retriever](#rb.retriever) [tallies](#rb.tally) [hallmarks](#rb.hallmark) by health status.

Build results become durable by being written into committed [regime](#rb.regime) lines: each chain-link verb ([yoke](#rb.yoke), [feoff](#rb.feoff), [anoint](#rb.anoint), [mitre](#rb.mitre)) resolves a fresh build fact into the configuration lines it owns, which the operator then commits.
The chain is what lets every later build and every [charge](#rb.charge) draw on a pinned, reviewable record instead of a floating reference, a [hallmark](#rb.hallmark) being [mitred](#rb.mitre) into its [nameplate's](#rb.nameplate) [regime](#rb.regime) file to complete the chain from build to runtime.

The [retriever](#rb.retriever) [summons](#rb.summon) a [hallmark's](#rb.hallmark) images locally for use.

[Recipe Bottle](#rb.recipebottle) builds container images on Google Cloud Build (GCB) and stores them in Google Artifact Registry (GAR):

- Isolated build environments on Cloud Build, every builder tool image drawn from a captured [reliquary](#rb.reliquary)
- Multi-architecture support via `docker buildx` with binfmt emulation
- [SLSA provenance](#rb.provenance) attestation and verification
- [Software Bills of Material (SBOM)](#rb.sbom) for every build
- Build metadata (the [SBOM](#rb.sbom), the build info and the build recipe) kept in an [about](#rb.about) artifact beside the image
- Upstream base images [captured](#rb.capture) into the [depot's](#rb.depot) registry as [lodes](#rb.lode), so a build whose [vessel](#rb.vessel) anchors one does not depend on a third-party registry for its base
- `gcloud` never runs on the [station](#rb.station): REST calls via `curl` and `jq` drive all remote operations, and the Google-supplied `gcloud` binary is confined to Cloud Build step containers on the server side

Each build's source context is packaged as a [pouch](#rb.pouch), the security boundary between the [station](#rb.station) and build infrastructure.

## Crucible

The distinctive case [Recipe Bottle](#rb.recipebottle) addresses is *running untrusted code*: third-party tooling, experimental packages, binaries with uncertain [provenance](#rb.provenance).
Containers excel at packaging known applications, but running unvetted code poses security risks that ordinary container deployment does not solve.
[Recipe Bottle](#rb.recipebottle) assembles a [crucible](#rb.crucible) (three cooperating containers where a [sentry](#rb.sentry) enforces network policy) without requiring modifications to existing container images.
The [bottle](#rb.bottle) container runs unmodified, in a network namespace prepared by a privileged [pentacle](#rb.pentacle), with all egress flowing through the [sentry](#rb.sentry) gateway.

The [sentry](#rb.sentry), [pentacle](#rb.pentacle) and [bottle](#rb.bottle) run together as one unit defined by a [nameplate](#rb.nameplate).
The [crucible](#rb.crucible) is the local safety orchestration, the apparatus that makes running untrusted code practical.
[Charging](#rb.charge) starts all three containers; [quenching](#rb.quench) stops and cleans them up.

### Nameplate

[Per-Crucible](#rb.crucible) configuration tying a [sentry](#rb.sentry) and [bottle](#rb.bottle) together into a runnable unit.
The [nameplate](#rb.nameplate) moniker (e.g. `tadmor`) identifies the unit across all operations.
Each [nameplate](#rb.nameplate) declares its [vessel](#rb.vessel) selections, [hallmark](#rb.hallmark) pins, and the network policy that the [sentry](#rb.sentry) enforces.

### Containers

- **[Sentry](#rb.sentry)**: security container enforcing network policies via `iptables` and `dnsmasq`.
  The [sentry](#rb.sentry) applies two layers of egress policy: DNS-level filtering (only allowed domain names resolve) and IP-level filtering (only allowed CIDR ranges pass).
  A compromised [bottle](#rb.bottle) cannot bypass either layer: the [sentry](#rb.sentry) is the sole gateway between the [bottle](#rb.bottle) and the outside network.
- **[Pentacle](#rb.pentacle)**: privileged container establishing the network namespace shared with the [bottle](#rb.bottle).
  The [pentacle](#rb.pentacle) runs privileged to create the network topology and remains as the namespace anchor.
  Security policies are enforced from the first packet because the [sentry's](#rb.sentry) rules are already live when the [pentacle](#rb.pentacle) prepares the namespace the [bottle](#rb.bottle) will share.
- **[Bottle](#rb.bottle)**: your workload container, running unmodified in a controlled network environment.
  The [bottle](#rb.bottle) has no direct network access: all traffic routes through the [sentry](#rb.sentry) gateway in a namespace prepared by the [pentacle](#rb.pentacle).
  Any existing container image can run as a [bottle](#rb.bottle) without modification.

### Enclave

The isolated network connecting a [bottle](#rb.bottle) to its [sentry](#rb.sentry), the [bottle's](#rb.bottle) only path to the outside world.
All [bottle](#rb.bottle) traffic routes through the [enclave](#rb.enclave) to the [sentry](#rb.sentry) gateway; the [bottle](#rb.bottle) has no interface on any other network.
The [sentry](#rb.sentry) alone also stands on the [transit](#rb.transit) network (the uplink that reaches the [station](#rb.station) and the world beyond), so the [sentry](#rb.sentry) is the only container straddling both networks, and everything that leaves the [enclave](#rb.enclave) crosses its policy.

### Crucible Lifecycle

[Charge](#rb.charge) the [crucible](#rb.crucible) for a [nameplate](#rb.nameplate) to start the [sentry](#rb.sentry), [pentacle](#rb.pentacle), and [bottle](#rb.bottle) together; once the [charge](#rb.charge) returns, the [bottle](#rb.bottle) is ready for interactive use.
[Rack](#rb.rack) the [bottle](#rb.bottle) to shell in, [hail](#rb.hail) the [sentry](#rb.sentry) to inspect the gateway, or [scry](#rb.scry) the network to observe traffic across [crucible](#rb.crucible) containers.
When finished, [quench](#rb.quench) the [crucible](#rb.crucible) to stop and clean up all three containers.
To inspect an image's supply chain, [plumb](#rb.plumb) its [provenance](#rb.provenance): the full view shows the [SBOM](#rb.sbom), build info, and Dockerfile; the compact view summarizes its trust posture.

### Reference Nameplates

Shipped [nameplates](#rb.nameplate) demonstrating different [crucible](#rb.crucible) configurations.
Each pairs a [sentry](#rb.sentry) with a [bottle](#rb.bottle) [vessel](#rb.vessel) and defines the network policy for that deployment target.

<a id="rb.ccyolo"></a>
**ccyolo**

The Claude Code sandbox [nameplate](#rb.nameplate), for network-contained AI development.
It pairs the [sentry](#rb.sentry) with a Claude Code [bottle](#rb.bottle) under an allowlist admitting Anthropic's service: SSH entry from the [station](#rb.station), OAuth sign-in by copy and paste, everything else blocked.
Its images are built locally and never in the cloud, so it needs no cloud account, [manor](#rb.manor) or [depot](#rb.depot), and the onboarding's first hands-on track teaches the [crucible](#rb.crucible) lifecycle with it.

<a id="rb.tadmor"></a>
**tadmor**

The adversarial testing [nameplate](#rb.nameplate) for daily iteration.
It pairs the [sentry](#rb.sentry) with the [ifrit](#rb.ifrit) attack [vessel](#rb.vessel) under a restrictive allowlist, consuming locally built [hallmarks](#rb.hallmark) for fast author-test-iterate cycles.
The [theurge](#rb.theurge) [charges](#rb.charge) it and dispatches curated escape attempts, validating that the containment holds under adversarial conditions.

<a id="rb.moriah"></a>
**moriah**

The adversarial testing [nameplate](#rb.nameplate) for the airgap supply chain.
It pairs the [sentry](#rb.sentry) with the [ifrit](#rb.ifrit) attack [vessel](#rb.vessel) under the same restrictive allowlist as [tadmor](#rb.tadmor), its [bottle](#rb.bottle) built end to end on the airgap pool.
The [theurge](#rb.theurge) runs the same escape attempts against it as against [tadmor](#rb.tadmor), validating that containment holds identically when the supply chain produces the inputs.

<a id="rb.srjcl"></a>
**srjcl**

A Jupyter notebook server for network-contained analysis.
It pairs the [sentry](#rb.sentry) with a conjure-mode Jupyter [bottle](#rb.bottle) under an allowlist admitting Anthropic's API, a working service rather than an attack [vessel](#rb.vessel), showing the [crucible](#rb.crucible) running useful software with its egress fenced to a curated destination.

<a id="rb.pluml"></a>
**pluml**

A PlantUML diagram server that needs no outbound network.
It pairs the [sentry](#rb.sentry) with an annex-mode PlantUML [bottle](#rb.bottle), an upstream image pinned by digest, its egress disabled: the renderer needs no internet, so the [crucible](#rb.crucible) grants it none.
It exercises the annex supply-chain path and the most restrictive network posture.

<a id="rb.nineveh"></a>
**nineveh**

A Kroki diagram render server, for Graphviz, PlantUML and D2, that needs no outbound network.
It pairs the [sentry](#rb.sentry) with an annex-mode Kroki [bottle](#rb.bottle) under the same disabled egress as [pluml](#rb.pluml), with [station](#rb.station) entry published to the render port, a second working service showing the pattern generalizes.

<a id="rb.fdkyclk"></a>
**fdkyclk**

The Keycloak synthetic-federation test identity provider.
It pairs the [sentry](#rb.sentry) with a conjure-mode Keycloak [bottle](#rb.bottle) that mints programmatic OIDC tokens, the self-contained identity provider the federation test-bed [charges](#rb.charge) to prove federated sign-in end to end without a corporate identity tenant.
It has no outbound network, and its entry is from the [station](#rb.station) only.

It is a synthetic test identity provider and no security boundary.
Its asserter signing key and client secret are committed in the repository by design, so the federation-admission path is proven deterministically with no human and no corporate tenant.
It is safe only as an isolated local test-bed: no production federation may trust its issuer, reuse its committed key, secret or realm, or drop its `fdkyclk-test-` subject namespacing, since anyone holding the repository can forge its assertions.

<a id="rb.howthisisnormallydone"></a>
## Appendix: How This Is Normally Done

The two controls [Recipe Bottle](#rb.recipebottle) provides are not novel: they are what a platform team normally assembles from dedicated infrastructure.
This appendix names that conventional stack, so the comparison stays honest and the trade-off stays legible.

<a id="rb.controlledcontainerbuilds"></a>
### Controlled container builds

Knowing where an image came from, and proving it, is the domain of software supply-chain security.
The stabilized toolchain pairs build provenance ([SLSA](https://slsa.dev)) with cryptographic signing ([Sigstore](https://www.sigstore.dev)/cosign), a [software bill of materials](#rb.sbom) ([Syft](https://github.com/anchore/syft)), vulnerability scanning, and deploy-time admission control ([Kyverno](https://kyverno.io), OPA Gatekeeper) that rejects unsigned or unattested images.
Reaching SLSA Build Level 2 with this stack is a matter of weeks; the [foundry](#rb.foundry) reaches **Level 3** with none of it resident on the [station](#rb.station).

<a id="rb.restrictingaccess"></a>
### Restricting access

Constraining what a workload can reach on the internet is the domain of network egress control.
At the corporate-network tier this is a [secure web gateway](https://www.paloaltonetworks.com/cyberpedia/what-is-secure-web-gateway), increasingly bundled into [SASE](https://www.checkpoint.com/cyber-hub/network-security/what-is-secure-access-service-edge-sase/) alongside a CASB and firewall.
At the container tier it is [Kubernetes NetworkPolicy](https://kubernetes.io/docs/concepts/services-networking/network-policies/), usually upgraded to [Cilium](https://cilium.io/use-cases/egress-gateway/) or Calico for DNS-aware, deny-by-default egress.
That "deny-by-default, allow only where needed" posture is exactly the [sentry](#rb.sentry) model.

**Honest scope.** These are multi-tenant corporate systems, centrally administered and kept alive by a standing team.
[Recipe Bottle](#rb.recipebottle) puts the same two controls in reach of a small team or a solo developer; it is not a fleet-scale replacement for a secure web gateway or a service mesh, and does not try to be.
The value is the control, at a cost a small team can carry.

## Appendix: Adversarial Test Method

The [crucible's](#rb.crucible) containment is validated through coordinated escape testing using two components:

- **[Ifrit](#rb.ifrit)**: adversarial attack [vessel](#rb.vessel) purpose-built to run inside a [bottle](#rb.bottle), seeking escape.
  The [ifrit](#rb.ifrit) carries its own Rust attack binary for raw packet construction, strace (syscall boundary probing), and a minimal footprint. Those tools were chosen to probe every surface the [sentry's](#rb.sentry) containment exposes.
  Named for the djinn imprisoned in a bottle.
- **[Theurge](#rb.theurge)**: test orchestrator running on the host, outside the [crucible](#rb.crucible).
  The [theurge](#rb.theurge) [charges](#rb.charge) a [crucible](#rb.crucible) with the [ifrit](#rb.ifrit) as its [bottle](#rb.bottle), then dispatches curated, reproducible, version-controlled attack scripts targeting specific surfaces: DNS exfiltration, ICMP covert channels, cloud metadata probing, namespace breakout, and direct IP bypass attempts.
  Each attack runs inside the [bottle](#rb.bottle) while the [theurge](#rb.theurge) simultaneously observes the [sentry's](#rb.sentry) network from outside, confirming that blocked traffic is actually blocked, not merely unrequested.

A [sortie](#rb.sortie) is one named escape attempt in the [ifrit's](#rb.ifrit) repertoire: a single attack vector, carried through end to end, returning its own verdict on whether the [sentry's](#rb.sentry) containment held.
[Sorties](#rb.sortie) are deliberately self-contained and reproducible (one vector apiece, so a verdict names exactly which surface was tried), and run either as the full suite the [theurge](#rb.theurge) dispatches, or singly against a [crucible](#rb.crucible) already [charged](#rb.charge) when one surface is under investigation.

The escape tests were developed through adversarial Claude Code sessions with full visibility into the [sentry's](#rb.sentry) source, configuration, and the [Recipe Bottle](#rb.recipebottle) specification.
The [ifrit](#rb.ifrit) [vessel](#rb.vessel) is the delivery vehicle; the intelligence came from the authoring process.
Every test that passes is evidence the containment holds, not proof.
The test suite grows as new attack surfaces are identified.

<a id="rb.provenance"></a>
## Appendix: Supply Chain Provenance

Supply chain provenance is a cryptographically signed record of how a container image was produced (what source, what builder, what steps), so that consumers can verify an image came from trusted infrastructure and was not tampered with in transit or at rest.

[Recipe Bottle](#rb.recipebottle) achieves [SLSA](https://slsa.dev) v1.0 Build Level 3 for [conjure](#rb.conjure) builds, auto-generated by Google Cloud Build.
The [vouch](#rb.vouch) step independently verifies each build's DSSE envelope signature against Google's attestor public keys from `projects/verified-builder` KMS, using Python standard library and `openssl` only, with no third-party verifier.

Provenance guarantees are mode-aware:

| [Vessel](#rb.vessel) Mode | Trust Basis | [Vouch](#rb.vouch) Verdict |
| --- | --- | --- |
| **[Conjure](#rb.conjure)** | Full SLSA v1.0 Level 3: signed build provenance from GCB | DSSE envelope signature verification |
| **[Annex](#rb.annex)** | Digest-pin comparison: image in GAR matches pinned upstream reference | Digest-pin match |
| **[Graft](#rb.graft)** | Locally built and pushed, with no Cloud Build for the image push | `GRAFTED` (explicit no-provenance marker) |

Deliberately excluded: no `slsa-verifier` binary, no `gcloud` CLI on the [station](#rb.station), no `jq` in the verification path.
The [vouch](#rb.vouch) verifier reconstructs Pre-Authenticated Encoding (PAE), decodes the base64url payload and signature, and verifies via `openssl dgst` against embedded attestor keys, a minimal, auditable trust chain.

<a id="rb.sbom"></a>
## Appendix: Software Bill of Materials

A Software Bill of Materials ([SBOM](#rb.sbom)) is a machine-readable inventory of every component inside a container image: every OS package, every library, every binary, with versions.
Without one, a container image is an opaque filesystem whose contents you discover by running it, which is exactly the wrong time to find out it ships a vulnerable dependency.

[Recipe Bottle](#rb.recipebottle) generates an [SBOM](#rb.sbom) for every build using [Syft](https://github.com/anchore/syft), scanning each per-platform image during the [about](#rb.about) assembly step.
Each architecture gets its own [SBOM](#rb.sbom), kept with the build info and the build recipe in the [hallmark's](#rb.hallmark) [about](#rb.about) artifact in GAR.

An [SBOM](#rb.sbom) enables three hygiene practices that opaque images cannot support:

- **CVE triage before deployment**: when a vulnerability is announced, search your [SBOMs](#rb.sbom) rather than scanning running containers
- **Pre-deployment audit**: know what you are granting network access to before a [crucible](#rb.crucible) is [charged](#rb.charge)
- **Build-over-build drift detection**: compare [SBOMs](#rb.sbom) across [hallmarks](#rb.hallmark) to see what changed between builds

The [plumb](#rb.plumb) command surfaces [SBOM](#rb.sbom) contents: the full view shows package inventories; the compact view gives a trust-posture summary.

<a id="rb.buildisolation"></a>
## Appendix: Build Isolation

[Recipe Bottle](#rb.recipebottle) supports two build egress profiles, [tethered](#rb.tethered) and [airgap](#rb.airgap), each a worker pool of the [depot](#rb.depot).
The [airgap](#rb.airgap) pool carries the one setting Google offers to remove a private pool's access to the public internet ([Cloud Build: private pools in a private network](https://docs.cloud.google.com/build/docs/private-pools/use-in-private-network)).
That setting is the whole of the boundary: it shuts the public internet, and leaves Google's own services open.

**What the [airgap](#rb.airgap) pool keeps out, and what it does not.** Measured on one depot's pool, none of the addresses outside Google asked of it answered, Docker Hub's own registry among them.
Addresses Google fronts did answer: its storage, its APIs, its registries, names under its Cloud Run, App Engine and Cloud Functions domains, and its mirror of Docker Hub.
A build step there read a public object from another owner's bucket, and so did a `RUN` instruction of a Dockerfile built there; Google's storage answered a request carrying data toward a bucket that does not exist with its own `NoSuchBucket` error.
Whether data can be written out through a Google service is not known: no write to a bucket outside the [depot](#rb.depot) was tried.
Google names the service perimeter, not the pool's setting, as the guard against data exfiltration ([Cloud Build: private pools in a private network](https://docs.cloud.google.com/build/docs/private-pools/use-in-private-network)), and [Recipe Bottle](#rb.recipebottle) builds no perimeter (see [VPC Service Controls](#rb.vpcservicecontrols)).

**What enters a build, and by what road.** A build on the [airgap](#rb.airgap) pool takes its images from the [depot](#rb.depot): when measured, every step image, the build context and the base of an airgap build came from the [depot's](#rb.depot) registry, and a container builder created from a copy held there started on the pool.
Builder tool images are [captured](#rb.capture) as a co-versioned [lode](#rb.lode), the [reliquary](#rb.reliquary), and pinned by digest for every later build, the container builder among them.
That is a rule of [Recipe Bottle's](#rb.recipebottle) own steps, not of the pool.
The worker starts each build holding images Google placed there, and Cloud Build checks Google's mirror for an image asked for by its Docker Hub name ([Artifact Registry: cached Docker Hub images](https://docs.cloud.google.com/artifact-registry/docs/pull-cached-dockerhub-images)).
When measured, such an image came in through the worker's Docker daemon whenever the mirror held it, and that pull left no audit entry in the [depot's](#rb.depot) registry; inside a container builder the same name was asked of Docker Hub directly, and failed.

**What the [airgap](#rb.airgap) pool does not govern: the base image contents.** Base images like `debian-slim` were themselves built with full internet access: `apt-get install` already ran inside them.
The pool's setting governs what *your* build steps can reach, never what the base images hold.
Base images are vetted separately: digest-pinned at [capture](#rb.capture) time and held as [lodes](#rb.lode) in the [depot's](#rb.depot) registry.
A [tethered](#rb.tethered) build of the base image followed by a build of your application on the [airgap](#rb.airgap) pool is the expected pattern: the base image is a known input, captured before your own layers are built.

**Regulatory alignment.** Whether a build on the [airgap](#rb.airgap) pool evidences any framework's control (FedRAMP, SOC 2, SLSA) is not known: no assessment has been made.

<a id="rb.eventualconsistency"></a>
## Appendix: Eventual Consistency and the Missing Completion Contract

[Recipe Bottle](#rb.recipebottle) is built on cloud APIs, and cloud APIs are *eventually consistent*: when you mutate state (grant a role, delete a [service account](#rb.mantle), link billing), the change does not take effect everywhere at once.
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
[Recipe Bottle](#rb.recipebottle) holds the honest line where it can: it polls for the real state, requires *consecutive* confirming reads before believing a transition (debouncing the flap rather than trusting the first answer), and bounds every wait with a timeout so a never-settling operation fails loudly instead of hanging.

The sharpest instance is service-account deletion.
The delete returns an empty success with no operation handle, and the account is not actually removed: it is *soft-deleted*, recoverable for thirty days.
So even the simplest question, "is it gone; can I reuse the name?", has no clean answer: a read of the just-deleted account flaps between "present" and "absent" across replicas while the tombstone propagates, and no API will tell you when the name is safe to reuse.
[Recipe Bottle](#rb.recipebottle) copes by treating a deleted service account as durably gone only after several consecutive "not found" reads; see the ["already exists" after a delete](#rb.staledeleteread) diagnostic for the symptom this produces.

Plainly: this is not a hard distributed-systems problem.
It is a completion contract the vendors chose not to provide, dressed in distributed-systems vocabulary.
"Eventual consistency" accurately describes the read path; here it is also a polite way of saying *we will not tell you when we are finished*.
We depend on Google Cloud and expect to keep depending on it. Building atop eventually-consistent APIs with no completion contract is still crappy engineering on the vendor's part, on exactly the surfaces where getting it right would cost them nothing in their consistency model.

<a id="rb.disappearingupstream"></a>
## Appendix: Registry Churn and Disappearing Upstream Images

The [foundry](#rb.foundry) builds on images pulled from upstream registries.
Most are durable: an image pinned by digest stays fetchable, and a published checksum lets you re-verify the bytes later.
Some are not.
The sharpest case we have hit is Quay's `quay.io/podman/machine-os` family, the disk images a `podman machine` boots: Quay churns them rapidly (new images every few hours, retention measured in days), so a reference that resolved this morning can be gone by tomorrow.
For Quay's own use that is fine, and we grant it; for anyone who needs a *reproducible* build it is a trap.
The indefensible part is not the churn but what comes with it: no durable reference.
Quay retains no digest you can pin and publishes no checksum to verify against later, so a pinned build does not fail loudly when its base ages out; it breaks asynchronously, downstream, on someone else's clock.
That is not hypothetical; it is the failure that motivated this work.

The response is the **[lode](#rb.lode)**: a project-owned copy captured once into the [depot's](#rb.depot) own registry, so the bytes a build depends on cannot be pulled out from under it.
Recipe Bottle grades its confidence honestly rather than uniformly: where the upstream is durable a [lode](#rb.lode) is *verified-against-published*, its bytes still re-checkable against the source; where it is not (as with the podman machine-os images), the [lode](#rb.lode) carries the weaker but honest grade *recorded-at-acquisition*, attesting the exact digest captured and claiming nothing beyond it, because the upstream permits nothing beyond it.
A registry that ships images with no durable reference has decided reproducibility is not its concern; holding our own copy, and grading our confidence in it honestly, is the only sound way to build on an upstream that will not hold still.

<a id="rb.roadmap"></a>
## Appendix: Roadmap

The following features are not yet implemented but are under consideration:

- <a id="rb.awsnativebuilder"></a>**[AWS-Native Builder](#rb.awsnativebuilder)** - A second [foundry](#rb.foundry) realized on AWS, with CodeBuild and ECR standing where Cloud Build and Artifact Registry stand today and the same roles and admission verbs on AWS primitives; variations from the Google backend are expected, build provenance among them.
- <a id="rb.crucibleconduit"></a>**[Crucible Conduit for Cloud Services](#rb.crucibleconduit)** - An encrypted tunnel, its local end a dedicated vessel rather than the [sentry](#rb.sentry), that lets [bottles](#rb.bottle) reach cloud AI services (AWS Bedrock, Vertex AI, Azure OpenAI) without listing floating cloud IP ranges in the CIDR allowlist.
- <a id="rb.bottlecredentialcustody"></a>**[Bottle Credential Custody](#rb.bottlecredentialcustody)** - Move the service secrets a [bottle](#rb.bottle) workload uses (cloud API keys, IAM keys, SSH keys) off the [station](#rb.station) and into the [bottle](#rb.bottle) itself, so a compromised [station](#rb.station), holding only permission to [charge](#rb.charge), cannot leak them.
- <a id="rb.vpcservicecontrols"></a>**[VPC Service Controls](#rb.vpcservicecontrols)** - A Google Cloud service perimeter around the [depot](#rb.depot) project, which Google names as the guard against data exfiltration ([Cloud Build: private pools in a private network](https://docs.cloud.google.com/build/docs/private-pools/use-in-private-network)); Google's mirror of Docker Hub stands outside a perimeter unless an egress rule opens it ([Artifact Registry: securing with VPC Service Controls](https://docs.cloud.google.com/artifact-registry/docs/securing-with-vpc-sc)). [Recipe Bottle](#rb.recipebottle) builds none today.
- <a id="rb.cosignsigning"></a>**[Cosign Container Signing](#rb.cosignsigning)** - Cryptographic image signatures independent of registry trust.
- <a id="rb.cdnawareipgating"></a>**[CDN-Aware IP Gating](#rb.cdnawareipgating)** - Precise IP-level gating for allowed domains served by shared CDN address ranges (e.g. Cloudflare), where the [sentry's](#rb.sentry) CIDR allowlist is necessarily coarse.
- <a id="rb.podmansupport"></a>**[Podman Support](#rb.podmansupport)** - Podman as an alternative container runtime to Docker.
- <a id="rb.crucibletocrucible"></a>**[Crucible-to-Crucible Networking](#rb.crucibletocrucible)** - A direct network path between the [bottles](#rb.bottle) of different Crucibles, which today cannot reach each other's published entry ports.

## Appendix: Reference Project

This repository is the reference implementation of [Recipe Bottle](#rb.recipebottle).
The annotated tree below maps its files to the concepts defined above.

| Path | Description |
| --- | --- |
| `Project Root/` |  |
| `├── CLAUDE.md` | [Claude Code](https://claude.com/claude-code) context for sessions working in this tree |
| `├── tt/` | [Tabtargets](#rb.tabtarget): `tt/rbw-<TAB>` for all operations |
| `├── Tools/` |  |
| `│   ├── buk/` | Bash Utility Kit: portable CLI infrastructure |
| `│   └── rbk/` | Recipe Bottle Kit: domain logic |
| `└── rbmm_moorings/` | Consumer config root: [BURC](#rb.burc) + Recipe Bottle [regimes](#rb.regime) + [vessels](#rb.vessel) |
| `    ├── burc.env` | [BURC](#rb.burc): project structure (tabtarget, tools, temp/output dirs) |
| `    ├── rbrp.env` | [RBRP](#rb.rbrp): [manor](#rb.manor) identity (billing account, OAuth client, [payor](#rb.payor) email) |
| `    ├── rbrr.env` | [RBRR](#rb.rbrr): repository-wide configuration shared across all operations |
| `    ├── rbrd.env` | [RBRD](#rb.rbrd): [depot](#rb.depot) identity (frozen at [levy](#rb.levy)) |
| `    ├── rbrw.env` | [RBRW](#rb.rbrw): [manor](#rb.manor) workforce-pool record |
| `    ├── rbmf_foedera/` | [Foedus](#rb.foedus) library: one trust per subdirectory |
| `    │   ├── rbef_entrada/` | [RBRF](#rb.rbrf): Microsoft Entra [foedus](#rb.foedus) |
| `    │   └── rbef_keycloak/` | [RBRF](#rb.rbrf): [fdkyclk](#rb.fdkyclk) synthetic-test [foedus](#rb.foedus) |
| `    ├── rben_ccyolo/` | [Nameplate](#rb.nameplate): [ccyolo](#rb.ccyolo) Claude Code sandbox |
| `    │   └── rbrn.env` | [RBRN](#rb.rbrn): [sentry](#rb.sentry) + Claude Code, Anthropic allowlist |
| `    ├── rben_tadmor/` | [Nameplate](#rb.nameplate): [tadmor](#rb.tadmor) adversarial testing |
| `    │   └── rbrn.env` | [RBRN](#rb.rbrn): [sentry](#rb.sentry) + [ifrit](#rb.ifrit), restrictive allowlist |
| `    ├── rben_moriah/` | [Nameplate](#rb.nameplate): [moriah](#rb.moriah) airgap-built adversarial testing |
| `    │   └── rbrn.env` | [RBRN](#rb.rbrn): [sentry](#rb.sentry) + [ifrit](#rb.ifrit), restrictive allowlist |
| `    ├── rben_srjcl/` | [Nameplate](#rb.nameplate): Jupyter notebook |
| `    │   └── rbrn.env` | [RBRN](#rb.rbrn): [sentry](#rb.sentry) + Jupyter, Anthropic API allowlist |
| `    ├── rben_pluml/` | [Nameplate](#rb.nameplate): PlantUML diagram server |
| `    │   └── rbrn.env` | [RBRN](#rb.rbrn): [sentry](#rb.sentry) + PlantUML, no-egress allowlist |
| `    ├── rben_nineveh/` | [Nameplate](#rb.nameplate): [nineveh](#rb.nineveh) Kroki render server |
| `    │   └── rbrn.env` | [RBRN](#rb.rbrn): [sentry](#rb.sentry) + Kroki, no-egress allowlist |
| `    ├── rben_fdkyclk/` | [Nameplate](#rb.nameplate): [fdkyclk](#rb.fdkyclk) Keycloak test IdP |
| `    │   └── rbrn.env` | [RBRN](#rb.rbrn): [sentry](#rb.sentry) + Keycloak, no-egress, [station](#rb.station) entry |
| `    ├── buml_launchers/` | Launcher scripts (environment gates): `launcher.*.sh` |
| `    └── rbmv_vessels/` | [Vessel](#rb.vessel) definitions |
| `        ├── common-sentry-context/` | Shared [sentry](#rb.sentry) and [pentacle](#rb.pentacle) build context |
| `        │   ├── Dockerfile` | debian-slim + iptables + dnsmasq |
| `        │   ├── rbjs_sentry.sh` | [Sentry](#rb.sentry) runtime: policy engine |
| `        │   └── rbjp_pentacle.sh` | [Pentacle](#rb.pentacle) runtime: namespace setup |
| `        ├── rbev_sentry_deb_tether/` | [Conjure](#rb.conjure): [sentry](#rb.sentry) (tethered, upstream pull) |
| `        │   └── rbrv.env` | [RBRV](#rb.rbrv): [conjure](#rb.conjure) mode, tether egress |
| `        ├── rbev_bottle_ccyolo/` | [Conjure](#rb.conjure): [ccyolo](#rb.ccyolo) Claude Code sandbox |
| `        │   ├── build-context/` | Dockerfile + entrypoint: Claude Code + SSH entry |
| `        │   └── rbrv.env` | [RBRV](#rb.rbrv): [conjure](#rb.conjure) mode |
| `        ├── rbti0/` | Shared [ifrit](#rb.ifrit) build context (tether + airgap variants) |
| `        │   ├── Dockerfile.tether` | Rust binary + network attack tools (tether build) |
| `        │   ├── Dockerfile.airgap` | Same image built `FROM` the forge's [hallmark](#rb.hallmark) in the [depot](#rb.depot) ([airgap](#rb.airgap) build) |
| `        │   ├── Cargo.toml` | Ifrit crate manifest |
| `        │   └── src/` | [Ifrit](#rb.ifrit) attack-binary source |
| `        ├── common-ifrit-forge-context/` | Build context for the [ifrit](#rb.ifrit) forge: warms cargo cache + pre-stages apt deps |
| `        │   └── Dockerfile` | Forge image; consumed by `Dockerfile.airgap` as its base |
| `        ├── rbev_bottle_ifrit_tether/` | [Conjure](#rb.conjure) (tether): [ifrit](#rb.ifrit) attack binary |
| `        │   └── rbrv.env` | [RBRV](#rb.rbrv): [conjure](#rb.conjure) mode, tether egress |
| `        ├── rbev_bottle_ifrit_airgap/` | [Conjure](#rb.conjure) (airgap): [ifrit](#rb.ifrit) attack binary, [ordained](#rb.ordain) `FROM` the forge's [hallmark](#rb.hallmark) |
| `        │   └── rbrv.env` | [RBRV](#rb.rbrv): [conjure](#rb.conjure) mode, airgap egress |
| `        ├── rbev_bottle_ifrit_forge/` | [Conjure](#rb.conjure) (tether): build-time forge fixture for the airgap [ifrit](#rb.ifrit) |
| `        │   └── rbrv.env` | [RBRV](#rb.rbrv): [conjure](#rb.conjure) mode, tether egress |
| `        ├── rbev_bottle_plantuml/` | [Annex](#rb.annex): upstream image pinned by digest |
| `        │   └── rbrv.env` | [RBRV](#rb.rbrv): [annex](#rb.annex) mode, digest reference |
| `        ├── rbev_bottle_kroki/` | [Annex](#rb.annex): Kroki render server for [nineveh](#rb.nineveh) |
| `        │   └── rbrv.env` | [RBRV](#rb.rbrv): [annex](#rb.annex) mode, digest reference |
| `        ├── rbev_bottle_fdkyclk/` | [Conjure](#rb.conjure): Keycloak test IdP for [fdkyclk](#rb.fdkyclk) |
| `        │   └── rbrv.env` | [RBRV](#rb.rbrv): [conjure](#rb.conjure) mode |
| `        ├── rbev_bottle_anthropic_jupyter/` | [Conjure](#rb.conjure): Jupyter notebook server |
| `        │   └── rbrv.env` | [RBRV](#rb.rbrv): [conjure](#rb.conjure) mode |
| `        ├── rbev_graft_demo/` | [Graft](#rb.graft): teaching vessel for the graft onboarding track |
| `        │   └── rbrv.env` | [RBRV](#rb.rbrv): [graft](#rb.graft) mode |
| `        └── rbev_busybox/` | [Conjure](#rb.conjure): small proof vessel for cheap build checks |

## License

Copyright 2026 Scale Invariant, Inc.

Licensed under the Apache License, Version 2.0.

## Glossary

Recipe Bottle's own terms, in alphabetical order.

<a id="rb.abjure"></a>
**Abjure**

Remove a [hallmark's](#rb.hallmark) artifacts from the [depot's](#rb.depot) registry, every artifact of its [ark](#rb.ark) deleted as a coherent unit.
[Abjuring](#rb.abjure) is the reverse of [ordaining](#rb.ordain): it formally renounces a build instance.
The [director](#rb.director) [abjures](#rb.abjure) [hallmarks](#rb.hallmark) that are superseded, broken, or no longer needed.

<a id="rb.about"></a>
**About**

The artifact beside a [hallmark](#rb.hallmark) image that holds its build metadata: a per-platform [software bill of materials](#rb.sbom), the build info and the build recipe.
Every [ordain](#rb.ordain) produces an [about](#rb.about) alongside the image.

<a id="rb.affiance"></a>
**Affiance**

Betroth the [manor](#rb.manor) to an external identity provider by seating a [foedus](#rb.foedus): a provider with its attribute mapping under the [manor's](#rb.manor) standing workforce pool.
A [payor](#rb.payor) ceremony with founding gravity, run once per [foedus](#rb.foedus); the pool it hangs under must already stand ([instaurate](#rb.instaurate)), and it is the trust every federated sign-in through that provider depends on.

**[Airgap](#rb.airgap)**: the [depot](#rb.depot) build pool set to `NO_PUBLIC_EGRESS`.
Defined under [depot](#rb.depot), with the two build egress profiles it supports.

<a id="rb.staledeleteread"></a>
**"Already Exists" After a Delete**

An operation that fails with "already exists" immediately after you deleted a same-named service account is almost always GCP's [post-delete read flap](#rb.eventualconsistency), not leftover local state.
Wait a few seconds and retry rather than hunting for a stale resource.
A deleted [depot](#rb.depot) project is another matter: it stands in a thirty-day pending deletion, so choose a new depot moniker rather than wait.

<a id="rb.annex"></a>
**Annex**

Mirror an upstream image pinned by digest.
[Annexing](#rb.annex) captures an external image at a specific digest into the [depot's](#rb.depot) registry.
Trust is established through digest-pin verification rather than build [provenance](#rb.provenance).

<a id="rb.anoint"></a>
**Anoint**

Rewrite a [graft](#rb.graft) [vessel's](#rb.vessel) image reference from the chained facts of a fresh build.
The grafted image's [provenance](#rb.provenance) begins here, on the [station](#rb.station), before [graft](#rb.graft) pushes it.

<a id="rb.ark"></a>
**Ark**

The set of artifacts one [hallmark](#rb.hallmark) stands as in the [depot](#rb.depot) registry, led by its image, its [about](#rb.about) artifact and its [vouch](#rb.vouch) record, and removed together by [abjure](#rb.abjure).

<a id="rb.attaint"></a>
**Attaint**

Expel a [citizen](#rb.citizen) from a [depot](#rb.depot) entirely.
The maximal withdrawal, wielded by a [governor](#rb.governor): it [unseats](#rb.unseat) every mantle the [citizen](#rb.citizen) holds and sweeps the depot-scoped grant that [unseat](#rb.unseat) leaves behind.
Removing the principal at the identity provider remains the IdP administrator's act.

<a id="rb.attribution"></a>
**Attribution**

Print the [depot's](#rb.depot) data access attribution trail.
Recent registry audit entries, each naming the acting [mantle](#rb.mantle) service account and the federated [citizen](#rb.citizen) behind it, the durable record that every act traces to a person.

<a id="rb.augur"></a>
**Augur**

Inspect one [lode's](#rb.lode) members and decode its provenance envelope.

<a id="rb.avow"></a>
**Avow**

Sign in for a session.
An [avowal](#rb.avow) is a fresh federated authentication against the [manor's](#rb.manor) identity provider that opens a [sederunt](#rb.sederunt).
It is not a [tabtarget](#rb.tabtarget) of its own: [novate](#rb.novate) is the one road to it, a person completing the sign-in wherever they are, and a [novation](#rb.novate) nobody attends waits out the sign-in's expiry and fails loud.
A cloud operation finding no live [sederunt](#rb.sederunt) never signs in on its own: it refuses and names [novate](#rb.novate), so a sign-in never starts inside a long command.

<a id="rb.banish"></a>
**Banish**

Delete a whole [lode](#rb.lode) from the registry.

<a id="rb.bottle"></a>
**Bottle**

Your workload container in a [crucible](#rb.crucible), running unmodified with no network path but through the [sentry](#rb.sentry).

<a id="rb.brevet"></a>
**Brevet**

Admit a [citizen](#rb.citizen) onto a [mantle](#rb.mantle) in a [depot](#rb.depot).
The everyday admission act, wielded by a [governor](#rb.governor): it records the grant as a [muniment](#rb.muniment), then ensures the cloud binding that lets the principal [don](#rb.don) that mantle.
No credential file is created, and running it again is safe (idempotent).

<a id="rb.burc"></a>
**BURC**

Project structure configuration, in the repo.
[Tabtarget](#rb.tabtarget) directory, tools directory.

<a id="rb.burs"></a>
**BURS**

One [station's](#rb.station) own configuration, not in git: its log directory and local paths.

<a id="rb.capture"></a>
**Capture**

Mirror an upstream artifact into your [depot's](#rb.depot) registry as a [lode](#rb.lode), so builds draw from project-owned copies rather than depending on third-party registry availability at build time.
Each artifact kind (base image, builder toolset, OS substrate, VM disk image) has its own capture operation, but every capture produces the same thing: a [lode](#rb.lode) with a provenance record, named by its [touchmark](#rb.touchmark).

**[ccyolo](#rb.ccyolo)**: the Claude Code sandbox.
Defined under Reference Nameplates, among the shipped [nameplate](#rb.nameplate) set.

<a id="rb.census"></a>
**Census**

The identity provider regarded as the authoritative population of [citizens](#rb.citizen): who exists, as distinct from the [terrier's](#rb.terrier) record of who holds what.
A concept of the model rather than an operation: [Recipe Bottle](#rb.recipebottle) never enumerates the [census](#rb.census) itself; that roll lives in the IdP.

<a id="rb.charge"></a>
**Charge**

Start a [crucible](#rb.crucible) (the [sentry](#rb.sentry), [pentacle](#rb.pentacle) and [bottle](#rb.bottle)) defined by a [nameplate](#rb.nameplate).
[Charging](#rb.charge) brings up the [crucible](#rb.crucible) in dependency order: the [sentry](#rb.sentry) first, then the [pentacle](#rb.pentacle), each healthy before the next starts, then the [bottle](#rb.bottle) with its network already constrained.

<a id="rb.checkfederatedaccess"></a>
**CheckFederatedAccess**

Reuse a live [sederunt](#rb.sederunt) and confirm the federated sign-in reaches Google.
Checks the [sederunt](#rb.sederunt) that [novate](#rb.novate) opened against the [manor's](#rb.manor) trust, never signing in itself: with none live it refuses and names [novate](#rb.novate). It is the first thing to run, after [novate](#rb.novate), when sign-in is failing.

<a id="rb.checkmantleaccess"></a>
**CheckMantleAccess**

Confirm that a named [mantle](#rb.mantle) reaches Artifact Registry.
[Dons](#rb.don) the [governor](#rb.governor), [director](#rb.director), or [retriever](#rb.retriever) mantle in the [depot](#rb.depot), exercises the minted token against Artifact Registry, and writes the attributed audit entry, or surfaces the access deficit; useful for diagnosing access failures after a [brevet](#rb.brevet).

<a id="rb.citizen"></a>
**Citizen**

A federated operator within a [depot](#rb.depot): a principal asserted by the [manor's](#rb.manor) identity provider, never a per-user Google account.
The [citizen](#rb.citizen) is the grantable subject: the same identity is grantable in every [depot](#rb.depot) under the [manor](#rb.manor).

<a id="rb.conclave"></a>
**Conclave**

[Capture](#rb.capture) the build-tool date-cohort into one [lode](#rb.lode), the [reliquary](#rb.reliquary).
One cloud job impounds the whole co-versioned toolchain; the resulting [touchmark](#rb.touchmark) is what [yoke](#rb.yoke) records into every [vessel](#rb.vessel).

<a id="rb.conjure"></a>
**Conjure**

Cloud Build creates the image from source.
[Conjure](#rb.conjure) builds run with digest-pinned toolchains and base images on the build pool their [vessel](#rb.vessel) chooses, [tethered](#rb.tethered) or [airgap](#rb.airgap), producing full [SLSA](#rb.provenance) attestation and [SBOMs](#rb.sbom).

<a id="rb.crucible"></a>
**Crucible**

The [sentry](#rb.sentry), [pentacle](#rb.pentacle) and [bottle](#rb.bottle) running together as one unit a [nameplate](#rb.nameplate) defines; [charge](#rb.charge) starts it and [quench](#rb.quench) stops it.

<a id="rb.depot"></a>
**Depot**

The facility where container images are built and stored, in a GCP project of its own funded under the [manor](#rb.manor).

<a id="rb.director"></a>
**Director**

The role that builds and publishes [vessel](#rb.vessel) images into a [depot](#rb.depot) and manages their lifecycle.

<a id="rb.divine"></a>
**Divine**

Enumerate every [lode](#rb.lode) by [touchmark](#rb.touchmark).

<a id="rb.don"></a>
**Don**

Assume a [mantle](#rb.mantle).
Having [avowed](#rb.avow), an operator dons a named mantle to mint the short-lived service-account token that operation needs; exactly one mantle is worn per token.
[CheckMantleAccess](#rb.checkmantleaccess) reports whether a given mantle reaches Artifact Registry, or surfaces the access deficit.

<a id="rb.enclave"></a>
**Enclave**

The isolated network joining a [bottle](#rb.bottle) to its [sentry](#rb.sentry), the [bottle's](#rb.bottle) only path out.

<a id="rb.ensconce"></a>
**Ensconce**

[Capture](#rb.capture) an upstream base image into a [lode](#rb.lode).
Capture-pure and cloud-side: the [station](#rb.station) fetches no upstream bytes and no [vessel](#rb.vessel) configuration is written; electing the captured base into a [vessel](#rb.vessel) is [feoff's](#rb.feoff) separate act.

<a id="rb.escheat"></a>
**Escheat**

Sweep the [manor's](#rb.manor) [terrier](#rb.terrier) of dead records: orphaned polity slices whose [depot](#rb.depot) was [unmade](#rb.unmake), and dead-schema strays that no longer parse as [muniments](#rb.muniment).
A [payor](#rb.payor) manor-hygiene operation: it plans the strike, confirms before deleting, and is an idempotent no-op when the [terrier](#rb.terrier) is already clean. It is the mutating counterpart to the read-only [rehearse](#rb.rehearse).

<a id="rb.espy"></a>
**Espy**

Report whether a [sederunt](#rb.sederunt) is live and how much runway remains, from the local cache alone.
Read-only: never opens a [sederunt](#rb.sederunt), never prompts, touches no network.

<a id="rb.establish"></a>
**Establish**

Guided setup of a new [manor](#rb.manor). It creates the [manor's](#rb.manor) GCP project, its billing account link, the OAuth consent screen and the OAuth client through the Google Cloud Console.
[Establishing](#rb.establish) walks the [payor](#rb.payor) through the manual prerequisites before any automated operations can run.

**[fdkyclk](#rb.fdkyclk)**: the Keycloak synthetic-federation test identity provider.
Defined under Reference Nameplates, among the shipped [nameplate](#rb.nameplate) set.

<a id="rb.feoff"></a>
**Feoff**

Elect a [conjure](#rb.conjure) [vessel's](#rb.vessel) base-image anchor from an [ensconced](#rb.ensconce) [lode](#rb.lode) [touchmark](#rb.touchmark).
The ceremony is [ensconce](#rb.ensconce), [feoff](#rb.feoff), commit, [ordain](#rb.ordain); the build itself reads only the committed anchor and never re-fetches the upstream.

<a id="rb.foedus"></a>
**Foedus**

One standing trust between the [manor](#rb.manor) and an identity provider: a provider seated under the [manor's](#rb.manor) one workforce pool, with the attribute mapping that names trusted principals.
Each [foedus](#rb.foedus) is configured in its own federation [regime](#rb.regime) file ([RBRF](#rb.rbrf)) in the foedera library, and the repository selects the active one; several foedera can stand under the same pool at once.
Founded by [affiance](#rb.affiance), dissolved by [jilt](#rb.jilt).

**[Foundry](#rb.foundry)**: Recipe Bottle's remote build orchestration system.
Defined under its own heading, with [depot](#rb.depot), [vessel](#rb.vessel) and [hallmark](#rb.hallmark) beneath it.

<a id="rb.gird"></a>
**Gird**

Seat the first [governor](#rb.governor) of a freshly [levied](#rb.levy) [depot](#rb.depot).
A fresh depot has [mantle](#rb.mantle) service accounts but no admitted [citizen](#rb.citizen), so no governor yet exists to admit one; [girding](#rb.gird) is the [payor's](#rb.payor) single founding admission, the one made outside governor wielding.
Thereafter ordinary governor-wielded [brevets](#rb.brevet) take over.

<a id="rb.governor"></a>
**Governor**

The role that administers a [depot](#rb.depot), admitting [citizens](#rb.citizen) onto its [mantles](#rb.mantle) and withdrawing them.

<a id="rb.graft"></a>
**Graft**

Push a locally-built image to the [depot](#rb.depot) registry.
[Grafting](#rb.graft) uploads a local image to GAR via docker push, with no Cloud Build for the image itself, though the [about](#rb.about) and [vouch](#rb.vouch) metadata still run in Cloud Build.
Its verdict is `GRAFTED`, with no [provenance](#rb.provenance) chain.

<a id="rb.hail"></a>
**Hail**

Shell into a [sentry](#rb.sentry) container.
[Hailing](#rb.hail) opens an interactive session on the gateway, for inspecting `iptables` rules, `dnsmasq` configuration, and network state.

<a id="rb.hallmark"></a>
**Hallmark**

One build instance of a [vessel](#rb.vessel), identified by its build mode and build time, and the name its [ark](#rb.ark) stands under.

<a id="rb.ifrit"></a>
**Ifrit**

Adversarial attack [vessel](#rb.vessel) purpose-built to run inside a [bottle](#rb.bottle), seeking escape.
Named for the djinn imprisoned in a bottle.

<a id="rb.immure"></a>
**Immure**

[Capture](#rb.capture) the podman-machine disk images of one quay family into a [lode](#rb.lode).

<a id="rb.install"></a>
**Install**

Ingest OAuth client credentials from a downloaded JSON key file.
[Installing](#rb.install) triggers a browser authorization flow and stores the resulting refresh token locally with restrictive permissions (`600`).
The stored token has no scheduled expiry: it dies only by explicit revocation, six months of disuse, Google's per-client live-token cap, or the organization's sign-in policy, and the recovery for every death is [re-Installing](#rb.install) with the same JSON file.

<a id="rb.instaurate"></a>
**Instaurate**

Found the [manor's](#rb.manor) scriptable identity substrate: the one organization-level workforce pool (ensured by list-and-match against its committed [RBRW](#rb.rbrw) record) and the [terrier](#rb.terrier) bucket, after enabling the APIs and linking the billing the [payor](#rb.payor) needs.
A [payor](#rb.payor) operation (ensure-exists, idempotent, never destructive), run after [establish](#rb.establish) and [install](#rb.install), before any [affiance](#rb.affiance).

<a id="rb.jettison"></a>
**Jettison**

Delete a specific image tag from the [depot's](#rb.depot) registry.
[Jettisoning](#rb.jettison) is lower-level than [abjure](#rb.abjure): it removes a single tag rather than a complete [hallmark](#rb.hallmark) artifact set.
Used for cleanup of individual registry entries.

<a id="rb.jilt"></a>
**Jilt**

The inverse of [affiance](#rb.affiance): dissolve one [foedus](#rb.foedus), deleting its provider while the shared workforce pool stands and ending federated access for every [citizen](#rb.citizen) asserted through that trust.
A [payor](#rb.payor) ceremony, founding-rare and deliberately confirmed; [depots](#rb.depot) drawing on other foedera are untouched, [mantle](#rb.mantle) service accounts and their bindings are left in place, and admission records in the [terrier](#rb.terrier) are never erased by [jilt](#rb.jilt) churn.
Tearing down the pool itself is a manor-teardown act, deliberately not [jilt](#rb.jilt).

<a id="rb.kludge"></a>
**Kludge**

Build a [conjure](#rb.conjure) [vessel's](#rb.vessel) image locally for fast iteration, without [depot](#rb.depot) registry push.
[Kludging](#rb.kludge) produces a local Docker image for development and testing without involving Cloud Build or the [depot](#rb.depot): each base image is the public upstream the [vessel](#rb.vessel) declares, pulled to the [station](#rb.station) where it is not already there, and no sign-in is asked for.
A base captured into the [depot](#rb.depot) serves a cloud build alone, and a [vessel](#rb.vessel) built from an image of another [vessel](#rb.vessel) has no local build.
It builds for the [station's](#rb.station) own platform alone; an image for another platform is [conjured](#rb.conjure) in Cloud Build.
The resulting image can be used to [charge](#rb.charge) a [crucible](#rb.crucible) directly.

<a id="rb.levy"></a>
**Levy**

Provision a new [depot's](#rb.depot) GCP infrastructure.
[Levying](#rb.levy) creates the GCP project, artifact registry and build worker pools, raises the three [mantle](#rb.mantle) service accounts with their resource authority granted and frozen, opens the depot's record folder in the [terrier](#rb.terrier), and enables the registry's data access audit trail at birth.
This is a [payor](#rb.payor) operation that binds [regime](#rb.regime) configuration to real cloud resources.

<a id="rb.listdepots"></a>
**ListDepots**

Inventory the [depots](#rb.depot) visible to the current [payor](#rb.payor) credentials.
Shows each depot's moniker and state, those awaiting deletion among them, with a total count.

<a id="rb.lode"></a>
**Lode**

A project-owned copy of an upstream artifact (a base image, a builder tool, an OS substrate, a VM disk image), captured once into the [depot's](#rb.depot) registry and held with a provenance record.
A [lode](#rb.lode) is the captured-side parallel of a [hallmark](#rb.hallmark) (the unit of a *captured* image where a [hallmark](#rb.hallmark) is the unit of a *built* one), and records its upstream source, the exact digest captured, and a trust grade stating how strongly the bytes can be re-verified (see [Disappearing Upstream Images](#rb.disappearingupstream)).

<a id="rb.manor"></a>
**Manor**

The [payor's](#rb.payor) administrative seat, holding the billing account and OAuth client, under which every [depot](#rb.depot) is created and funded.

<a id="rb.mantle"></a>
**Mantle**

A standing administrative office ([governor](#rb.governor), [director](#rb.director), or [retriever](#rb.retriever)) realized as a Google service account whose resource authority is granted once at [levy](#rb.levy) and frozen there.
A [citizen](#rb.citizen) [dons](#rb.don) one mantle at a time, and the mantle worn is that token's entire blast radius.
A mantle is worn, never issued as a file: there is no key to leak.

<a id="rb.mitre"></a>
**Mitre**

Record a fresh [hallmark](#rb.hallmark) into a [nameplate's](#rb.nameplate) [sentry](#rb.sentry) or [bottle](#rb.bottle) hallmark line.
The chain's terminus (in the joiner's sense, the joint that closes a frame): what [charge](#rb.charge) consumes is exactly what was [mitred](#rb.mitre) and committed.
[Kludge](#rb.kludge) composes a [mitre](#rb.mitre) automatically; after a cloud [ordain](#rb.ordain), the new [hallmark](#rb.hallmark) is [mitred](#rb.mitre) explicitly.

**[moriah](#rb.moriah)**: the adversarial testing [nameplate](#rb.nameplate) for the airgap supply chain.
Defined under Reference Nameplates, among the shipped [nameplate](#rb.nameplate) set.

<a id="rb.muniment"></a>
**Muniment**

One [terrier](#rb.terrier) entry: the record that a given [citizen](#rb.citizen) holds a given [mantle](#rb.mantle) (in the old sense, a deed kept as proof of a right).
A muniment names a holding, not a secret; with no keys minted, there is nothing secret to store.

<a id="rb.nameplate"></a>
**Nameplate**

The configuration that ties a [sentry](#rb.sentry) and a [bottle](#rb.bottle) together into one runnable [crucible](#rb.crucible), named by its moniker.

**[nineveh](#rb.nineveh)**: a Kroki diagram render server.
Defined under Reference Nameplates, among the shipped [nameplate](#rb.nameplate) set.

<a id="rb.novate"></a>
**Novate**

Open a fresh, full-window [sederunt](#rb.sederunt), extinguishing any standing one.
The one road to a [sederunt](#rb.sederunt), run before cloud work, and the named remedy when an operation finds none live or the runway gate refuses a reuse, signed in like any [avowal](#rb.avow).

<a id="rb.oauthprobe"></a>
**OAuthProbe**

Test [payor](#rb.payor) OAuth authentication.
It verifies that the stored refresh token can obtain a valid access token; a failed probe's remedy is [re-Installing](#rb.install) the credential.

<a id="rb.ordain"></a>
**Ordain**

Create a [hallmark](#rb.hallmark): the production build operation.
[Ordaining](#rb.ordain) is mode-aware: it [conjures](#rb.conjure), [annexes](#rb.annex), or [grafts](#rb.graft) depending on the [vessel's](#rb.vessel) configuration, and chains the metadata and [vouch](#rb.vouch) stages after the build.
Each [ordain](#rb.ordain) produces an image in the [depot](#rb.depot) registry with its [about](#rb.about) artifact and its mode's verification record.

<a id="rb.payor"></a>
**Payor**

The role that establishes the [manor](#rb.manor) and funds [depots](#rb.depot) through it, authenticating by OAuth rather than by federated sign-in.

<a id="rb.pentacle"></a>
**Pentacle**

The privileged container that prepares the network namespace the [bottle](#rb.bottle) shares, routing all its traffic through the [sentry](#rb.sentry).

<a id="rb.plumb"></a>
**Plumb**

Inspect an artifact's [provenance](#rb.provenance): [SBOM](#rb.sbom), build info, and [vouch](#rb.vouch) results.
[Plumbing](#rb.plumb) provides full transparency into how an image was built and what it contains.
Two views are available: full ([SBOM](#rb.sbom), build info, Dockerfile) and compact (trust-posture summary).

**[pluml](#rb.pluml)**: a PlantUML diagram server.
Defined under Reference Nameplates, among the shipped [nameplate](#rb.nameplate) set.

<a id="rb.pouch"></a>
**Pouch**

Build context packaged as a `FROM scratch` OCI image and pushed to the [depot's](#rb.depot) registry before a Cloud Build job runs.
The [director](#rb.director) controls what enters the [pouch](#rb.pouch) (Dockerfile, context files, build scripts), and the cloud receives only what the [pouch](#rb.pouch) contains.
This is the security boundary between the [station](#rb.station) and build infrastructure.

<a id="rb.presage"></a>
**Presage**

Show what an [immure](#rb.immure) would capture for one quay family, without capturing anything.

<a id="rb.quench"></a>
**Quench**

Stop and clean up the containers of a [charged](#rb.charge) [crucible](#rb.crucible).
[Quenching](#rb.quench) tears down the [crucible](#rb.crucible) and removes the network resources created during [charging](#rb.charge).
Containers remember the working tree that [charged](#rb.charge) them: [charging](#rb.charge) refuses over another tree's live [crucible](#rb.crucible), and [quenching](#rb.quench) one names its owner and asks before proceeding.

<a id="rb.quota"></a>
**Quota**

Review the [depot's](#rb.depot) Cloud Build capacity: whether its concurrent build CPU quota aligns with the build machine type and the parallel builds you want.

<a id="rb.rack"></a>
**Rack**

Shell into a [bottle](#rb.bottle) container.
[Racking](#rb.rack) opens an interactive session inside the running workload, for debugging, inspecting state, or running commands as the [bottle](#rb.bottle) user would experience them.

<a id="rb.rbrd"></a>
**RBRD**

[Depot](#rb.depot) identity (cloud prefix, depot moniker, GCP region, Cloud Build pool machine type), populated during [levy](#rb.levy) and frozen for the depot's productive lifetime; changing any field after [levy](#rb.levy) requires a fresh [depot](#rb.depot).

<a id="rb.rbrf"></a>
**RBRF**

[Per-Foedus](#rb.foedus) federation trust: issuer, client ID, attribute mapping, and acquisition mechanism for one identity provider.
One file per standing [foedus](#rb.foedus) in the foedera library; carries no secrets.

<a id="rb.rbrn"></a>
**RBRN**

[Per-Nameplate](#rb.nameplate) [crucible](#rb.crucible) configuration mapping two [vessels](#rb.vessel) ([sentry](#rb.sentry) and [bottle](#rb.bottle)) with runtime and [hallmark](#rb.hallmark) assignments.

<a id="rb.rbro"></a>
**RBRO**

[Payor](#rb.payor) OAuth credentials: client secret and refresh token.
Not in the repo.

<a id="rb.rbrp"></a>
**RBRP**

[Manor](#rb.manor) identity: billing account, OAuth client ID, operator email, and the [manor's](#rb.manor) GCP project.
In the repo.

<a id="rb.rbrr"></a>
**RBRR**

Repository-wide configuration: runtime container prefix, vessel directory, container DNS, Cloud Build timeout, secrets directory, public docs URL.

<a id="rb.rbrv"></a>
**RBRV**

[Vessel](#rb.vessel) configuration specifying [annex](#rb.annex), [conjure](#rb.conjure), or [graft](#rb.graft) mode for creating [hallmarks](#rb.hallmark).

<a id="rb.rbrw"></a>
**RBRW**

[Manor](#rb.manor) workforce-pool record: GCP organization ID, pool ID, session duration.
In the repo; all public identifiers.
[Instaurate](#rb.instaurate) founds the live pool and reconciles it against this committed record.

<a id="rb.recognosce"></a>
**Recognosce**

Read-only proof that a [depot's](#rb.depot) founding stands whole.
Confirms the three [mantle](#rb.mantle) service accounts, their capability-sets, and the audit configuration against live GCP; run it after a [levy](#rb.levy), or any time the founding is in doubt.

<a id="rb.regime"></a>
**Regime**

A structured family of configuration: a `.env` file of values, each typed and validated, with its own render and validate commands.

<a id="rb.rehearse"></a>
**Rehearse**

Recount the [terrier](#rb.terrier).
A read-only [governor](#rb.governor) operation that lists every [muniment](#rb.muniment) (which [citizens](#rb.citizen) hold which [mantles](#rb.mantle)) across the whole [manor](#rb.manor), mutating nothing.

<a id="rb.rekon"></a>
**Rekon**

Report which of a [hallmark's](#rb.hallmark) artifacts stand in the [depot](#rb.depot) registry.
[Rekon](#rb.rekon) is a [director](#rb.director) diagnostic that shows what exists under one [hallmark](#rb.hallmark) without health interpretation.
Where [tally](#rb.tally) groups [hallmarks](#rb.hallmark) by status, [rekon](#rb.rekon) shows one [hallmark's](#rb.hallmark) artifacts.

<a id="rb.reliquary"></a>
**Reliquary**

The [depot's](#rb.depot) dated cohort of builder tool images (`gcloud`, `gcrane`, `syft`, and their peers), [captured](#rb.capture) together as one co-versioned [lode](#rb.lode) by [conclave](#rb.conclave).
Cloud Build jobs run their steps from its members rather than pulling tools from upstream, and each [vessel](#rb.vessel) pins the [reliquary](#rb.reliquary) it builds with by [yoking](#rb.yoke) its [touchmark](#rb.touchmark) into the [vessel](#rb.vessel) [regime](#rb.regime).

<a id="rb.retriever"></a>
**Retriever**

The most constrained role, with read-only access to a [depot's](#rb.depot) registry, pulling images for local use.

<a id="rb.scry"></a>
**Scry**

Observe network traffic across [crucible](#rb.crucible) containers.
[Scrying](#rb.scry) captures packets on the [crucible's](#rb.crucible) network interfaces, for verifying that blocked traffic is actually blocked, diagnosing connectivity issues, or watching the [sentry's](#rb.sentry) filtering in action.

<a id="rb.sederunt"></a>
**Sederunt**

The time-bounded session an [avowal](#rb.avow) opens: the workforce-pool window (15 minutes to 12 hours) within which [mantles](#rb.mantle) can be [donned](#rb.don).
No federated operation runs outside a live [sederunt](#rb.sederunt); when one lapses the next token mint fails loud rather than reaching for a stored secret.
Reuse of a standing [sederunt](#rb.sederunt) is runway-gated: an operation refuses to start on a [sederunt](#rb.sederunt) too near its lapse, or with none live, and names [novate](#rb.novate) as the remedy.

<a id="rb.sentry"></a>
**Sentry**

The security container that enforces a [crucible's](#rb.crucible) network policy with DNS and IP filtering, the [bottle's](#rb.bottle) sole gateway.

<a id="rb.sortie"></a>
**Sortie**

One named escape attempt in the [ifrit's](#rb.ifrit) repertoire: a single attack vector, carried through end to end, returning its own verdict on whether the [sentry's](#rb.sentry) containment held.

**[srjcl](#rb.srjcl)**: a Jupyter notebook server.
Defined under Reference Nameplates, among the shipped [nameplate](#rb.nameplate) set.

<a id="rb.station"></a>
**Station**

The machine you run Recipe Bottle's commands on, described by its [BURS](#rb.burs) station file.
Any machine carrying a station file is a station; the one you type on is the usual case.

<a id="rb.summon"></a>
**Summon**

Pull a [hallmark's](#rb.hallmark) images from the [depot](#rb.depot) to your local machine.
The [retriever](#rb.retriever) [summons](#rb.summon) each artifact the [hallmark](#rb.hallmark) carries for local use. This is the final step before a [hallmark's](#rb.hallmark) image can be used in a [crucible](#rb.crucible).

<a id="rb.tabtarget"></a>
**Tabtarget**

A shell script in `tt/` that launches one operation, named so that tab completion finds the command you want.

**[tadmor](#rb.tadmor)**: the adversarial testing [nameplate](#rb.nameplate) for daily iteration.
Defined under Reference Nameplates, among the shipped [nameplate](#rb.nameplate) set.

<a id="rb.tally"></a>
**Tally**

Inventory [hallmarks](#rb.hallmark) in the [depot](#rb.depot) registry by health status.
[Tallying](#rb.tally) shows which are vouched, which are pending, and which are incomplete.
It is a [retriever](#rb.retriever) operation.

<a id="rb.terrier"></a>
**Terrier**

The [manor's](#rb.manor) register of who holds what: one [muniment](#rb.muniment) per [citizen](#rb.citizen) and [mantle](#rb.mantle) held, across every [depot](#rb.depot).
Read by [rehearse](#rb.rehearse); written by the admission acts.

**[Tethered](#rb.tethered)**: the [depot](#rb.depot) build pool left at Cloud Build's default egress.
Defined under [depot](#rb.depot), with the two build egress profiles it supports.

<a id="rb.theurge"></a>
**Theurge**

The test orchestrator that runs on the host outside the [crucible](#rb.crucible), [charging](#rb.charge) it with the [ifrit](#rb.ifrit) as its [bottle](#rb.bottle) and dispatching curated escape attempts.

<a id="rb.touchmark"></a>
**Touchmark**

The identifier of a [lode](#rb.lode): the handle a consumer pins to use a specific captured artifact.
The shared `-mark` ending signals the kinship with [hallmark](#rb.hallmark): a [hallmark](#rb.hallmark) names what was built, a [touchmark](#rb.touchmark) names what was captured.

<a id="rb.transit"></a>
**Transit**

The uplink network reaching the [station](#rb.station) and the world beyond, on which only the [sentry](#rb.sentry) stands.

<a id="rb.underpin"></a>
**Underpin**

[Capture](#rb.capture) a vendor WSL root filesystem into a [lode](#rb.lode).

<a id="rb.unmake"></a>
**Unmake**

Destroy a [depot's](#rb.depot) GCP infrastructure: project, artifact registry, and all contents.
[Unmaking](#rb.unmake) is the reverse of [levying](#rb.levy).
This is a [payor](#rb.payor) operation; the project enters Google's thirty-day deletion retention, recoverable only within that window.

<a id="rb.unseat"></a>
**Unseat**

Withdraw one [mantle](#rb.mantle) from a [citizen](#rb.citizen).
A [governor](#rb.governor) operation that removes the don binding but leaves the [citizen's](#rb.citizen) standing in the [depot](#rb.depot) intact; a [citizen](#rb.citizen) [unseated](#rb.unseat) of every mantle is suspended, not erased, and cheap to [brevet](#rb.brevet) again.

<a id="rb.vessel"></a>
**Vessel**

A specification for a container image, built from source, mirrored from upstream, or pushed from local.

<a id="rb.vouch"></a>
**Vouch**

Record a [hallmark's](#rb.hallmark) mode-aware verification results.
[Conjure](#rb.conjure) builds receive full [SLSA provenance](#rb.provenance) verification, [annex](#rb.annex) builds receive digest-pin verification, and [graft](#rb.graft) builds receive a `GRAFTED` verdict with no [provenance](#rb.provenance) chain.
[Ordain](#rb.ordain) vouches as it builds, and the [director](#rb.director) can vouch every [hallmark](#rb.hallmark) still pending in one batch.

<a id="rb.wrest"></a>
**Wrest**

Pull a specific image from the [depot](#rb.depot) registry by reference.
[Wresting](#rb.wrest) is a direct [director](#rb.director) pull without [vouch](#rb.vouch) verification, used when you need a specific image regardless of attestation status.

<a id="rb.yoke"></a>
**Yoke**

Record a [reliquary](#rb.reliquary) [touchmark](#rb.touchmark) into every [vessel's](#rb.vessel) [regime](#rb.regime) in one wildcard pass.
After a [conclave](#rb.conclave), yoking pins which dated toolchain the [vessel](#rb.vessel) builds run from.
