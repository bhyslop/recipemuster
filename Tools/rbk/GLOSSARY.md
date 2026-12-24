<a id="rb.abjure"></a>
**Abjure**

Remove a [hallmark's](#rb.hallmark) artifacts from the registry of its [depot](#rb.depot), every artifact of its [ark](#rb.ark) deleted as a coherent unit.
[Abjuring](#rb.abjure) is the reverse of [ordain](#rb.ordain): it formally renounces a build instance.
The [director](#rb.director) [abjures](#rb.abjure) [hallmarks](#rb.hallmark) that are superseded, broken, or no longer needed.

<a id="rb.affiance"></a>
**Affiance**

Betroth the [manor](#rb.manor) to an external identity provider by seating a [foedus](#rb.foedus): a provider with its attribute mapping under the [manor's](#rb.manor) standing workforce pool.
A [payor](#rb.payor) ceremony with founding gravity, run once per [foedus](#rb.foedus); the pool it hangs under must already stand ([instaurate](#rb.instaurate)), and it is the trust every federated sign-in through that provider depends on.

<a id="rb.airgap"></a>
**Airgap**

The build worker pool of a [depot](#rb.depot) whose configuration sets `egressOption` to `NO_PUBLIC_EGRESS`, and the build egress mode a [vessel](#rb.vessel) names to build there.
Google states that the setting removes the pool's access to the public internet ([Cloud Build: private pools in a private network](https://docs.cloud.google.com/build/docs/private-pools/use-in-private-network)), and its pages name no Google service the pool still reaches.
Measured on one depot's pool, none of the addresses outside Google asked of it answered, Docker Hub's own registry among them, while these addresses Google fronts did: its storage, its APIs, its registries, names under its Cloud Run, App Engine and Cloud Functions domains, and its mirror of Docker Hub, which served an image manifest over plain HTTPS.
In the same measurement a build step there read a public object from another owner's bucket, and so did a `RUN` instruction of a Dockerfile built there.
Not known: whether data can be written out through a Google service, and by which road the pool reaches Google.
Every [vouch](#rb.vouch) runs here, and so does each [ordain](#rb.ordain) whose [vessel](#rb.vessel) names it.

<a id="rb.annex"></a>
**annex**

The [vessel](#rb.vessel) mode that mirrors an upstream image pinned by digest.
The image is captured at that exact digest into the registry of the [depot](#rb.depot), and trust in it rests on verifying the digest pin rather than on build provenance.

<a id="rb.anoint"></a>
**Anoint**

Rewrite the image reference of a [graft](#rb.graft) [vessel](#rb.vessel) from the chained facts of a fresh build.
The grafted image's provenance begins here, on the [station](#rb.station), before [graft](#rb.graft) pushes it.

<a id="rb.ark"></a>
**Ark**

The set of artifacts one [hallmark](#rb.hallmark) stands as in the [depot](#rb.depot) registry, led by its image, its [Ark About Artifact](#rb.ark-about-artifact) and its [vouch](#rb.vouch) verdict, and removed together by [abjure](#rb.abjure).

<a id="rb.ark-about-artifact"></a>
**Ark About Artifact**

The artifact beside a [hallmark](#rb.hallmark) image that holds its build metadata: a software bill of materials for each platform, the build info and the build recipe.
Every [ordain](#rb.ordain) produces one alongside the image.

<a id="rb.ark-pouch-artifact"></a>
**Ark Pouch Artifact**

Build context packaged as a `FROM scratch` OCI image and pushed to the registry of the [depot](#rb.depot) before a Cloud Build job runs.
The [director](#rb.director) controls what enters it (Dockerfile, context files, build scripts), and the cloud receives only what it contains.
This is the security boundary between the [station](#rb.station) and build infrastructure.

<a id="rb.attaint"></a>
**Attaint**

Expel a [citizen](#rb.citizen) from a [depot](#rb.depot) entirely.
The maximal withdrawal, wielded by a [governor](#rb.governor): it [unseats](#rb.unseat) every mantle the [citizen](#rb.citizen) holds and sweeps the depot-scoped grant that [unseat](#rb.unseat) leaves behind.
Removing the principal at the identity provider remains the IdP administrator's act.

<a id="rb.attribution"></a>
**Attribution**

The data access attribution trail of a [depot](#rb.depot): its registry's recent audit entries, each naming the acting [mantle](#rb.mantle) service account and the federated [citizen](#rb.citizen) behind it, the durable proof that every act traces to a person.

<a id="rb.augur"></a>
**Augur**

Inspect the members of one [lode](#rb.lode) and decode its provenance envelope.

<a id="rb.avow"></a>
**Avow**

Sign in for a session.
An [avowal](#rb.avow) is a fresh federated authentication against the [manor's](#rb.manor) identity provider that opens a [sederunt](#rb.sederunt).
It is not a [tabtarget](#rb.tabtarget) of its own: [novate](#rb.novate) is the one road to it, a person completing the sign-in wherever they are, and a [novation](#rb.novate) nobody attends waits out the sign-in's expiry and fails loud.
A cloud operation finding no live [sederunt](#rb.sederunt) never signs in on its own: it refuses and names [novate](#rb.novate), so a sign-in never starts inside a long command.

<a id="rb.banish"></a>
**Banish**

Delete a whole [lode](#rb.lode) from the registry.

<a id="rb.bottle-container"></a>
**Bottle Container**

Your workload container in a [crucible](#rb.crucible), running unmodified with no network path but through the [Sentry Container](#rb.sentry-container).

<a id="rb.brevet"></a>
**Brevet**

Admit a [citizen](#rb.citizen) onto a [mantle](#rb.mantle) in a [depot](#rb.depot).
The everyday admission act, wielded by a [governor](#rb.governor): it enters the grant as a [muniment](#rb.muniment), then ensures the cloud binding that lets the principal [don](#rb.don) that mantle.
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

The act of mirroring an upstream artifact into the registry of your [depot](#rb.depot) as a [lode](#rb.lode), so builds draw from project-owned copies rather than depending on third-party registry availability at build time.
Each artifact kind (base image, builder toolset, OS substrate, VM disk image) has its own operation, but every one produces the same thing: a [lode](#rb.lode) holding its provenance, named by its [touchmark](#rb.touchmark).

<a id="rb.ccyolo"></a>
**ccyolo**

The Claude Code sandbox [nameplate](#rb.nameplate), for network-contained AI development.
It pairs the [Sentry Container](#rb.sentry-container) with a Claude Code [Bottle Container](#rb.bottle-container) under an allowlist admitting Anthropic's service: SSH entry from the [station](#rb.station), OAuth sign-in by copy and paste, everything else blocked.
Its images are built locally and never in the cloud, so it needs no cloud account, [manor](#rb.manor) or [depot](#rb.depot), and the onboarding's first hands-on track teaches the [crucible](#rb.crucible) lifecycle with it.

<a id="rb.census"></a>
**Census**

The identity provider regarded as the authoritative population of [citizens](#rb.citizen): who exists, as distinct from the [terrier](#rb.terrier), which says who holds what.
A concept of the model rather than an operation: [Recipe Bottle](#rb.recipebottle) never enumerates the [census](#rb.census) itself; that roll lives in the IdP.

<a id="rb.charge"></a>
**Charge**

Start a [crucible](#rb.crucible) defined by a [nameplate](#rb.nameplate).
It brings up the [crucible](#rb.crucible) in dependency order: the [Sentry Container](#rb.sentry-container) first, then the [Pentacle Container](#rb.pentacle-container), each healthy before the next starts, then the [Bottle Container](#rb.bottle-container) with its network already constrained.

<a id="rb.checkfederatedaccess"></a>
**CheckFederatedAccess**

Reuse a live [sederunt](#rb.sederunt) and confirm the federated sign-in reaches Google.
It checks the [sederunt](#rb.sederunt) that [novate](#rb.novate) opened against the [manor's](#rb.manor) trust, never signing in itself: with none live it refuses and names [novate](#rb.novate).
It is the first thing to run, after [novate](#rb.novate), when sign-in is failing.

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

Capture the build-tool date-cohort into one [lode](#rb.lode), the reliquary.
One cloud job impounds the whole co-versioned toolchain; the resulting [touchmark](#rb.touchmark) is what [yoke](#rb.yoke) records into every [vessel](#rb.vessel).

<a id="rb.conjure"></a>
**conjure**

The [vessel](#rb.vessel) mode in which Cloud Build creates the image from source.
Its builds run with digest-pinned toolchains and base images on the build pool their [vessel](#rb.vessel) chooses, [tethered](#rb.tethered) or [airgap](#rb.airgap), producing full SLSA attestation and a software bill of materials.

<a id="rb.crucible"></a>
**Crucible**

The [Sentry Container](#rb.sentry-container), [Pentacle Container](#rb.pentacle-container) and [Bottle Container](#rb.bottle-container) running together as one unit a [nameplate](#rb.nameplate) defines; [charge](#rb.charge) starts it and [quench](#rb.quench) stops it.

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
Once an [avowal](#rb.avow) has opened a [sederunt](#rb.sederunt), an operator dons a named mantle to mint the short-lived service-account token that operation needs; exactly one mantle is worn per token.
[CheckMantleAccess](#rb.checkmantleaccess) reports whether a given mantle reaches Artifact Registry, or surfaces the access deficit.

<a id="rb.enclave-network"></a>
**Enclave Network**

The isolated network joining a [Bottle Container](#rb.bottle-container) to its [Sentry Container](#rb.sentry-container), the [Bottle Container's](#rb.bottle-container) only path out.

<a id="rb.ensconce"></a>
**Ensconce**

Capture an upstream base image into a [lode](#rb.lode).
Capture-pure and cloud-side: the [station](#rb.station) fetches no upstream bytes and no [vessel](#rb.vessel) configuration is written; electing the captured base into a [vessel](#rb.vessel) is the separate act of [feoff](#rb.feoff).

<a id="rb.escheat"></a>
**Escheat**

Sweep the [manor's](#rb.manor) [terrier](#rb.terrier) of dead records: orphaned polity slices whose [depot](#rb.depot) was [unmade](#rb.unmake), and dead-schema strays that no longer parse as [muniments](#rb.muniment).
A [payor](#rb.payor) manor-hygiene operation: it plans the strike, confirms before deleting, and is an idempotent no-op when the [terrier](#rb.terrier) is already clean.
It is the mutating counterpart to the read-only [rehearse](#rb.rehearse).

<a id="rb.espy"></a>
**Espy**

Report whether a [sederunt](#rb.sederunt) is live and how much runway remains, from the local cache alone.
Read-only: never opens a [sederunt](#rb.sederunt), never prompts, touches no network.

<a id="rb.establish"></a>
**Establish**

Guided setup of a new [manor](#rb.manor).
It walks the [payor](#rb.payor) through creating the [manor's](#rb.manor) GCP project, its billing account link, the OAuth consent screen and the OAuth client in the Google Cloud Console, the manual prerequisites before any automated operation can run.

<a id="rb.fdkyclk"></a>
**fdkyclk**

The Keycloak synthetic-federation test identity provider.
It pairs the [Sentry Container](#rb.sentry-container) with a [conjure](#rb.conjure) mode Keycloak [Bottle Container](#rb.bottle-container) that mints programmatic OIDC tokens, the self-contained identity provider the federation test-bed [charges](#rb.charge) to prove federated sign-in end to end without a corporate identity tenant.
It has no outbound network, and its entry is from the [station](#rb.station) only.
It is a synthetic test identity provider and no security boundary: its signing key and client secret are committed in the repository by design, so no production federation may trust it.

<a id="rb.feoff"></a>
**Feoff**

Elect the base-image anchor of a [conjure](#rb.conjure) [vessel](#rb.vessel) from the [touchmark](#rb.touchmark) of a base-image [lode](#rb.lode).
The ceremony is [ensconce](#rb.ensconce), [feoff](#rb.feoff), commit, [ordain](#rb.ordain); the build itself reads only the committed anchor and never re-fetches the upstream.

<a id="rb.foedus"></a>
**Foedus**

One standing trust between the [manor](#rb.manor) and an identity provider: a provider seated under the [manor's](#rb.manor) one workforce pool, with the attribute mapping that names trusted principals.
Each [foedus](#rb.foedus) is configured in its own [RBRF Regime](#rb.rbrf-regime) file in the [foedera](#rb.foedus) library, and the repository selects the active one; several [foedera](#rb.foedus) can stand under the same pool at once.
Founded by [affiance](#rb.affiance), dissolved by [jilt](#rb.jilt).

<a id="rb.foundry"></a>
**Foundry**

Recipe Bottle's remote build orchestration system, producing, attesting and distributing container images through Google Cloud Build and Google Artifact Registry.
It encompasses [depots](#rb.depot), [vessels](#rb.vessel) and the tracking of each [hallmark](#rb.hallmark).
Three [vessel](#rb.vessel) modes determine how images enter a [depot](#rb.depot): [conjure](#rb.conjure) (build from source with SLSA provenance, with or without public egress as each [vessel](#rb.vessel) elects), [annex](#rb.annex) (digest-pinned upstream mirror), and [graft](#rb.graft) (local push).
Its peer is the [crucible](#rb.crucible), which handles local runtime containment.

<a id="rb.gird"></a>
**Gird**

Seat the first [governor](#rb.governor) of a [depot](#rb.depot) fresh from its [levy](#rb.levy).
A fresh depot has [mantle](#rb.mantle) service accounts but no admitted [citizen](#rb.citizen), so no governor yet exists to admit one; this is the [payor's](#rb.payor) single founding admission, the one made outside governor wielding.
Thereafter ordinary governor-wielded [brevets](#rb.brevet) take over.

<a id="rb.governor"></a>
**Governor**

The role that administers a [depot](#rb.depot), admitting [citizens](#rb.citizen) onto its [mantles](#rb.mantle) and withdrawing them.

<a id="rb.graft"></a>
**graft**

The [vessel](#rb.vessel) mode that pushes a locally built image to the [depot](#rb.depot) registry.
The image goes to GAR via docker push, with no Cloud Build for the image itself, though its metadata and its [vouch](#rb.vouch) still run in Cloud Build.
Its verdict is `GRAFTED`, with no provenance chain.

<a id="rb.hail"></a>
**Hail**

Shell into a [Sentry Container](#rb.sentry-container).
It opens an interactive session on the gateway, for inspecting `iptables` rules, `dnsmasq` configuration, and network state.

<a id="rb.hallmark"></a>
**Hallmark**

One build instance of a [vessel](#rb.vessel), identified by its build mode and build time, and the name its [ark](#rb.ark) stands under.

<a id="rb.ifrit"></a>
**Ifrit**

Adversarial attack [vessel](#rb.vessel) purpose-built to run inside a [Bottle Container](#rb.bottle-container), seeking escape.
Named for the djinn imprisoned in a bottle.

<a id="rb.immure"></a>
**Immure**

Capture the podman-machine disk images of one quay family into a [lode](#rb.lode).

<a id="rb.install"></a>
**Install**

Ingest OAuth client credentials from a downloaded JSON key file.
It triggers a browser authorization flow and stores the resulting refresh token locally with restrictive permissions (`600`).
The stored token has no scheduled expiry: it dies only by explicit revocation, six months of disuse, Google's per-client live-token cap, or the organization's sign-in policy, and the recovery for every death is to [install](#rb.install) again with the same JSON file.

<a id="rb.instaurate"></a>
**Instaurate**

Found the [manor's](#rb.manor) scriptable identity substrate: the one organization-level workforce pool (ensured by list-and-match against its committed [RBRW Regime](#rb.rbrw-regime) record) and the [terrier](#rb.terrier) bucket, after enabling the APIs and linking the billing the [payor](#rb.payor) needs.
A [payor](#rb.payor) operation (ensure-exists, idempotent, never destructive), run after [establish](#rb.establish) and [install](#rb.install), before any [affiance](#rb.affiance).

<a id="rb.jettison"></a>
**Jettison**

Delete a specific image tag from the registry of the [depot](#rb.depot).
It is lower-level than [abjure](#rb.abjure): it removes a single tag rather than a complete [hallmark](#rb.hallmark) artifact set.
Used for cleanup of individual registry entries.

<a id="rb.jilt"></a>
**Jilt**

The inverse of [affiance](#rb.affiance): dissolve one [foedus](#rb.foedus), deleting its provider while the shared workforce pool stands and ending federated access for every [citizen](#rb.citizen) asserted through that trust.
A [payor](#rb.payor) ceremony, founding-rare and deliberately confirmed; [depots](#rb.depot) drawing on other [foedera](#rb.foedus) are untouched, [mantle](#rb.mantle) service accounts and their bindings are left in place, and admission records in the [terrier](#rb.terrier) are never erased by [jilt](#rb.jilt) churn.
Tearing down the pool itself is a manor-teardown act, deliberately not [jilt](#rb.jilt).

<a id="rb.kludge"></a>
**Kludge**

Build the image of a [conjure](#rb.conjure) [vessel](#rb.vessel) locally for fast iteration, without [depot](#rb.depot) registry push.
It produces a local Docker image for development and testing without involving Cloud Build or the [depot](#rb.depot): each base image is the public upstream the [vessel](#rb.vessel) declares, pulled to the [station](#rb.station) where it is not already there, and no sign-in is asked for.
A base captured into the [depot](#rb.depot) serves a cloud build alone, and a [vessel](#rb.vessel) built from an image of another [vessel](#rb.vessel) has no local build.
It builds for the [station's](#rb.station) own platform alone; an image for another platform is built in Cloud Build.
The resulting image can be used to [charge](#rb.charge) a [crucible](#rb.crucible) directly.

<a id="rb.levy"></a>
**Levy**

Provision the GCP infrastructure of a new [depot](#rb.depot).
It creates the GCP project, artifact registry and build worker pools, raises the three [mantle](#rb.mantle) service accounts with their resource authority granted and frozen, opens the depot's record folder in the [terrier](#rb.terrier), and enables the registry's data access audit trail at birth.
This is a [payor](#rb.payor) operation that binds [regime](#rb.regime) configuration to real cloud resources.

<a id="rb.listdepots"></a>
**ListDepots**

Inventory the [depots](#rb.depot) visible to the current [payor](#rb.payor) credentials.
Shows each depot's moniker and state, those awaiting deletion among them, with a total count.

<a id="rb.lode"></a>
**Lode**

A project-owned copy of an upstream artifact (a base image, a builder tool, an OS substrate, a VM disk image), captured once into the registry of the [depot](#rb.depot) and held with a provenance record.
A [lode](#rb.lode) is the captured-side parallel of a [hallmark](#rb.hallmark) (the unit of a *captured* image where a [hallmark](#rb.hallmark) is the unit of a *built* one), and records its upstream source, the exact digest captured, and a trust grade stating how strongly the bytes can be re-verified, as "Registry Churn and Disappearing Upstream Images" in the project's `README.md` explains.

<a id="rb.log"></a>
**Log**

One of the files holding the full terminal output of a [tabtarget](#rb.tabtarget) run, in the directory `BURS_LOG_DIR` names in your [BURS](#rb.burs) station file.
Each run writes three: a stable-name file every dispatch overwrites, a per-command file the next run of the same command overwrites, and a timestamped historical file that is never overwritten, the one to read.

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

Record a fresh [hallmark](#rb.hallmark) into the [Sentry Container](#rb.sentry-container) or [Bottle Container](#rb.bottle-container) hallmark line of a [nameplate](#rb.nameplate).
The chain's terminus (in the joiner's sense, the joint that closes a frame): what [charge](#rb.charge) consumes is exactly what was [mitred](#rb.mitre) and committed.
[Kludge](#rb.kludge) composes a [mitre](#rb.mitre) automatically; after a cloud [ordain](#rb.ordain), the new [hallmark](#rb.hallmark) is [mitred](#rb.mitre) explicitly.

<a id="rb.moriah"></a>
**moriah**

The adversarial testing [nameplate](#rb.nameplate) for the airgap supply chain.
It pairs the [Sentry Container](#rb.sentry-container) with the [ifrit](#rb.ifrit) attack [vessel](#rb.vessel) under the same restrictive allowlist as [tadmor](#rb.tadmor), its [Bottle Container](#rb.bottle-container) built end to end on the [airgap](#rb.airgap) pool.
The [theurge](#rb.theurge) runs the same escape attempts against it as against [tadmor](#rb.tadmor), validating that containment holds identically when the supply chain produces the inputs.

<a id="rb.muniment"></a>
**Muniment**

One [terrier](#rb.terrier) entry: the record that a given [citizen](#rb.citizen) holds a given [mantle](#rb.mantle) (in the old sense, a deed kept as proof of a right).
A muniment names a holding, not a secret; with no keys minted, there is nothing secret to store.

<a id="rb.nameplate"></a>
**Nameplate**

The configuration that ties a [Sentry Container](#rb.sentry-container) and a [Bottle Container](#rb.bottle-container) together into one runnable [crucible](#rb.crucible), named by its moniker.

<a id="rb.nineveh"></a>
**nineveh**

A Kroki diagram render server, for Graphviz, PlantUML and D2, that needs no outbound network.
It pairs the [Sentry Container](#rb.sentry-container) with an [annex](#rb.annex) mode Kroki [Bottle Container](#rb.bottle-container) under the same disabled egress as [pluml](#rb.pluml), with [station](#rb.station) entry published to the render port, a second working service showing the pattern generalizes.

<a id="rb.novate"></a>
**Novate**

Open a fresh, full-window [sederunt](#rb.sederunt), extinguishing any standing one.
The one road to a [sederunt](#rb.sederunt), run before cloud work, and the named remedy when an operation finds none live or the runway gate refuses a reuse, signed in like any [avowal](#rb.avow).

<a id="rb.oauthprobe"></a>
**OAuthProbe**

Test [payor](#rb.payor) OAuth authentication.
It verifies that the stored refresh token can obtain a valid access token; a failed probe's remedy is to [install](#rb.install) the credential again.

<a id="rb.ordain"></a>
**Ordain**

Create a [hallmark](#rb.hallmark): the production build operation.
It is mode-aware, taking the [conjure](#rb.conjure), [annex](#rb.annex) or [graft](#rb.graft) path the [vessel](#rb.vessel) configuration names, and chains the metadata and [vouch](#rb.vouch) stages after the build.
Each [ordain](#rb.ordain) produces an image in the [depot](#rb.depot) registry with its [Ark About Artifact](#rb.ark-about-artifact) and its mode's verification record.

<a id="rb.output"></a>
**Output**

The fixed-path staging directory where a [tabtarget](#rb.tabtarget) writes the artifacts it produces.
At the start of a dispatch the previous run's outputs move aside into a sibling `previous/` directory, so one prior run's artifacts survive.

<a id="rb.payor"></a>
**Payor**

The role that establishes the [manor](#rb.manor) and funds [depots](#rb.depot) through it, authenticating by OAuth rather than by federated sign-in.

<a id="rb.pentacle-container"></a>
**Pentacle Container**

The privileged container that prepares the network namespace the [Bottle Container](#rb.bottle-container) shares, routing all its traffic through the [Sentry Container](#rb.sentry-container).

<a id="rb.plumb"></a>
**Plumb**

Inspect an artifact's provenance: software bill of materials (SBOM), build info, and [vouch](#rb.vouch) results.
It provides full transparency into how an image was built and what it contains.
Two views are available: full (SBOM, build info, Dockerfile) and compact (trust-posture summary).

<a id="rb.pluml"></a>
**pluml**

A PlantUML diagram server that needs no outbound network.
It pairs the [Sentry Container](#rb.sentry-container) with an [annex](#rb.annex) mode PlantUML [Bottle Container](#rb.bottle-container), an upstream image pinned by digest, its egress disabled: the renderer needs no internet, so the [crucible](#rb.crucible) grants it none.
It exercises the [annex](#rb.annex) supply-chain path and the most restrictive network posture.

<a id="rb.presage"></a>
**Presage**

Show what an [immure](#rb.immure) would capture for one quay family, without capturing anything.

<a id="rb.provenance"></a>
**Provenance**

A cryptographically signed record of how a container image was produced (what source, what builder, what steps), so that a consumer can verify the image came from trusted infrastructure and was not tampered with in transit or at rest.
Every [conjure](#rb.conjure) build carries it at SLSA v1.0 Build Level 3; an [annex](#rb.annex) image is held to its digest pin instead, and a [graft](#rb.graft) image carries none.

<a id="rb.quench"></a>
**Quench**

Stop and clean up the containers of a [charged](#rb.charge) [crucible](#rb.crucible).
It tears down the [crucible](#rb.crucible) and removes the network resources its [charge](#rb.charge) created.
Containers remember the working tree that [charged](#rb.charge) them: a [charge](#rb.charge) refuses over another tree's live [crucible](#rb.crucible), and a [quench](#rb.quench) of one names its owner and asks before proceeding.

<a id="rb.quota"></a>
**Quota**

Review the Cloud Build capacity of the [depot](#rb.depot): whether its concurrent build CPU quota aligns with the build machine type and the parallel builds you want.

<a id="rb.rack"></a>
**Rack**

Shell into a [Bottle Container](#rb.bottle-container).
It opens an interactive session inside the running workload, for debugging, inspecting state, or running commands as the workload's own user would experience them.

<a id="rb.rbrd-regime"></a>
**RBRD Regime**

[Depot](#rb.depot) identity (cloud prefix, depot moniker, GCP region, Cloud Build pool machine type), populated during [levy](#rb.levy) and frozen for the depot's productive lifetime; changing any field after [levy](#rb.levy) requires a fresh [depot](#rb.depot).

<a id="rb.rbrf-regime"></a>
**RBRF Regime**

The federation trust of one [foedus](#rb.foedus): issuer, client ID, attribute mapping, and acquisition mechanism for one identity provider.
One file per standing [foedus](#rb.foedus) in the [foedera](#rb.foedus) library; carries no secrets.

<a id="rb.rbrn-regime"></a>
**RBRN Regime**

The [crucible](#rb.crucible) configuration of one [nameplate](#rb.nameplate), mapping two [vessels](#rb.vessel) ([Sentry Container](#rb.sentry-container) and [Bottle Container](#rb.bottle-container)) with runtime and [hallmark](#rb.hallmark) assignments.

<a id="rb.rbro-regime"></a>
**RBRO Regime**

[Payor](#rb.payor) OAuth credentials: client secret and refresh token.
Not in the repo.

<a id="rb.rbrp-regime"></a>
**RBRP Regime**

[Manor](#rb.manor) identity: billing account, OAuth client ID, operator email, and the [manor's](#rb.manor) GCP project.
In the repo.

<a id="rb.rbrr-regime"></a>
**RBRR Regime**

Repository-wide configuration: runtime container prefix, vessel directory, container DNS, Cloud Build timeout, secrets directory, public docs URL.

<a id="rb.rbrv-regime"></a>
**RBRV Regime**

[Vessel](#rb.vessel) configuration specifying [annex](#rb.annex), [conjure](#rb.conjure), or [graft](#rb.graft) mode for creating [hallmarks](#rb.hallmark).

<a id="rb.rbrw-regime"></a>
**RBRW Regime**

[Manor](#rb.manor) workforce-pool record: GCP organization ID, pool ID, session duration.
In the repo; all public identifiers.
[Instaurate](#rb.instaurate) founds the live pool and reconciles it against this committed record.

<a id="rb.recipebottle"></a>
**RecipeBottle**

A set of bash scripts, with a deliberately tiny dependency surface, that lets you run untrusted containers safely and know where your images come from.
It joins two parts, neither requiring the other: the [foundry](#rb.foundry), which builds container images in the cloud, and the [crucible](#rb.crucible), which confines what they can reach on your own machine.

<a id="rb.recognosce"></a>
**Recognosce**

Read-only proof that a [depot](#rb.depot) founding stands whole.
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

The dated cohort of builder tool images (`gcloud`, `gcrane`, `syft`, and their peers) in the registry of the [depot](#rb.depot), captured together as one co-versioned [lode](#rb.lode) by [conclave](#rb.conclave).
Cloud Build jobs run their steps from its members rather than pulling tools from upstream, and [yoke](#rb.yoke) pins the one each [vessel](#rb.vessel) builds with.

<a id="rb.retriever"></a>
**Retriever**

The most constrained role, with read-only access to the registry of a [depot](#rb.depot), pulling images for local use.

<a id="rb.sbom"></a>
**SBOM**

A software bill of materials: a machine-readable inventory of every component inside a container image, every OS package, every library and every binary, with versions.
Every build generates one for each platform, kept in the [Ark About Artifact](#rb.ark-about-artifact) of its [hallmark](#rb.hallmark), and [plumb](#rb.plumb) shows its contents.

<a id="rb.scry"></a>
**Scry**

Observe network traffic across [crucible](#rb.crucible) containers.
It captures packets on the network interfaces of the [crucible](#rb.crucible), for verifying that blocked traffic is actually blocked, diagnosing connectivity issues, or watching the [Sentry Container's](#rb.sentry-container) filtering in action.

<a id="rb.sederunt"></a>
**Sederunt**

The time-bounded session an [avowal](#rb.avow) opens: the workforce-pool window (15 minutes to 12 hours) within which an operator can [don](#rb.don) [mantles](#rb.mantle).
No federated operation runs outside a live [sederunt](#rb.sederunt); when one lapses the next token mint fails loud rather than reaching for a stored secret.
Reuse of a standing [sederunt](#rb.sederunt) is runway-gated: an operation refuses to start on a [sederunt](#rb.sederunt) too near its lapse, or with none live, and names [novate](#rb.novate) as the remedy.

<a id="rb.sentry-container"></a>
**Sentry Container**

The security container that enforces the network policy of a [crucible](#rb.crucible) with DNS and IP filtering, the [Bottle Container's](#rb.bottle-container) sole gateway.

<a id="rb.sortie"></a>
**Sortie**

One named escape attempt in the [ifrit's](#rb.ifrit) repertoire: a single attack vector, carried through end to end, returning its own verdict on whether the [Sentry Container's](#rb.sentry-container) containment held.

<a id="rb.srjcl"></a>
**srjcl**

A Jupyter notebook server for network-contained analysis.
It pairs the [Sentry Container](#rb.sentry-container) with a [conjure](#rb.conjure) mode Jupyter [Bottle Container](#rb.bottle-container) under an allowlist admitting Anthropic's API, a working service rather than an attack [vessel](#rb.vessel), showing the [crucible](#rb.crucible) running useful software with its egress fenced to a curated destination.

<a id="rb.staledeleteread"></a>
**StaleDeleteRead**

The "already exists" failure an operation meets immediately after you deleted a same-named service account: almost always GCP's read of the deleted account flapping, not leftover local state.
Wait a few seconds and retry rather than hunting for a stale resource.
A deleted [depot](#rb.depot) project is another matter: it stands in a thirty-day pending deletion, so choose a new depot moniker rather than wait.

<a id="rb.station"></a>
**Station**

The machine you run Recipe Bottle's commands on, described by its [BURS](#rb.burs) station file.
Any machine carrying a station file is a station; the one you type on is the usual case.

<a id="rb.summon"></a>
**Summon**

Pull a [hallmark's](#rb.hallmark) images from the [depot](#rb.depot) to your local machine.
A [retriever](#rb.retriever) operation that fetches each artifact the [hallmark](#rb.hallmark) carries for local use, the final step before a [hallmark's](#rb.hallmark) image can be used in a [crucible](#rb.crucible).

<a id="rb.tabtarget"></a>
**Tabtarget**

A shell script in `tt/` that launches one operation, named so that tab completion finds the command you want.

<a id="rb.tadmor"></a>
**tadmor**

The adversarial testing [nameplate](#rb.nameplate) for daily iteration.
It pairs the [Sentry Container](#rb.sentry-container) with the [ifrit](#rb.ifrit) attack [vessel](#rb.vessel) under a restrictive allowlist, consuming locally built [hallmarks](#rb.hallmark) for fast author-test-iterate cycles.
The [theurge](#rb.theurge) [charges](#rb.charge) it and dispatches curated escape attempts, validating that the containment holds under adversarial conditions.

<a id="rb.tally"></a>
**Tally**

Inventory [hallmarks](#rb.hallmark) in the [depot](#rb.depot) registry by health status.
It shows which are vouched, which are pending, and which are incomplete.
It is a [retriever](#rb.retriever) operation.

<a id="rb.terrier"></a>
**Terrier**

The [manor's](#rb.manor) register of who holds what: one [muniment](#rb.muniment) per [citizen](#rb.citizen) and [mantle](#rb.mantle) held, across every [depot](#rb.depot).
Read by [rehearse](#rb.rehearse); written by the admission acts.

<a id="rb.tethered"></a>
**Tethered**

The build worker pool of a [depot](#rb.depot) whose configuration carries no egress option, and the build egress mode a [vessel](#rb.vessel) names to build there.
Google states that a private pool configured without that option has public egress enabled ([Cloud Build: private pool config file schema](https://docs.cloud.google.com/build/docs/private-pools/private-pool-config-file-schema)).
A build there can fetch from the internet as well as from the depot's registry, and still takes its base image from the depot's registry: the [lode](#rb.lode) or [hallmark](#rb.hallmark) its [vessel](#rb.vessel) anchors.
Every capture of a [lode](#rb.lode) runs here.
What a build on this pool can reach has not been measured.

<a id="rb.theurge"></a>
**Theurge**

The test orchestrator that runs on the host outside the [crucible](#rb.crucible): it [charges](#rb.charge) one with the [ifrit](#rb.ifrit) as its [Bottle Container](#rb.bottle-container) and dispatches curated escape attempts.

<a id="rb.touchmark"></a>
**Touchmark**

The identifier of a [lode](#rb.lode): the handle a consumer pins to use a specific captured artifact.
The shared `-mark` ending signals the kinship with [hallmark](#rb.hallmark): a [hallmark](#rb.hallmark) names what was built, a [touchmark](#rb.touchmark) names what was captured.

<a id="rb.transcript"></a>
**Transcript**

A single file capturing the key decision points and state transitions of one [tabtarget](#rb.tabtarget) run.
It is the first thing to read when debugging a multi-step failure.

<a id="rb.transit-network"></a>
**Transit Network**

The uplink network reaching the [station](#rb.station) and the world beyond, on which only the [Sentry Container](#rb.sentry-container) stands.

<a id="rb.underpin"></a>
**Underpin**

Capture a vendor WSL root filesystem into a [lode](#rb.lode).

<a id="rb.unmake"></a>
**Unmake**

Destroy the GCP infrastructure of a [depot](#rb.depot): project, artifact registry, and all contents.
[Unmaking](#rb.unmake) is the reverse of [levy](#rb.levy).
This is a [payor](#rb.payor) operation; the project enters Google's thirty-day deletion retention, recoverable only within that window.

<a id="rb.unseat"></a>
**Unseat**

Withdraw one [mantle](#rb.mantle) from a [citizen](#rb.citizen).
A [governor](#rb.governor) operation that removes the don binding but leaves the standing of the [citizen](#rb.citizen) in the [depot](#rb.depot) intact; a [citizen](#rb.citizen) [unseated](#rb.unseat) of every mantle is suspended, not erased, and cheap to [brevet](#rb.brevet) again.

<a id="rb.vessel"></a>
**Vessel**

A specification for a container image, built from source, mirrored from upstream, or pushed from local.

<a id="rb.vouch"></a>
**Vouch**

Record a [hallmark's](#rb.hallmark) mode-aware verification results.
A [conjure](#rb.conjure) build receives full SLSA provenance verification, an [annex](#rb.annex) image digest-pin verification, and a [graft](#rb.graft) image a `GRAFTED` verdict with no provenance chain.
[Ordain](#rb.ordain) vouches as it builds, and the [director](#rb.director) can vouch every [hallmark](#rb.hallmark) still pending in one batch.

<a id="rb.wrest"></a>
**Wrest**

Pull a specific image from the [depot](#rb.depot) registry by reference.
It is a direct [director](#rb.director) pull without [vouch](#rb.vouch) verification, used when you need a specific image regardless of attestation status.

<a id="rb.yoke"></a>
**Yoke**

Record a reliquary [touchmark](#rb.touchmark) into the [regime](#rb.regime) file of every [vessel](#rb.vessel) in one wildcard pass.
After a [conclave](#rb.conclave), yoking pins which dated toolchain the [vessel](#rb.vessel) builds run from.
