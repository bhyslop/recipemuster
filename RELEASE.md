# <a id="rb.releaserunbook"></a>Release Procedure

How the maintainer takes a candidate from repair to a promoted public [olympiad](#rb.olympiad).
The [hierophant](#rb.hierophant) conducts three commands and stops wherever your hands are needed; this procedure says what to do at each stop and between the commands.
The law behind it is the Marshal Operations branch of the spec: where the two disagree the law wins, and the disagreement is a finding to raise.
The words in capitals are defined in the glossary at the end.

Run every command from the maintainer repository, or in practice from the [exedra](#rb.exedra) where one stands, with its tree committed and pushed: each [hierophant](#rb.hierophant) command refuses an uncommitted tree, [essai](#rb.essai) also refuses an unpushed one, and each builds itself before it runs.
Each day, before that day's first of those commands, build the parcel engine in the repository you run them from, with `tt/bkw-h.Heel.sh bpen_app`: every cut builds the candidate with it and refuses where it is absent, and the kennel's daily sweep removes it.
Run the long commands inside a terminal multiplexer session, and keep a second pane open beside it for the lines you type.

Some acts need your own hands: every console act, every answer to a prompt, those to the five pushes among them, the private reading of the candidate at its pull request in the [narthex](#rb.narthex), and ruling each finding.
An agent working beside you may conduct the rest: the commands that prompt nothing, reading what they print against this procedure, drafting the prepared text for your word, and committing findings memos.

Every command conducts in the world its tabtarget names last: a door ending `.agora.sh` conducts the real ceremony in the [agora](#rb.agora), and one ending `.palaestra.sh` the practice ceremony in the [palaestra](#rb.palaestra), against a private stand-in for the public repository.
There is no default world, and the two never mix: each world has its own repositories, its own working directories and its own [cachet](#rb.cachet), and every banner the tool prints names the world it is in.

1. [Standing ground](#rb.standingground): once per station.
2. [Practice](#rb.thepractice): rounds in the [palaestra](#rb.palaestra) until one surfaces nothing.
3. [The cohobations](#rb.thecohobations): [essai](#rb.essai), repeated until a [cohobation](#rb.cohobation) runs dry.
4. [The reveal](#rb.thereveal): [docimasy](#rb.docimasy) with the private reading, then [ostend](#rb.ostend).
5. [Closeout](#rb.closeout): liveness, the spot-check, the deletes and the record.

<a id="rb.rules"></a>
## Rules

- Only the staging push inside [ostend](#rb.ostend) cannot be undone. [Essai](#rb.essai) and [docimasy](#rb.docimasy) never touch the public face, but once a [cachet](#rb.cachet) stands, run [essai](#rb.essai) again only when a finding forces a re-cut: a new [cohobation](#rb.cohobation) discards the [cachet](#rb.cachet) and the preview.
- The tool makes every push of the reveal itself, the two into the private [narthex](#rb.narthex) and the three public ones, the last of them a tag, each from the [regulus](#rb.regulus) behind a yes-or-no prompt of its own that names the address and the refspec, and answering `y` is your act.
- A finding means re-cut, never patch forward: repair on the maintainer tree, commit and push, and run a new [cohobation](#rb.cohobation).
- The [regulus](#rb.regulus) the reveal shows is the one the dry [cohobation](#rb.cohobation) proved, never a fresh cut.
- A public name is given once: the tag that gives it never moves, and no name the public repository holds is given again.
- A [cachet](#rb.cachet) granted in the [palaestra](#rb.palaestra) never admits a showing in the [agora](#rb.agora), nor one granted in the [agora](#rb.agora) a showing in the [palaestra](#rb.palaestra); [ostend](#rb.ostend) refuses it and names both worlds.

<a id="rb.ruledorder"></a>
[Ostend](#rb.ostend) stages and promotes in one run, so whatever proves the candidate to a stranger comes before the reveal.

<a id="rb.theyomp"></a>
No greenfield walk of the manor is made against promoted public main, by hand or by a walking session.
The stranger proof is a run of walks made by walking sessions in the cohobations below, where an [olympiad](#rb.olympiad) calls for one, before the reveal; after promotion the tree identity [ostend](#rb.ostend) checks and the closeout's spot-check are what meet the promoted face.

<a id="rb.standingground"></a>
## Standing ground

Once per station, before the first cohobation.

1. Add the read-only base remote and neuter its push side.
   A push-capable remote to the public repository is the one forbidden catastrophe, and [essai](#rb.essai) refuses to cut unless the push side reads exactly this sentinel:

   ```
   git remote add ENGROSSMENT_UPSTREAM git@github.com:scaleinv/recipebottle.git
   git remote set-url --push ENGROSSMENT_UPSTREAM DISABLED-ENGROSSMENT_UPSTREAM-IS-READ-ONLY
   ```
2. Bring the kennel current with `tt/bkw-w.Whistle.sh`.
   Run it again whenever a [hierophant](#rb.hierophant) command refuses because the tree has outrun the kennel.
3. Prove that SSH reaches the public repository, since every push in the reveal travels it:

   ```
   git ls-remote git@github.com:scaleinv/recipebottle.git
   ```
4. List the projects linked to the billing account with `tt/rbw-db.PayorListsBillingLinks.sh`, which prints each one and then their count.
   The release links two more, the two projects the `gauntlet` levies.
   The account's ceiling on links is read nowhere, so a short ceiling is met as a refused link at levy, whose refusal names the depot it stranded unlinked and the remedies: remove a depot no longer needed, or ask Google for a higher quota.
   Remove depots you no longer need beforehand with `tt/rbw-dU.PayorUnmakesDepot.sh «project-id»`.
   The count can hold a depot already removed, where its unlink failed and its link waits on the project's purge.
5. Delete any working directory the retired bash release instruments left beside the maintainer repository; the [hierophant](#rb.hierophant) never uses them.

<a id="rb.thepractice"></a>
## Practice

The whole ceremony is practiced end to end in the [palaestra](#rb.palaestra) before the real cycle, from the first [cohobation](#rb.cohobation) through the promotion and the hygiene deletes, round after round until a round surfaces nothing.
Practice protects against a fumble (a wrong push, a misread prompt, a hygiene step that bites) and nothing against a secret riding the candidate's own bytes, which a practice round and a real round publish alike; the cut's assays and the private reading at the [narthex](#rb.narthex) guard that.

Practice differs from the real ceremony in these ways alone: [essai](#rb.essai) reads the stand-in before it cuts and refuses one that has drifted, printing the steps to recreate it; [docimasy](#rb.docimasy) skips the sign-in and the `gauntlet`, hands off the private reading at its end, and prints the steps to recreate the practice [narthex](#rb.narthex) when it refuses one that is not fresh; the [cachet](#rb.cachet) it grants admits a showing in the [palaestra](#rb.palaestra) alone; the practice [regulus](#rb.regulus) stands in its own directory, `../palaestra_regulus/regulus`; and a practice round makes no run of the walk scripts, though the run a real cohobation owes is laid from a cut taken in the [palaestra](#rb.palaestra), as the cohobations below say.
One gap is accepted: the stand-in carries no copy of the real repository's branch ruleset, so the refused staging-branch delete is never met in practice.

<a id="rb.practiceground"></a>
### Practice standing ground

Once per station.
Practice needs only part of the standing ground above: its commands read the practice base remote and never the real one, so step 1 waits for the cohobations, and so does step 4, since practice runs no `gauntlet` and links no project.
Then give practice a repository to run from, in one of two ways.

In the maintainer repository, after steps 2, 3 and 5, add the practice base remote and neuter its push side exactly as the real one's; [essai](#rb.essai) in the [palaestra](#rb.palaestra) refuses to cut unless the push side reads this sentinel.
Type each line as shown:

- `git remote add PALAESTRA_UPSTREAM git@github.com:bhyslop/recipebottle-grandstand-practice.git`
- `git remote set-url --push PALAESTRA_UPSTREAM DISABLED-PALAESTRA_UPSTREAM-IS-READ-ONLY`

Or stand up an [exedra](#rb.exedra), a clone that keeps the practice rounds apart from the maintainer repository.
From the maintainer repository, run `tt/rbvw-p.PracticeSeat.palaestra.sh «practice home»`, naming the home by its absolute path.
It clones the maintainer repository at its checked-out branch into `«practice home»/seat/rb`, adds the practice base remote there with its push side neutered, writes the [exedra's](#rb.exedra) station file and an empty secrets directory under `«practice home»/seat/station-files`, the station file naming this station's own tool store, and builds the [exedra's](#rb.exedra) kennel.
It contacts no remote, and refuses a home where an [exedra](#rb.exedra) already stands.
An [exedra](#rb.exedra) stays at the commit it was cloned from: once a repair is committed, stand up another in a new home, and build the parcel engine in it before its first command.
An [exedra](#rb.exedra) needs none of steps 2, 3 and 5: it builds its own kennel, the opening of each round reads the public repository, and no retired instrument ever stood beside it.
Run the practice doors from the [exedra](#rb.exedra) and never from the maintainer repository: its [regulus](#rb.regulus) is written inside the practice home.

<a id="rb.practiceopening"></a>
### Opening a round

At the GitHub console, by hand, delete the practice [narthex](#rb.narthex) `bhyslop/recipebottle-picadero-practice` and create it again whenever a push has touched it since its last recreate: a round leaves its base, its preview and its merged pull request standing there, and [docimasy](#rb.docimasy) refuses a [narthex](#rb.narthex) holding an earlier cut.
Delete it at the foot of its settings page:

- `https://github.com/bhyslop/recipebottle-picadero-practice/settings`

Then create it again, private and empty, with no README, ignore file or license, from this page, which fills in the owner, the name and Private; look that Private is selected before you create it:

- `https://github.com/new?owner=bhyslop&name=recipebottle-picadero-practice&visibility=private`

A [narthex](#rb.narthex) no push has touched since its last recreate needs no recreate.
Either way, read it and confirm it is empty; the line prints nothing:

- `git ls-remote git@github.com:bhyslop/recipebottle-picadero-practice.git`

The tool prints each reset where it is owed: in the [palaestra](#rb.palaestra), [docimasy](#rb.docimasy) prints the steps above when it refuses a [narthex](#rb.narthex) that is not fresh, and [essai](#rb.essai) reads both repositories below before it cuts and prints the stand-in steps when the stand-in has drifted.

The stand-in `bhyslop/recipebottle-grandstand-practice` is recreated only when it no longer carries exactly the real repository's two branches, main and `POSTULANT_LOCAL`, both at real public main's commit, and no other ref.
Any round that went past its first command leaves it so, and a round that ran through leaves its tag there as well, which refuses the stand-in by itself.
The real repository's own tags are no part of a fit stand-in: the two seed pushes below carry branches alone.
Read both repositories to decide:

- `git ls-remote git@github.com:bhyslop/recipebottle-grandstand-practice.git`
- `git ls-remote --heads git@github.com:scaleinv/recipebottle.git main POSTULANT_LOCAL`

To recreate the stand-in, delete it at the console, at the foot of its settings page:

- `https://github.com/bhyslop/recipebottle-grandstand-practice/settings`

Then create it again, private and empty, with no README, ignore file or license, from this page, which fills in the owner, the name and Private; look that Private is selected before you create it:

- `https://github.com/new?owner=bhyslop&name=recipebottle-grandstand-practice&visibility=private`

Then seed it from a fresh clone of real public main by two single-refspec pushes, main first and then `POSTULANT_LOCAL` at the same commit, so it carries the real repository's branches and the round practices the real-sized delta and the stale-branch delete.
Type each line in order, editing only the first to give an absolute path for a new directory, and copy every other line as shown:

- `export FRESH_CLONE=«an absolute path for a new directory»`
- `git clone git@github.com:scaleinv/recipebottle.git "${FRESH_CLONE}"`
- `git -C "${FRESH_CLONE}" remote remove origin`
- `git -C "${FRESH_CLONE}" push git@github.com:bhyslop/recipebottle-grandstand-practice.git main:main`
- `git -C "${FRESH_CLONE}" push git@github.com:bhyslop/recipebottle-grandstand-practice.git main:POSTULANT_LOCAL`

Then read the stand-in again with the first line above and confirm both branches stand at real public main's commit.

Discard the fresh clone afterwards with `rm -rf "${FRESH_CLONE}"`; it is never a working directory of the ceremony.

<a id="rb.practiceround"></a>
### A practice round

A practice cut needs a delivered change against public main, or there is nothing for its one commit to carry.
The public name makes one by itself, since the cut writes it into the kit: give a name other than the one public main's kit carries, as the next [olympiad](#rb.olympiad) will, and the tree you practice from needs no change of its own.
A name given in practice is spent on the stand-in alone.

Run the three commands under their practice doors, reading each stop as the real section of the same name describes it:

1. Run `tt/rbvw-e.Essai.palaestra.sh «prepared text» «public name»`, naming a prepared text by its absolute path and a public name, as the cohobations below describe them.
   It cuts the [regulus](#rb.regulus) into `../palaestra_regulus/regulus` atop the stand-in.
   Run from an [exedra](#rb.exedra), it also warns that the one-home corpus check stands down for want of a kraal register; an [exedra](#rb.exedra) never stands beside one, and the warning costs the cohobation nothing.
2. At the console, delete the stand-in's `POSTULANT_LOCAL` branch at its branches page, `https://github.com/bhyslop/recipebottle-grandstand-practice/branches`, as the reveal's preparation deletes the real one.
3. Run `tt/rbvw-d.Docimasy.palaestra.sh`.
   It gates the practice [narthex](#rb.narthex), confirms the [regulus](#rb.regulus) still matches the maintainer tree, and stops twice, for the base push and then the preview push into the practice [narthex](#rb.narthex): answer `y` to each and it makes the push, then confirms both by remote read.
   It asks for no sign-in and runs no `gauntlet`, hands off the private reading, and grants a practice [cachet](#rb.cachet).
   Take the reading as the reveal describes it: open the pull request in the practice [narthex](#rb.narthex), read its files and merge it, never deleting its branch.
   Then see the merge by a read; the two lines name different commits once the merge has been accepted:
   - `git ls-remote git@github.com:bhyslop/recipebottle-picadero-practice.git main`
   - `git ls-remote git@github.com:bhyslop/recipebottle-grandstand-practice.git main`
4. Run `tt/rbvw-o.Ostend.palaestra.sh`.
   It refuses until the main of the practice [narthex](#rb.narthex) holds the [regulus](#rb.regulus) tree, then stops four times, exactly as the real [ostend](#rb.ostend) does (the file list with the prepared text and the public name, the staging push, the promotion, the tag), but every push it makes is accepted on the stand-in, never the public repository.

A practice cohobation whose battery is green has run dry for the round.
The reading's pull request is a console act, yours in practice as in the reveal.

<a id="rb.practiceclonerecipe"></a>
At the practice staging, promotion and tag stops, [ostend](#rb.ostend) makes each push itself on your `y`, from the practice [regulus](#rb.regulus) to the stand-in; no clone is made and no push line is typed.

<a id="rb.practiceclosing"></a>
### Closing a round

1. Delete the stand-in's `POSTULANT_LOCAL` branch at its branches page, `https://github.com/bhyslop/recipebottle-grandstand-practice/branches`, as the real closeout deletes the public one.
2. Delete every `palaestra_*` directory beside the repository the round ran from: from an [exedra](#rb.exedra), those in `«practice home»/seat`, and none beside the maintainer repository.
3. Record what the round surfaced.
   A finding in the procedure is an edit to this ordinatio and a re-render; a finding in the instrument is a repair and another round.
   The next round opens by recreating the practice [narthex](#rb.narthex), and the stand-in too where it no longer carries the real repository's two branches and nothing else, so neither is deleted here, and neither is the tag the round left.

<a id="rb.thecohobations"></a>
## The cohobations

1. Write the prepared text, the commit message the candidate carries onto public main, in a file of its own.
   Its shape: a brief of at most 72 characters, a blank line, then three to five bullets, each opening `- `, a bullet's further lines opening with two spaces, no line wider than 72 characters and none ending in a space.
   The bullets say what the [olympiad](#rb.olympiad) changes and why, grouped by area.
   A session may draft its words; you give your word on them before the cut.
   The text guides the private reading and replaces none of it.
2. Settle the public name the [olympiad](#rb.olympiad) will carry: three numbers joined by dots, none opening on a zero unless it is zero itself, as `0.4.0`, and one the public repository holds as no tag and no branch.
   The name is yours to give; a re-cut keeps it, since it is spent only when [ostend](#rb.ostend) tags it.
   It is written into the kit, so it is part of the delivered tree: the cut a run of the walk scripts is laid from takes this same name, or the run proves another tree.
3. Run `tt/rbvw-e.Essai.agora.sh «prepared text» «public name»`, naming the text by its absolute path.
   It asks nothing of you while it runs and makes no remote act: it checks the name's shape and then the text's before anything else and refuses either out of shape, then gates the tree and the base, refusing a name the public repository already holds, cuts the [regulus](#rb.regulus) into `../rbthdr_regulus/regulus` with the text as its commit message and the name written into its kit, and proves it.
   A [regulus](#rb.regulus) already standing there is first moved aside by [sepose](#rb.sepose).
4. Read its verdict and the base inventory it prints.
   On any red, repair on the maintainer tree, commit and push, and run it again.
5. On a green battery, have a run of the walk scripts made on the delivered tree the cohobation cut, from the guide `RBSEO-ephebeia_order.adoc` and its handbook `RBSEG-ephebeia_ground.adoc`, which lays the run from a cut taken in the [palaestra](#rb.palaestra); the test is the delivered tree, never the world that cut it.
   No further run is owed where one has already run dry on the delivered tree this [regulus](#rb.regulus) carries.
   Every step of the run stands in those two and the texts they cite, and none stands here.
6. Where the run did not run dry, run another cohobation once its repairs have been delivered, and have a fresh run made on the delivered tree that one cuts.

A cohobation has run dry when its battery is green and a run made from the guide has run dry, as the guide defines that, on a cut carrying the same delivered tree as the cohobation's [regulus](#rb.regulus); only then do the two steps below follow.
A cohobation whose delivered tree no run has judged still owes its run.

<a id="rb.censusinquest"></a>
### The census inquest

From the outspan of a chat dispatched after the dry cohobation's commit is pushed, so that its tree is the one the cohobation cut, run `tt/vom-i.Inquest.sh` and read its statistics table: the row `VOr_ew7`, the Bash guide's one-form substitution read, must stand at zero.
If it does not, repair and run another cohobation.

<a id="rb.quiettrunk"></a>
### Hold the trunk quiet

From the dry cohobation until promotion, commit nothing on the trunk that changes delivered bytes, a kit parcel install above all.
The reveal re-checks that the [regulus](#rb.regulus) still matches the maintainer tree, and drift sends the cycle back to cohobations.
The commits [docimasy](#rb.docimasy) itself makes, marshal zero's and those of the `gauntlet`, change only site-scoped settings, which the cut scrubs, so they are not drift; but a run red inside the depot-lifecycle fixture of the `gauntlet` before its tear-down case leaves a commit that is, and a re-cut over it refuses until that commit is reverted.

<a id="rb.thereveal"></a>
## The reveal

<a id="rb.revealpreparation"></a>
### Prepare

At the GitHub console, by hand:

1. Delete the [narthex](#rb.narthex) repository `scaleinv/recipebottle-staging` at the foot of its settings page:
   - `https://github.com/scaleinv/recipebottle-staging/settings`

   Then create it again, private and empty, with no README, ignore file or license, from this page, which fills in the owner, the name and Private; look that Private is selected before you create it:
   - `https://github.com/new?owner=scaleinv&name=recipebottle-staging&visibility=private`

   [Docimasy](#rb.docimasy) refuses a [narthex](#rb.narthex) holding an earlier cut.
2. Delete the public repository's `POSTULANT_LOCAL` branch left by the previous [olympiad](#rb.olympiad), so the staging push creates it fresh.
   The repository's branch ruleset refuses the delete: relax it at its editable page, `https://github.com/scaleinv/recipebottle/settings/rules/1880505`, delete the branch at the branches page, `https://github.com/scaleinv/recipebottle/branches`, and restore the ruleset at once.
   That page prints no rule's state, so read the ruleset restored by GitHub's API, which asks no sign-in, and see that its `enforcement` reads `active`:

   ```
   curl -s https://api.github.com/repos/scaleinv/recipebottle/rulesets/1880505
   ```

   A read just after a save can still show the old state; where it does, read again after a pause.
3. List the billing links again with `tt/rbw-db.PayorListsBillingLinks.sh`, and remove any depot no longer needed.
   Then check the payor credential with `tt/rbw-ap.CheckPayorCredential.sh`, since the payor's sign-in can lapse within hours under the organization's sign-in policy, and cure a lapse as the [docimasy](#rb.docimasy) red path below says.
4. Close any stale open pull request on the public repository.

<a id="rb.docimasyact"></a>
### Docimasy

Run `tt/rbvw-d.Docimasy.agora.sh` in the multiplexer session, since its last hour runs unattended.
It gates the [narthex](#rb.narthex), confirms the [regulus](#rb.regulus) still matches the maintainer tree, and then stops four times:

1. It names the base push into the private [narthex](#rb.narthex): public main's tip pushed as the main of the [narthex](#rb.narthex), which the pull request needs before it can be opened.
   Answer `y` and it makes the push.
2. It names the preview push: the [regulus](#rb.regulus) pushed as `POSTULANT_LOCAL` into the [narthex](#rb.narthex).
   Answer `y` and it makes the push, then verifies both by remote read and prints a line for each.
3. It prints a sign-in URL and code to renew your session.
   Open the URL in a browser and enter the code before it times out; this is the fresh sign-in the unattended hour needs.
4. It hands off the private reading, printing the compare and commit links, the console steps and the prepared text, and then asks whether to proceed with marshal zero and the `gauntlet`.
   Answer `y`; that answer is marshal zero's confirmation too, so it lists what it blanks and asks nothing more.
   Leave only once the `gauntlet` has begun: marshal zero blanks the regime and commits that, and the `gauntlet` runs for about an hour on two new cloud projects, committing regime changes as it goes.

<a id="rb.regulusreading"></a>
While the `gauntlet` runs, take the private reading.
The [regulus](#rb.regulus) is one commit atop public main, so that commit is everything the public will newly see, and its pull request in the private [narthex](#rb.narthex) is where you read it; the file list [ostend](#rb.ostend) shows later carries names only.
Signed in to GitHub, open the compare link [docimasy](#rb.docimasy) printed, `main...POSTULANT_LOCAL`, its base `main` and its head `POSTULANT_LOCAL`, never the reverse, and press "Create pull request"; its title and description fill from the prepared text.
Read its "Files changed" through, then merge it by "Squash and merge", which the merge button's menu offers, looking before you confirm that the commit's text shows the brief and its bullets and no branch name, and never press "Delete branch": [ostend](#rb.ostend) needs `POSTULANT_LOCAL` standing in the [narthex](#rb.narthex).
Before you give your word that it is merged, see the merge by a read: the main of the [narthex](#rb.narthex) has moved off the base [docimasy](#rb.docimasy) pushed, public main's tip, and an agent beside you may make the read.
The two lines name different commits once the merge has been accepted; where they name the same one, no pull request was merged, so return to the compare link:

```
git ls-remote git@github.com:scaleinv/recipebottle-staging.git main
git ls-remote git@github.com:scaleinv/recipebottle.git main
```

Anything that should not be public means no merge, a repair and another cohobation, the `gauntlet` then running or run being spent.
A pull request's page can show a large diff only in part (GitHub documents a limit of 20,000 lines or 1 MB of diff for its Enterprise Server editions, and github.com's own figure is unread), so what the page does not show stands on the cut's assays alone.
[Ostend](#rb.ostend) refuses to open until the main of the [narthex](#rb.narthex) holds the [regulus](#rb.regulus) tree.

On green it grants the [cachet](#rb.cachet) and points you to [ostend](#rb.ostend).
Then undo the settings commits the run left on the maintainer tree, marshal zero's and those of the `gauntlet`, with one revert each, newest first, so that none reaches the trunk; the [cachet](#rb.cachet) holds over the reverted tree, and the freshness check [ostend](#rb.ostend) takes over it still matches the [regulus](#rb.regulus).
Type this in the maintainer repository, «run base» being the commit beneath marshal zero's, the maintainer tree's head before [docimasy](#rb.docimasy) ran:

```
git revert --no-edit «run base»..HEAD
```

Before [ostend](#rb.ostend), browse the `POSTULANT_LOCAL` branch of the [narthex](#rb.narthex) on GitHub: the file tree, the rendered README with its pictures and anchors, and the single commit.
Go on only when it reads as a clean public face.

On red:

- First push whatever commits the failed run left on the maintainer tree, or the next [essai](#rb.essai) refuses an unpushed tree and the next [docimasy](#rb.docimasy) refuses at marshal zero; where the run went red inside the depot-lifecycle fixture before its tear-down case, the next [docimasy](#rb.docimasy) also refuses at its freshness check until that fixture's commit is reverted.
- If the payor credential check fails, the payor's sign-in has lapsed: in a terminal of your own, since it reads a URL you paste, reinstall it with `tt/rbw-gPI.PayorInstall.sh «client secret JSON»`, naming the client secret file saved when the payor was established, the one whose client ID matches `RBRP_OAUTH_CLIENT_ID`, then run [docimasy](#rb.docimasy) again.
- If the sign-in fails or times out, run [docimasy](#rb.docimasy) again; if it fails twice, read the identity trust's health with `tt/rbw-jd.FoedusDescry.sh`.
- If the `gauntlet` failed for a reason outside the candidate, such as a quota wall or a transient cloud fault, release the depot it stranded with `tt/rbw-dU.PayorUnmakesDepot.sh «project-id»` and run [docimasy](#rb.docimasy) again; a base and preview already pushed are recognized and not asked for again.
  Run that door from a tree whose settings do not select the depot: from the run's own tree, whose settings name it, the door refuses and names its recovery.
- If the `gauntlet` found a real defect, release the stranded depot the same way, repair on the maintainer tree, and return to the cohobations.

<a id="rb.ostendact"></a>
### Ostend

Run `tt/rbvw-o.Ostend.agora.sh` and stay with it throughout; it is short.
It requires the [cachet](#rb.cachet), re-checks the [narthex](#rb.narthex) and the maintainer tree, and refuses to go further until the main of the [narthex](#rb.narthex) holds the [regulus](#rb.regulus) tree, the private reading merged; its refusal prints the compare link.
Then it stops four times:

1. It shows the full file list of the [regulus](#rb.regulus), the prepared text public main will carry, and the public name.
   Read them, then answer `y`.
2. It reads the public repository, and refuses a public name held there anywhere but as a tag at the [regulus](#rb.regulus) tip: nothing is pushed, and the cycle returns to the cohobations under another name.
   Then it names the staging push, the [kerygma](#rb.kerygma), the one act that cannot be undone.
   Answer `y` and it pushes the [regulus](#rb.regulus) to the public repository as `POSTULANT_LOCAL`, main untouched.
   It confirms public main did not move and `POSTULANT_LOCAL` stands at the [regulus](#rb.regulus) tip.
3. It names the promotion.
   Answer `y` and it pushes the [regulus](#rb.regulus) onto public main as a fast-forward, never forced.
   It confirms public main now equals the [regulus](#rb.regulus) tip.
4. It names the tag, the public name going onto the commit just promoted, for good.
   Answer `y` and it pushes that one tag, never forced.
   It confirms the tag on the public repository comes to the [regulus](#rb.regulus) tip; from then on the links a delivered kit prints open.

If a push fails, [ostend](#rb.ostend) stops and names git's exit: fix the cause, relaxing the ruleset at its editable page and restoring it at once if it refused, and run [ostend](#rb.ostend) again; a staging push that was already accepted is accepted again as no change and is confirmed.
Where the promotion was accepted and the tag did not, declined or refused, run [ostend](#rb.ostend) again too, before any delete of the closeout: it passes the freshness check by, since public main already stands at the [regulus](#rb.regulus) tip, makes the two accepted pushes again as no change, and asks for the tag.
If promotion is refused as a non-fast-forward, public main moved since the cut: stop, never force, and re-cut atop it.

<a id="rb.freshclonerecipe"></a>
[Ostend](#rb.ostend) makes the three public pushes itself, from the [regulus](#rb.regulus) to the public repository's URL, each naming one explicit refspec and never forced, and the [regulus](#rb.regulus) keeps no remote and no upstream through all of them.
No fresh clone is made for the promotion, and you type no push line in the reveal.

<a id="rb.closeout"></a>
## Closeout

1. Run `tt/rbvw-l.Epopteia.agora.sh «public name»`.
   It reads where each link the delivered kit prints comes to rest, at the address the kit prints, the tag, and on the same pages of public main, in a fresh browser profile signed in to nothing, with a positive and a negative control on every page it opens, whether the README or a glossary page.
   It needs Google Chrome on the station: on Linux `google-chrome` on the search path, on macOS in the system's applications folder.
   It pauses ten seconds before every page load after its first, and reads the tag and then public main, making at each three control loads for every page the links open and one load per link, so a reading of a kit printing some fifty links runs about half an hour.
   Either control reading wrong halts it with exit 1; a page served that is neither the README, known by a heading link of its own, nor a glossary page, known by its address and by the anchored terms its own links name, or that changes from one to the other between loads, halts it with exit 3, naming the title the page came to rest under; and a link that missed ends it with exit 2 and is a finding.
   Links into main go live only at promotion, and those into the tag only once it is pushed; before the push the `pyx` sweep proved that each link's fragment equals an id the page it opens holds.
   A reading that finds each id present has not proven a link lands, so no step here takes one as proof.
2. Spot-check the repository front page and the github.io render.
3. Delete the public `POSTULANT_LOCAL` branch: the branch ruleset refuses the delete, so relax it at `https://github.com/scaleinv/recipebottle/settings/rules/1880505`, delete the branch at the branches page, `https://github.com/scaleinv/recipebottle/branches`, and restore the ruleset at once.
   Read it restored by GitHub's API, as the preparation does, and see that its `enforcement` reads `active`, reading again after a pause where a read just after the save shows the old state:

   ```
   curl -s https://api.github.com/repos/scaleinv/recipebottle/rulesets/1880505
   ```

   Then delete the [narthex](#rb.narthex) repository at the foot of its settings page:
   - `https://github.com/scaleinv/recipebottle-staging/settings`

   An agent beside you may read both repositories to confirm the deletes.
4. Delete every `rbthdr_*` directory beside the maintainer repository.
5. Release any depot the `gauntlet` left standing: a green run leaves the one it levied in place, its link the one the billing account gained since the preparation's listing.
   First check the payor credential with `tt/rbw-ap.CheckPayorCredential.sh`, curing a lapse as the [docimasy](#rb.docimasy) red path says, then list the depots with `tt/rbw-dl.PayorListsDepots.sh` and the billing links with `tt/rbw-db.PayorListsBillingLinks.sh`.
   Release each such depot with `tt/rbw-dU.PayorUnmakesDepot.sh «project-id»`, run from a tree whose settings do not select it, since from a tree whose settings name it the door refuses and names its recovery.
   Then run all three again: the credential holds, the depots list shows the released one marked for deletion, and the billing links no longer name it, save where its unlink failed and its link waits on the project's purge.
6. Record the [olympiad](#rb.olympiad) in `RBSPH-ProjectHistory.adoc`, the project's history, with its public name and the commit of the maintainer trunk the dry [cohobation](#rb.cohobation) cut its [regulus](#rb.regulus) from, which the maintainer repository's move reads; this procedure carries no dated record.
   Name each ruling the entry cites by what it ruled and whose word it was, never by a date: the census's timeless-prose reading, `VOr_h8v`, finds a date-shaped token in the history's prose.

## Glossary

<a id="rb.olympiad"></a>
**Olympiad**

One dated public state of Recipe Bottle, one in a series: the tree public `main` carries once a reveal has promoted it, known ever after by its public name, its date and its commit.
The public name is three numbers joined by dots, as `0.4.0`, given once and to one commit: it stands as a tag on the public repository that never moves, and in the one constant of the kit that the kit's printed links are built from.
Each [olympiad](#rb.olympiad) stands as the public face until the next promotion makes its successor.
Named for the numbered span of four years by which the Greeks dated events, each one counted in its series.

<a id="rb.regulus"></a>
**Regulus**

The cut deliverable: exactly one commit atop the live public base, built by addition from the paths the perambulation ships, on the sole branch `POSTULANT_LOCAL`, holding zero remotes.
The dry [regulus](#rb.regulus) the reveal discloses is bit-for-bit the [regulus](#rb.regulus) the [cohobations](#rb.cohobation) proved; a terminal re-cut would break exactly that identity.
Named for the pure metal that settles out of a crucible.

<a id="rb.kerygma"></a>
**Kerygma**

Wire Contract Wythe.
The single irreversible public act: the [regulus](#rb.regulus) pushed onto the public repository as the unmerged `POSTULANT_LOCAL` branch, `main` untouched.
The staging push, not the promotion, carries promotion-grade gravity: a public object store cannot be un-disclosed; promotion after it is discoverability, not [kerygma](#rb.kerygma).
Named for a herald's public proclamation.

<a id="rb.hierophant"></a>
**Hierophant**

The veiled application that conducts the release ceremony through three commands; it checks everything, and makes the reveal's five pushes itself, each on your answer.

<a id="rb.essai"></a>
**Essai**

The repair command: checks the public name and the prepared text, gates, cuts the [regulus](#rb.regulus) and proves it, with no remote act.

<a id="rb.cohobation"></a>
**Cohobation**

One run of [essai](#rb.essai), repeated until one runs dry: green, with a run of the walk scripts that has run dry on a cut carrying the same delivered tree as its [regulus](#rb.regulus).

<a id="rb.docimasy"></a>
**Docimasy**

The proving command: previews the [regulus](#rb.regulus) into the [narthex](#rb.narthex) with its base, hands off the private reading, runs the `gauntlet`, and grants the [cachet](#rb.cachet).

<a id="rb.narthex"></a>
**Narthex**

The private repository the preview and its base are pushed into and the private reading is merged in, created and deleted by hand.

<a id="rb.cachet"></a>
**Cachet**

The recorded verdict that the `gauntlet` ran green against exactly this [regulus](#rb.regulus); [ostend](#rb.ostend) will not run without it.

<a id="rb.ostend"></a>
**Ostend**

The showing command: the file-list review, the [kerygma](#rb.kerygma), promotion, and the tag that gives the public name.

<a id="rb.sepose"></a>
**Sepose**

Moving a prior working directory aside to a timestamped sibling instead of deleting it.

<a id="rb.agora"></a>
**Agora**

The real world: the public repository, the real [narthex](#rb.narthex) and the `rbthdr_` working directories; what is shown here is disclosed.

<a id="rb.palaestra"></a>
**Palaestra**

The practice world: a private stand-in for the public repository, its own [narthex](#rb.narthex) and the `palaestra_` working directories; nothing shown here is public.

<a id="rb.exedra"></a>
**Exedra**

The clone, standing beneath a practice home the operator names, from which the practice doors are run.
