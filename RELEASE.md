# <a id="ReleaseRunbook"></a>Release Procedure

How the maintainer takes a candidate from repair to a promoted public release.
The [hierophant](#Hierophant) conducts four commands and stops wherever your hands are needed; this procedure says what to do at each stop and between the commands.
The law behind it is the Marshal Operations branch of the spec: where the two disagree the law wins, and the disagreement is a finding to raise.
The words in capitals are defined in the glossary at the end.

Run every command from the maintainer repository, or in practice from the practice seat where one stands, with its tree committed and pushed: each [hierophant](#Hierophant) command refuses an uncommitted tree, [essai](#Essai) also refuses an unpushed one, and each builds itself before it runs.
Run the long commands inside a terminal multiplexer session, and keep a second pane open beside it for the lines you type.

Some acts need your own hands: every console act, every push, every answer to a prompt, launching the real confirmation introit and the yomp, the private reading of the [regulus](#Regulus) before the reveal, and ruling each finding.
An agent working beside you may conduct the rest: the commands that prompt nothing, reading what they print against this procedure, committing findings memos, and in practice the confirmation introit and the reading of the [regulus](#Regulus).

Every command conducts in the world its tabtarget names last: a door ending `.agora.sh` conducts the real ceremony in the [agora](#Agora), and one ending `.palaestra.sh` the practice ceremony in the [palaestra](#Palaestra), against a private stand-in for the public repository.
There is no default world, and the two never mix: each world has its own repositories, its own working directories and its own [cachet](#Cachet), and every banner the tool prints names the world it is in.

1. [Standing ground](#StandingGround): once per station.
2. [Practice](#ThePractice): rounds in the [palaestra](#Palaestra) until one surfaces nothing.
3. [The cohobations](#TheCohobations): [essai](#Essai), repeated until a [cohobation](#Cohobation) runs dry.
4. [The reveal](#TheReveal): [docimasy](#Docimasy), then [ostend](#Ostend), then [harbinger](#Harbinger).
5. [The yomp](#TheYomp): your own greenfield proving of the manor against promoted public main.
6. [Closeout](#Closeout): liveness, the spot-check, the deletes and the record.

## <a id="Rules"></a>Rules

- Only the staging push inside [ostend](#Ostend) cannot be undone. [Essai](#Essai), [docimasy](#Docimasy) and [harbinger](#Harbinger) never touch the public face, but once a [cachet](#Cachet) stands, run [essai](#Essai) again only when a finding forces a re-cut: a new [cohobation](#Cohobation) discards the [cachet](#Cachet) and the preview.
- The tool never pushes. When it prints a push line, leave its prompt waiting, type the line exactly in the second pane, and answer `y` only after the push has returned.
- A finding means re-cut, never patch forward: repair on the maintainer tree, commit and push, and run a new [cohobation](#Cohobation).
- The [regulus](#Regulus) the reveal shows is the one the dry [cohobation](#Cohobation) proved, never a fresh cut.
- A [cachet](#Cachet) granted in the [palaestra](#Palaestra) never admits a showing in the [agora](#Agora), nor one granted in the [agora](#Agora) a showing in the [palaestra](#Palaestra); [ostend](#Ostend) refuses it and names both worlds.

<a id="RuledOrder"></a>The standing doctrine is that the yomp gates promotion.
This release runs under the operator's ruled exception to it: [ostend](#Ostend) stages and promotes in one run, and the yomp follows against promoted public main.

## <a id="StandingGround"></a>Standing ground

Once per station, before the first cohobation.

1. Add the read-only base remote and neuter its push side.
   A push-capable remote to the public repository is the one forbidden catastrophe, and [essai](#Essai) refuses to cut unless the push side reads exactly this sentinel:

   ```
   git remote add ENGROSSMENT_UPSTREAM git@github.com:scaleinv/recipebottle.git
   git remote set-url --push ENGROSSMENT_UPSTREAM DISABLED-ENGROSSMENT_UPSTREAM-IS-READ-ONLY
   ```
2. Bring the kennel current with `tt/bkw-w.Whistle.sh`.
   Run it again whenever a [hierophant](#Hierophant) command refuses because the tree has outrun the kennel.
3. Prove that SSH reaches the public repository, since every push in the reveal travels it:

   ```
   git ls-remote git@github.com:scaleinv/recipebottle.git
   ```
4. List the projects linked to the billing account with `tt/rbw-db.PayorListsBillingLinks.sh`, which prints each one and then their count.
   The release links three more: two depots for the `gauntlet` and one for the yomp.
   The account's ceiling on links is read nowhere, so a short ceiling is met as a refused link at levy, whose refusal names the depot it stranded unlinked and the remedies: remove a depot no longer needed, or ask Google for a higher quota.
   Remove depots you no longer need beforehand with `tt/rbw-dU.PayorUnmakesDepot.sh «project-id»`.
   The count can hold a depot already removed, where its unlink failed and its link waits on the project's purge.
5. Delete any working directory the retired bash release instruments left beside the maintainer repository; the [hierophant](#Hierophant) never uses them.

## <a id="ThePractice"></a>Practice

The whole ceremony is practiced end to end in the [palaestra](#Palaestra) before the real cycle, from the first [cohobation](#Cohobation) through the promotion, the confirmation introit and the hygiene deletes, round after round until a round surfaces nothing.
Practice protects against a fumble (a wrong push, a misread prompt, a hygiene step that bites) and nothing against a secret riding the candidate's own bytes, which a practice round and a real round publish alike; reading the [regulus](#Regulus) and the private [narthex](#Narthex) guard that.

Practice differs from the real ceremony in these ways alone: [essai](#Essai) reads the stand-in before it cuts and refuses one that has drifted, printing the steps to recreate it; [docimasy](#Docimasy) skips the sign-in and the `gauntlet`, and prints the steps to recreate the practice [narthex](#Narthex) when it refuses one that is not fresh; the [cachet](#Cachet) it grants admits a showing in the [palaestra](#Palaestra) alone; the practice [regulus](#Regulus) stands in its own directory, `../palaestra_regulus/regulus`; and no run of the walk scripts is made on a practice cohobation.
Two gaps are accepted: the private stand-in cannot be cloned anonymously, so the practice [harbinger](#Harbinger) clones it over SSH; and the stand-in carries no copy of the real repository's branch ruleset, so the refused staging-branch delete is never met in practice.

### <a id="PracticeGround"></a>Practice standing ground

Once per station.
Practice needs only part of the standing ground above: its commands read the practice base remote and never the real one, so step 1 waits for the cohobations.
List step 4's billing links before each round and after each introit, since an introit can set up projects linked to the billing account; practice runs no `gauntlet`.
Then give practice a repository to run from, in one of two ways.

In the maintainer repository, after steps 2, 3 and 5, add the practice base remote and neuter its push side exactly as the real one's; [essai](#Essai) in the [palaestra](#Palaestra) refuses to cut unless the push side reads this sentinel.
Type each line as shown:

- `git remote add PALAESTRA_UPSTREAM git@github.com:bhyslop/recipebottle-grandstand-practice.git`
- `git remote set-url --push PALAESTRA_UPSTREAM DISABLED-PALAESTRA_UPSTREAM-IS-READ-ONLY`

Or stand up a practice seat, a clone that keeps the practice rounds apart from the maintainer repository.
From the maintainer repository, run `tt/rbvw-p.PracticeSeat.palaestra.sh «practice home»`, naming the home by its absolute path.
It clones the maintainer repository at its checked-out branch into `«practice home»/seat/rb`, adds the practice base remote there with its push side neutered, writes the seat's station file and an empty secrets directory under `«practice home»/seat/station-files`, the station file naming this station's own tool store, and builds the seat's kennel.
It contacts no remote, and refuses a home where a seat already stands.
A seat needs none of steps 2, 3 and 5: it builds its own kennel, the opening of each round reads the public repository, and no retired instrument ever stood beside it.
Run the practice doors from the seat and never from the maintainer repository: its [regulus](#Regulus) and [temenos](#Temenos) land inside the practice home.

### <a id="PracticeOpening"></a>Opening a round

At the GitHub console, by hand, delete the practice [narthex](#Narthex) `bhyslop/recipebottle-picadero-practice` and create it again, private and empty, with no README, ignore file or license.
It is recreated before every round: each preview push makes its branch the repository's default branch, which no push can delete, and [docimasy](#Docimasy) refuses a [narthex](#Narthex) holding an earlier cut.
Read it and confirm it is empty; the line prints nothing:

- `git ls-remote git@github.com:bhyslop/recipebottle-picadero-practice.git`

The tool prints each reset where it is owed: in the [palaestra](#Palaestra), [docimasy](#Docimasy) prints the steps above when it refuses a [narthex](#Narthex) that is not fresh, and [essai](#Essai) reads both repositories below before it cuts and prints the stand-in steps when the stand-in has drifted.

The stand-in `bhyslop/recipebottle-grandstand-practice` is recreated only when it no longer carries exactly the real repository's two branches, main and `POSTULANT_LOCAL`, both at real public main's commit.
Any round that went past its first command leaves it so.
Read both repositories to decide:

- `git ls-remote git@github.com:bhyslop/recipebottle-grandstand-practice.git`
- `git ls-remote --heads git@github.com:scaleinv/recipebottle.git main POSTULANT_LOCAL`

To recreate the stand-in, delete it at the console and create it again, private and empty, with no README, ignore file or license.
Then seed it from a fresh clone of real public main by two single-refspec pushes, main first and then `POSTULANT_LOCAL` at the same commit, so it carries the real repository's branches and the round practices the real-sized delta and the stale-branch delete.
Type each line in order, editing only the first to give an absolute path for a new directory, and copy every other line as shown:

- `export FRESH_CLONE=«an absolute path for a new directory»`
- `git clone git@github.com:scaleinv/recipebottle.git "${FRESH_CLONE}"`
- `cd "${FRESH_CLONE}"`
- `git remote remove origin`
- `git push git@github.com:bhyslop/recipebottle-grandstand-practice.git main:main`
- `git push git@github.com:bhyslop/recipebottle-grandstand-practice.git main:POSTULANT_LOCAL`

Then read the stand-in again with the first line above and confirm both branches stand at real public main's commit.

Discard the fresh clone afterwards with `rm -rf "${FRESH_CLONE}"`; it is never a working directory of the ceremony.

### <a id="PracticeRound"></a>A practice round

Run the four commands under their practice doors, reading each stop as the real section of the same name describes it:

1. Run `tt/rbvw-e.Essai.palaestra.sh`.
   It cuts the [regulus](#Regulus) into `../palaestra_regulus/regulus` atop the stand-in and stands its [temenos](#Temenos) in `../../infield-introit/palaestra_temenos_«date»`.
   Run from a practice seat, it also warns that the one-home corpus check stands down for want of a kraal register; a seat never stands beside one, and the warning costs the cohobation nothing.
   Read the [regulus](#Regulus) as the cohobations below describe, at that practice path.
2. At the console, delete the stand-in's `POSTULANT_LOCAL` branch, as the reveal's preparation deletes the real one.
3. Run `tt/rbvw-d.Docimasy.palaestra.sh`.
   It gates the practice [narthex](#Narthex), confirms the [regulus](#Regulus) still matches the maintainer tree, and stops once, for the preview push line into the practice [narthex](#Narthex): type it in the second pane, then answer `y`.
   It asks for no sign-in and runs no `gauntlet`, and grants a practice [cachet](#Cachet).
4. Run `tt/rbvw-o.Ostend.palaestra.sh`.
   It stops three times, exactly as the real [ostend](#Ostend) does (the file list, the staging push line, the promotion line), but every push it prints targets the stand-in, never the public repository.
5. Run `tt/rbvw-h.Harbinger.palaestra.sh`, and walk the confirmation introit it stands up.

The practice confirmation introit proves the rig and not the product.
Walk it until the walking session hands you the cloud setup, and stop it there.
Commit its findings memo where the hand-off directs and carry its findings about the shipped product to the cohobations; they never stop the round.
A practice cohobation whose battery is green has run dry for the round.
In practice an agent may take the reading of the [regulus](#Regulus): it runs the three lines, reports the summary and anything that should not be public, and the full private reading of `regulus.diff` waits for the real dry cohobation.

<a id="PracticeCloneRecipe"></a>At the practice promotion stop, ostend prints the lines that clone the stand-in and fetch its staging branch into a local branch of the same name, then the promotion line.
Copy them into the second pane in order, editing only the first to give an absolute path for a new directory; they read:

- `export FRESH_CLONE=«an absolute path for a new directory»`
- `git clone git@github.com:bhyslop/recipebottle-grandstand-practice.git "${FRESH_CLONE}"`
- `cd "${FRESH_CLONE}"`
- `git fetch origin POSTULANT_LOCAL:POSTULANT_LOCAL`

Once ostend confirms the promotion, discard the clone with `rm -rf "${FRESH_CLONE}"`.

### <a id="PracticeClosing"></a>Closing a round

1. Delete the stand-in's `POSTULANT_LOCAL` branch, as the real closeout deletes the public one.
2. Check that every introit findings memo is committed, including any inside a dated `palaestra_temenos_«date»` directory or a moved-aside sibling of one in `../../infield-introit`; then delete those directories, and every `palaestra_*` directory beside the maintainer repository.
3. Record what the round surfaced.
   A finding in the procedure is an edit to this ordinatio and a re-render; a finding in the instrument is a repair and another round.
   The next round opens by recreating the practice [narthex](#Narthex), and the stand-in too where it no longer carries the real repository's two branches, so neither is deleted here.

## <a id="TheCohobations"></a>The cohobations

1. Run `tt/rbvw-e.Essai.agora.sh`.
   It asks nothing of you while it runs and makes no remote act: it gates the tree and the base, cuts the [regulus](#Regulus) into `../rbthdr_regulus/regulus`, proves it, and stands up a [temenos](#Temenos).
   A [regulus](#Regulus) already standing there is first moved aside by [sepose](#Sepose).
2. Read its verdict and the base inventory it prints.
   On any red, repair on the maintainer tree, commit and push, and run it again.
3. On a green battery, have a run of the walk scripts made on the commit the cohobation cut, from the guide `RBSEO-ephebeia_order.adoc` and its handbook `RBSEG-ephebeia_ground.adoc`.
   No further run is owed where one has already run dry on the delivered tree this [regulus](#Regulus) carries.
   Every step of the run stands in those two and the texts they cite, and none stands here.
   The [temenos](#Temenos) the cohobation stood up is not walked, and the launch line and prompt it printed go unused.
4. Where the run did not run dry, run another cohobation once its repairs have landed, and have a fresh run made on the commit that one cuts.

A cohobation has run dry when its battery is green and a run made from the guide has run dry, as the guide defines that, on a cut carrying the same delivered tree as the cohobation's [regulus](#Regulus); only then do the three steps below follow.
A cohobation whose delivered tree no run has judged still owes its run.

### <a id="CensusInquest"></a>The census inquest

From the outspan of a chat dispatched after the dry cohobation's commit is pushed, so that its tree is the one the cohobation cut, run `tt/vom-i.Inquest.sh` and read its statistics table: the row `VOr_ew7`, the Bash guide's one-form substitution read, must stand at zero.
If it does not, repair and run another cohobation.

### <a id="RegulusReading"></a>Reading the regulus

The [regulus](#Regulus) is one commit atop public main, so that commit is everything the public will newly see.
Read it yourself, privately, before the reveal; the file list [ostend](#Ostend) shows later carries names only.

```
git -C ../rbthdr_regulus/regulus show --stat HEAD
git -C ../rbthdr_regulus/regulus diff HEAD^ HEAD > ../rbthdr_regulus/regulus.diff
git -C ../rbthdr_regulus/regulus ls-files
```

Read `regulus.diff` through.
Anything that should not be public means a repair and another cohobation.

### <a id="QuietTrunk"></a>Hold the trunk quiet

From the dry cohobation until promotion, land nothing on the trunk that changes delivered bytes, a kit parcel install above all.
The reveal re-checks that the [regulus](#Regulus) still matches the maintainer tree, and drift sends the cycle back to cohobations.
The commits [docimasy](#Docimasy) itself makes are expected and are not drift.

## <a id="TheReveal"></a>The reveal

### <a id="RevealPreparation"></a>Prepare

At the GitHub console, by hand:

1. Delete the [narthex](#Narthex) repository `scaleinv/recipebottle-staging` and create it again, empty and private.
   [Docimasy](#Docimasy) refuses a [narthex](#Narthex) holding an earlier cut.
2. Delete the public repository's `POSTULANT_LOCAL` branch left by the previous release, so the staging push creates it fresh.
   If a branch ruleset refuses the delete, relax it for the delete and restore it at once.
3. List the billing links again with `tt/rbw-db.PayorListsBillingLinks.sh`, and remove any depot no longer needed.
4. Confirm the Pages source is the README rendered from main root, and close any stale open pull request on the public repository.

### <a id="DocimasyAct"></a>Docimasy

Run `tt/rbvw-d.Docimasy.agora.sh` in the multiplexer session, since its last hour runs unattended.
It gates the [narthex](#Narthex), confirms the [regulus](#Regulus) still matches the maintainer tree, and then stops three times:

1. It prints the preview push line into the private [narthex](#Narthex).
   Type it in the second pane, then answer `y`.
2. It prints a sign-in URL and code to renew your session.
   Open the URL in a browser and enter the code before it times out; this is the fresh sign-in the unattended hour needs.
3. It asks whether to proceed with marshal zero and the `gauntlet`.
   Answer `y`; that answer is marshal zero's confirmation too, so it lists what it blanks and asks nothing more.
   Leave only once the `gauntlet` has begun: marshal zero blanks the regime and commits that, and the `gauntlet` runs for about an hour on two new cloud projects, committing regime changes as it goes.

On green it grants the [cachet](#Cachet) and points you to [ostend](#Ostend).
Push the commits it left on the maintainer tree.
Before [ostend](#Ostend), browse the `POSTULANT_LOCAL` branch of the [narthex](#Narthex) on GitHub: the file tree, the rendered README with its pictures and anchors, and the single commit.
Go on only when it reads as a clean public face.

On red:

- First push whatever commits the failed run left on the maintainer tree, or the next [docimasy](#Docimasy) or [essai](#Essai) refuses.
- If the payor credential check fails, reinstall it with `tt/rbw-gPI.PayorInstall.sh «client secret JSON»`, the JSON saved when the payor was established, then run [docimasy](#Docimasy) again.
- If the sign-in fails or times out, run [docimasy](#Docimasy) again; if it fails twice, read the identity trust's health with `tt/rbw-jd.FoedusDescry.sh`.
- If the `gauntlet` failed for a reason outside the candidate, such as a quota wall or a transient cloud fault, release the depot it stranded with `tt/rbw-dU.PayorUnmakesDepot.sh «project-id»` and run [docimasy](#Docimasy) again; a preview already pushed is recognized and not asked for again.
- If the `gauntlet` found a real defect, release the stranded depot the same way, repair on the maintainer tree, and return to the cohobations.

### <a id="OstendAct"></a>Ostend

Run `tt/rbvw-o.Ostend.agora.sh` and stay with it throughout; it is short.
It requires the [cachet](#Cachet), re-checks the [narthex](#Narthex) and the maintainer tree, and then stops three times:

1. It shows the full file list of the [regulus](#Regulus).
   Read it, then answer `y`.
2. It prints the staging push line.
   This is the [kerygma](#Kerygma), the one act that cannot be undone: type it in the second pane, then answer `y`.
   It confirms public main did not move and `POSTULANT_LOCAL` stands at the [regulus](#Regulus) tip.
3. It prints the promotion line.
   Type it in the second pane from a fresh clone of the public repository, as below, then answer `y`.
   It confirms public main now equals the [regulus](#Regulus) tip.

If a push did not land (mistyped, refused by a repository rule, or answered before it returned), fix the cause, relaxing and restoring a ruleset if one refused, and run [ostend](#Ostend) again; a staging push that already landed is simply confirmed again.
If promotion is refused as a non-fast-forward, public main moved since the cut: stop, never force, and re-cut atop it.
Ostend closes by pointing you to [harbinger](#Harbinger).

<a id="FreshCloneRecipe"></a>The printed promotion line names a local `POSTULANT_LOCAL` branch and is never run from the [regulus](#Regulus) directory.
At the promotion stop, ostend prints the lines below; copy them into the second pane in order, editing only the first to give an absolute path for a new directory:

```
export FRESH_CLONE=«an absolute path for a new directory»
git clone git@github.com:scaleinv/recipebottle.git "${FRESH_CLONE}"
cd "${FRESH_CLONE}"
git fetch origin POSTULANT_LOCAL:POSTULANT_LOCAL
```

Then type the printed promotion line there.
Once ostend confirms the promotion, discard the clone with `rm -rf "${FRESH_CLONE}"`.

### <a id="HarbingerAct"></a>Harbinger

Run `tt/rbvw-h.Harbinger.agora.sh`.
It clones promoted public main anonymously over HTTPS, guards the clone so it can never push, and prints the clone's `HEAD` to match against the promoted commit, a launch line, a prompt and a dated findings-memo path.
Launch the confirmation introit by hand, with you at the keyboard, and commit its findings memo where the hand-off directs.

## <a id="TheYomp"></a>The yomp

Prove the whole manor yourself against promoted public main: clone public main over HTTPS as the README directs, into a directory you keep for the yomp, and go from the onboarding entry to a green `gauntlet` on a fresh payor substrate.
It takes hours; start it fresh, not tired.
Record every divergence between the shipped documents and what actually happens.

Dispose of each finding:

- A documents-only divergence is fixed as a fast follow, or by repeating only the steps it touched.
- A repair that changes delivered bytes reopens the whole cycle: cohobations to dry, the reveal, and a fresh yomp.
  Until it lands, the defect stands on the promoted face, which is the accepted cost of promoting first.
- A repair that touches only withheld paths needs only a new cohobation, never a new yomp or `gauntlet`.
- A repeated yomp reuses that clone and the payor project it set up, and never levies a second payor project.

## <a id="Closeout"></a>Closeout

1. Confirm the public README serves at its URL and that every anchor in it resolves on the live page.
   Links into main go live only at promotion; before the push only their structure was checked, by the `pyx` sweep.
2. Spot-check the repository front page and the github.io render.
3. Delete the public `POSTULANT_LOCAL` branch, relaxing and restoring the ruleset if it refuses, and then the [narthex](#Narthex) repository.
4. Check that every introit findings memo is committed, including any inside a dated `rbthdr_temenos_«date»` directory or a moved-aside sibling of one in `../../infield-introit`; then delete those directories, and every `rbthdr_*` directory beside the maintainer repository.
5. Record the release in `RBSPH-ProjectHistory.adoc`, the project's history; this procedure carries no dated record.

## Glossary

<a id="Regulus"></a>**Regulus**

The cut deliverable: exactly one commit atop the live public base, built by addition from the paths the perambulation ships, on the sole branch `POSTULANT_LOCAL`, holding zero remotes.
The dry [regulus](#Regulus) the reveal discloses is bit-for-bit the [regulus](#Regulus) the [cohobations](#Cohobation) proved; a terminal re-cut would break exactly that identity.
Named for the pure metal that settles out of a crucible.

<a id="Kerygma"></a>**Kerygma**

Wire Contract Wythe.
The single irreversible public act: the [regulus](#Regulus) pushed onto the public repository as the unmerged `POSTULANT_LOCAL` branch, `main` untouched.
The staging push, not the promotion, carries promotion-grade gravity: a public object store cannot be un-disclosed; promotion after it is discoverability, not [kerygma](#Kerygma).
Named for a herald's public proclamation.

<a id="Hierophant"></a>**Hierophant**

The veiled application that conducts the release ceremony through four commands; it checks everything and pushes nothing.

<a id="Essai"></a>**Essai**

The repair command: gates, cuts the [regulus](#Regulus), proves it and stands up a [temenos](#Temenos), with no remote act.

<a id="Cohobation"></a>**Cohobation**

One run of [essai](#Essai), repeated until one runs dry: green, with a run of the walk scripts that has run dry on a cut carrying the same delivered tree as its [regulus](#Regulus).

<a id="Docimasy"></a>**Docimasy**

The proving command: previews the [regulus](#Regulus) into the [narthex](#Narthex), runs the `gauntlet`, and grants the [cachet](#Cachet).

<a id="Narthex"></a>**Narthex**

The private repository the preview is pushed into, created and deleted by hand.

<a id="Cachet"></a>**Cachet**

The recorded verdict that the `gauntlet` ran green against exactly this [regulus](#Regulus); [ostend](#Ostend) will not run without it.

<a id="Ostend"></a>**Ostend**

The showing command: the file-list review, the [kerygma](#Kerygma) and promotion.

<a id="Harbinger"></a>**Harbinger**

The command that stands up a [temenos](#Temenos) against promoted public main.

<a id="Temenos"></a>**Temenos**

A guarded, disposable clone an introit is walked in; it cannot push.

<a id="Sepose"></a>**Sepose**

Moving a prior working directory aside to a timestamped sibling instead of deleting it.

<a id="Agora"></a>**Agora**

The real world: the public repository, the real [narthex](#Narthex) and the `rbthdr_` working directories; what is shown here is disclosed.

<a id="Palaestra"></a>**Palaestra**

The practice world: a private stand-in for the public repository, its own [narthex](#Narthex) and the `palaestra_` working directories; nothing shown here is public.
