# <a id="ReleaseRunbook"></a>Release Procedure

How the maintainer takes a candidate from repair to a promoted public [olympiad](#Olympiad).
The [hierophant](#Hierophant) conducts three commands and stops wherever your hands are needed; this procedure says what to do at each stop and between the commands.
The law behind it is the Marshal Operations branch of the spec: where the two disagree the law wins, and the disagreement is a finding to raise.
The words in capitals are defined in the glossary at the end.

Run every command from the maintainer repository, or in practice from the practice seat where one stands, with its tree committed and pushed: each [hierophant](#Hierophant) command refuses an uncommitted tree, [essai](#Essai) also refuses an unpushed one, and each builds itself before it runs.
Run the long commands inside a terminal multiplexer session, and keep a second pane open beside it for the lines you type.

Some acts need your own hands: every console act, every answer to a prompt, those to the five pushes among them, the private reading of the candidate at its pull request in the [narthex](#Narthex), and ruling each finding.
An agent working beside you may conduct the rest: the commands that prompt nothing, reading what they print against this procedure, drafting the prepared text for your word, and committing findings memos.

Every command conducts in the world its tabtarget names last: a door ending `.agora.sh` conducts the real ceremony in the [agora](#Agora), and one ending `.palaestra.sh` the practice ceremony in the [palaestra](#Palaestra), against a private stand-in for the public repository.
There is no default world, and the two never mix: each world has its own repositories, its own working directories and its own [cachet](#Cachet), and every banner the tool prints names the world it is in.

1. [Standing ground](#StandingGround): once per station.
2. [Practice](#ThePractice): rounds in the [palaestra](#Palaestra) until one surfaces nothing.
3. [The cohobations](#TheCohobations): [essai](#Essai), repeated until a [cohobation](#Cohobation) runs dry.
4. [The reveal](#TheReveal): [docimasy](#Docimasy) with the private reading, then [ostend](#Ostend).
5. [Closeout](#Closeout): liveness, the spot-check, the deletes and the record.

## <a id="Rules"></a>Rules

- Only the staging push inside [ostend](#Ostend) cannot be undone. [Essai](#Essai) and [docimasy](#Docimasy) never touch the public face, but once a [cachet](#Cachet) stands, run [essai](#Essai) again only when a finding forces a re-cut: a new [cohobation](#Cohobation) discards the [cachet](#Cachet) and the preview.
- The tool makes every push of the reveal itself, the two into the private [narthex](#Narthex) and the three public ones, the last of them a tag, each from the [regulus](#Regulus) behind a yes-or-no prompt of its own that names the address and the refspec, and answering `y` is your act.
- A finding means re-cut, never patch forward: repair on the maintainer tree, commit and push, and run a new [cohobation](#Cohobation).
- The [regulus](#Regulus) the reveal shows is the one the dry [cohobation](#Cohobation) proved, never a fresh cut.
- A public name is given once: the tag that gives it never moves, and no name the public repository holds is given again.
- A [cachet](#Cachet) granted in the [palaestra](#Palaestra) never admits a showing in the [agora](#Agora), nor one granted in the [agora](#Agora) a showing in the [palaestra](#Palaestra); [ostend](#Ostend) refuses it and names both worlds.

<a id="RuledOrder"></a>[Ostend](#Ostend) stages and promotes in one run, so whatever proves the candidate to a stranger comes before the reveal.

<a id="TheYomp"></a>No greenfield walk of the manor is made against promoted public main, by hand or by a walking session.
The stranger proof is a run of walks made by walking sessions in the cohobations below, where an [olympiad](#Olympiad) calls for one, before the reveal; after promotion the tree identity [ostend](#Ostend) checks and the closeout's spot-check are what meet the promoted face.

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
   The release links two more, the two projects the `gauntlet` levies.
   The account's ceiling on links is read nowhere, so a short ceiling is met as a refused link at levy, whose refusal names the depot it stranded unlinked and the remedies: remove a depot no longer needed, or ask Google for a higher quota.
   Remove depots you no longer need beforehand with `tt/rbw-dU.PayorUnmakesDepot.sh «project-id»`.
   The count can hold a depot already removed, where its unlink failed and its link waits on the project's purge.
5. Delete any working directory the retired bash release instruments left beside the maintainer repository; the [hierophant](#Hierophant) never uses them.

## <a id="ThePractice"></a>Practice

The whole ceremony is practiced end to end in the [palaestra](#Palaestra) before the real cycle, from the first [cohobation](#Cohobation) through the promotion and the hygiene deletes, round after round until a round surfaces nothing.
Practice protects against a fumble (a wrong push, a misread prompt, a hygiene step that bites) and nothing against a secret riding the candidate's own bytes, which a practice round and a real round publish alike; the cut's assays and the private reading at the [narthex](#Narthex) guard that.

Practice differs from the real ceremony in these ways alone: [essai](#Essai) reads the stand-in before it cuts and refuses one that has drifted, printing the steps to recreate it; [docimasy](#Docimasy) skips the sign-in and the `gauntlet`, hands off the private reading at its end, and prints the steps to recreate the practice [narthex](#Narthex) when it refuses one that is not fresh; the [cachet](#Cachet) it grants admits a showing in the [palaestra](#Palaestra) alone; the practice [regulus](#Regulus) stands in its own directory, `../palaestra_regulus/regulus`; and a practice round makes no run of the walk scripts, though the run a real cohobation owes is laid from a cut taken in the [palaestra](#Palaestra), as the cohobations below say.
One gap is accepted: the stand-in carries no copy of the real repository's branch ruleset, so the refused staging-branch delete is never met in practice.

### <a id="PracticeGround"></a>Practice standing ground

Once per station.
Practice needs only part of the standing ground above: its commands read the practice base remote and never the real one, so step 1 waits for the cohobations.
List step 4's billing links before each round; practice runs no `gauntlet`.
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
Run the practice doors from the seat and never from the maintainer repository: its [regulus](#Regulus) lands inside the practice home.

### <a id="PracticeOpening"></a>Opening a round

At the GitHub console, by hand, delete the practice [narthex](#Narthex) `bhyslop/recipebottle-picadero-practice` and create it again whenever a push has touched it since its last recreate: a round leaves its base, its preview and its merged pull request standing there, and [docimasy](#Docimasy) refuses a [narthex](#Narthex) holding an earlier cut.
Delete it at the foot of its settings page:

- `https://github.com/bhyslop/recipebottle-picadero-practice/settings`

Then create it again, private and empty, with no README, ignore file or license, from this page, which fills in the owner, the name and Private; look that Private is selected before you create it:

- `https://github.com/new?owner=bhyslop&name=recipebottle-picadero-practice&visibility=private`

A [narthex](#Narthex) no push has touched since its last recreate needs no recreate.
Either way, read it and confirm it is empty; the line prints nothing:

- `git ls-remote git@github.com:bhyslop/recipebottle-picadero-practice.git`

The tool prints each reset where it is owed: in the [palaestra](#Palaestra), [docimasy](#Docimasy) prints the steps above when it refuses a [narthex](#Narthex) that is not fresh, and [essai](#Essai) reads both repositories below before it cuts and prints the stand-in steps when the stand-in has drifted.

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
- `cd "${FRESH_CLONE}"`
- `git remote remove origin`
- `git push git@github.com:bhyslop/recipebottle-grandstand-practice.git main:main`
- `git push git@github.com:bhyslop/recipebottle-grandstand-practice.git main:POSTULANT_LOCAL`

Then read the stand-in again with the first line above and confirm both branches stand at real public main's commit.

Discard the fresh clone afterwards with `rm -rf "${FRESH_CLONE}"`; it is never a working directory of the ceremony.

### <a id="PracticeRound"></a>A practice round

A practice cut needs a delivered change against public main, or there is nothing for its one commit to carry.
The public name makes one by itself, since the cut writes it into the kit: give a name other than the one public main's kit carries, as the next [olympiad](#Olympiad) will, and the tree you practice from needs no change of its own.
A name given in practice is spent on the stand-in alone.

Run the three commands under their practice doors, reading each stop as the real section of the same name describes it:

1. Run `tt/rbvw-e.Essai.palaestra.sh «prepared text» «public name»`, naming a prepared text by its absolute path and a public name, as the cohobations below describe them.
   It cuts the [regulus](#Regulus) into `../palaestra_regulus/regulus` atop the stand-in.
   Run from a practice seat, it also warns that the one-home corpus check stands down for want of a kraal register; a seat never stands beside one, and the warning costs the cohobation nothing.
2. At the console, delete the stand-in's `POSTULANT_LOCAL` branch, as the reveal's preparation deletes the real one.
3. Run `tt/rbvw-d.Docimasy.palaestra.sh`.
   It gates the practice [narthex](#Narthex), confirms the [regulus](#Regulus) still matches the maintainer tree, and stops twice, for the base push and then the preview push into the practice [narthex](#Narthex): answer `y` to each and it makes the push, then confirms both by remote read.
   It asks for no sign-in and runs no `gauntlet`, hands off the private reading, and grants a practice [cachet](#Cachet).
   Take the reading as the reveal describes it: open the pull request in the practice [narthex](#Narthex), read its files and merge it, never deleting its branch.
4. Run `tt/rbvw-o.Ostend.palaestra.sh`.
   It refuses until the main of the practice [narthex](#Narthex) holds the [regulus](#Regulus) tree, then stops four times, exactly as the real [ostend](#Ostend) does (the file list with the prepared text and the public name, the staging push, the promotion, the tag), but every push it makes lands on the stand-in, never the public repository.

A practice cohobation whose battery is green has run dry for the round.
The reading's pull request is a console act, yours in practice as in the reveal.

<a id="PracticeCloneRecipe"></a>At the practice staging, promotion and tag stops, [ostend](#Ostend) makes each push itself on your `y`, from the practice [regulus](#Regulus) to the stand-in; no clone is made and no push line is typed.

### <a id="PracticeClosing"></a>Closing a round

1. Delete the stand-in's `POSTULANT_LOCAL` branch, as the real closeout deletes the public one.
2. Delete every `palaestra_*` directory beside the maintainer repository.
3. Record what the round surfaced.
   A finding in the procedure is an edit to this ordinatio and a re-render; a finding in the instrument is a repair and another round.
   The next round opens by recreating the practice [narthex](#Narthex), and the stand-in too where it no longer carries the real repository's two branches and nothing else, so neither is deleted here, and neither is the tag the round left.

## <a id="TheCohobations"></a>The cohobations

1. Write the prepared text, the commit message the candidate carries onto public main, in a file of its own.
   Its shape: a brief of at most 72 characters, a blank line, then three to five bullets, each opening `- `, a bullet's further lines opening with two spaces, no line wider than 72 characters and none ending in a space.
   The bullets say what the [olympiad](#Olympiad) changes and why, grouped by area.
   A session may draft its words; you give your word on them before the cut.
   The text guides the private reading and replaces none of it.
2. Settle the public name the [olympiad](#Olympiad) will carry: three numbers joined by dots, none opening on a zero unless it is zero itself, as `0.4.0`, and one the public repository holds as no tag and no branch.
   The name is yours to give; a re-cut keeps it, since it is spent only when [ostend](#Ostend) tags it.
   It is written into the kit, so it is part of the delivered tree: the cut a run of the walk scripts is laid from takes this same name, or the run proves another tree.
3. Run `tt/rbvw-e.Essai.agora.sh «prepared text» «public name»`, naming the text by its absolute path.
   It asks nothing of you while it runs and makes no remote act: it checks the name's shape and then the text's before anything else and refuses either out of shape, then gates the tree and the base, refusing a name the public repository already holds, cuts the [regulus](#Regulus) into `../rbthdr_regulus/regulus` with the text as its commit message and the name written into its kit, and proves it.
   A [regulus](#Regulus) already standing there is first moved aside by [sepose](#Sepose).
4. Read its verdict and the base inventory it prints.
   On any red, repair on the maintainer tree, commit and push, and run it again.
5. On a green battery, have a run of the walk scripts made on the delivered tree the cohobation cut, from the guide `RBSEO-ephebeia_order.adoc` and its handbook `RBSEG-ephebeia_ground.adoc`, which lays the run from a cut taken in the [palaestra](#Palaestra); the test is the delivered tree, never the world that cut it.
   No further run is owed where one has already run dry on the delivered tree this [regulus](#Regulus) carries.
   Every step of the run stands in those two and the texts they cite, and none stands here.
6. Where the run did not run dry, run another cohobation once its repairs have landed, and have a fresh run made on the delivered tree that one cuts.

A cohobation has run dry when its battery is green and a run made from the guide has run dry, as the guide defines that, on a cut carrying the same delivered tree as the cohobation's [regulus](#Regulus); only then do the two steps below follow.
A cohobation whose delivered tree no run has judged still owes its run.

### <a id="CensusInquest"></a>The census inquest

From the outspan of a chat dispatched after the dry cohobation's commit is pushed, so that its tree is the one the cohobation cut, run `tt/vom-i.Inquest.sh` and read its statistics table: the row `VOr_ew7`, the Bash guide's one-form substitution read, must stand at zero.
If it does not, repair and run another cohobation.

### <a id="QuietTrunk"></a>Hold the trunk quiet

From the dry cohobation until promotion, land nothing on the trunk that changes delivered bytes, a kit parcel install above all.
The reveal re-checks that the [regulus](#Regulus) still matches the maintainer tree, and drift sends the cycle back to cohobations.
The commits [docimasy](#Docimasy) itself makes, marshal zero's and those of the `gauntlet`, change only site-scoped settings, which the cut scrubs, so they are not drift; but a run red inside the depot-lifecycle fixture of the `gauntlet` before its tear-down case leaves a commit that is, and a re-cut over it refuses until that commit is reverted.

## <a id="TheReveal"></a>The reveal

### <a id="RevealPreparation"></a>Prepare

At the GitHub console, by hand:

1. Delete the [narthex](#Narthex) repository `scaleinv/recipebottle-staging` at the foot of its settings page:
   - `https://github.com/scaleinv/recipebottle-staging/settings`

   Then create it again, private and empty, with no README, ignore file or license, from this page, which fills in the owner, the name and Private; look that Private is selected before you create it:
   - `https://github.com/new?owner=scaleinv&name=recipebottle-staging&visibility=private`

   [Docimasy](#Docimasy) refuses a [narthex](#Narthex) holding an earlier cut.
2. Delete the public repository's `POSTULANT_LOCAL` branch left by the previous [olympiad](#Olympiad), so the staging push creates it fresh.
   The repository's branch ruleset refuses the delete: relax it at its editable page, `https://github.com/scaleinv/recipebottle/settings/rules/1880505`, delete the branch, and restore the ruleset at once.
3. List the billing links again with `tt/rbw-db.PayorListsBillingLinks.sh`, and remove any depot no longer needed.
   Then check the payor credential with `tt/rbw-ap.CheckPayorCredential.sh`, since the payor's sign-in can lapse within hours under the organization's sign-in policy, and cure a lapse as the [docimasy](#Docimasy) red path below says.
4. Close any stale open pull request on the public repository.

### <a id="DocimasyAct"></a>Docimasy

Run `tt/rbvw-d.Docimasy.agora.sh` in the multiplexer session, since its last hour runs unattended.
It gates the [narthex](#Narthex), confirms the [regulus](#Regulus) still matches the maintainer tree, and then stops four times:

1. It names the base push into the private [narthex](#Narthex): public main's tip pushed as the main of the [narthex](#Narthex), which the pull request needs before it can be opened.
   Answer `y` and it makes the push.
2. It names the preview push: the [regulus](#Regulus) pushed as `POSTULANT_LOCAL` into the [narthex](#Narthex).
   Answer `y` and it makes the push, then verifies both by remote read and prints a line for each.
3. It prints a sign-in URL and code to renew your session.
   Open the URL in a browser and enter the code before it times out; this is the fresh sign-in the unattended hour needs.
4. It hands off the private reading, printing the compare and commit links, the console steps and the prepared text, and then asks whether to proceed with marshal zero and the `gauntlet`.
   Answer `y`; that answer is marshal zero's confirmation too, so it lists what it blanks and asks nothing more.
   Leave only once the `gauntlet` has begun: marshal zero blanks the regime and commits that, and the `gauntlet` runs for about an hour on two new cloud projects, committing regime changes as it goes.

<a id="RegulusReading"></a>While the `gauntlet` runs, take the private reading.
The [regulus](#Regulus) is one commit atop public main, so that commit is everything the public will newly see, and its pull request in the private [narthex](#Narthex) is where you read it; the file list [ostend](#Ostend) shows later carries names only.
Signed in to GitHub, open the compare link [docimasy](#Docimasy) printed, `main...POSTULANT_LOCAL`, its base `main` and its head `POSTULANT_LOCAL`, never the reverse, and press "Create pull request"; its title and description fill from the prepared text.
Read its "Files changed" through, then merge it by "Squash and merge", which the merge button's menu offers, looking before you confirm that the commit's text shows the brief and its bullets and no branch name, and never press "Delete branch": [ostend](#Ostend) needs `POSTULANT_LOCAL` standing in the [narthex](#Narthex).
Anything that should not be public means no merge, a repair and another cohobation, the `gauntlet` then running or run being spent.
A pull request's page can show a large diff only in part (GitHub documents a limit of 20,000 lines or 1 MB of diff for its Enterprise Server editions, and github.com's own figure is unread), so what the page does not show stands on the cut's assays alone.
[Ostend](#Ostend) refuses to open until the main of the [narthex](#Narthex) holds the [regulus](#Regulus) tree.

On green it grants the [cachet](#Cachet) and points you to [ostend](#Ostend).
Then undo the settings commits the run left on the maintainer tree, marshal zero's and those of the `gauntlet`, with one revert each, newest first, so that none reaches the trunk; the [cachet](#Cachet) holds over the reverted tree, and the freshness check [ostend](#Ostend) takes over it still matches the [regulus](#Regulus).
Type this in the maintainer repository, «run base» being the commit beneath marshal zero's, the maintainer tree's head before [docimasy](#Docimasy) ran:

```
git revert --no-edit «run base»..HEAD
```

Before [ostend](#Ostend), browse the `POSTULANT_LOCAL` branch of the [narthex](#Narthex) on GitHub: the file tree, the rendered README with its pictures and anchors, and the single commit.
Go on only when it reads as a clean public face.

On red:

- First push whatever commits the failed run left on the maintainer tree, or the next [essai](#Essai) refuses an unpushed tree and the next [docimasy](#Docimasy) refuses at marshal zero; where the run went red inside the depot-lifecycle fixture before its tear-down case, the next [docimasy](#Docimasy) also refuses at its freshness check until that fixture's commit is reverted.
- If the payor credential check fails, the payor's sign-in has lapsed: in a terminal of your own, since it reads a URL you paste, reinstall it with `tt/rbw-gPI.PayorInstall.sh «client secret JSON»`, naming the client secret file saved when the payor was established, the one whose client ID matches `RBRP_OAUTH_CLIENT_ID`, then run [docimasy](#Docimasy) again.
- If the sign-in fails or times out, run [docimasy](#Docimasy) again; if it fails twice, read the identity trust's health with `tt/rbw-jd.FoedusDescry.sh`.
- If the `gauntlet` failed for a reason outside the candidate, such as a quota wall or a transient cloud fault, release the depot it stranded with `tt/rbw-dU.PayorUnmakesDepot.sh «project-id»` and run [docimasy](#Docimasy) again; a base and preview already pushed are recognized and not asked for again.
  Run that door from a tree whose settings do not select the depot: from the run's own tree, whose settings name it, the door refuses and names its recovery.
- If the `gauntlet` found a real defect, release the stranded depot the same way, repair on the maintainer tree, and return to the cohobations.

### <a id="OstendAct"></a>Ostend

Run `tt/rbvw-o.Ostend.agora.sh` and stay with it throughout; it is short.
It requires the [cachet](#Cachet), re-checks the [narthex](#Narthex) and the maintainer tree, and refuses to go further until the main of the [narthex](#Narthex) holds the [regulus](#Regulus) tree, the private reading merged; its refusal prints the compare link.
Then it stops four times:

1. It shows the full file list of the [regulus](#Regulus), the prepared text public main will carry, and the public name.
   Read them, then answer `y`.
2. It reads the public repository, and refuses a public name held there anywhere but as a tag at the [regulus](#Regulus) tip: nothing is pushed, and the cycle returns to the cohobations under another name.
   Then it names the staging push, the [kerygma](#Kerygma), the one act that cannot be undone.
   Answer `y` and it pushes the [regulus](#Regulus) to the public repository as `POSTULANT_LOCAL`, main untouched.
   It confirms public main did not move and `POSTULANT_LOCAL` stands at the [regulus](#Regulus) tip.
3. It names the promotion.
   Answer `y` and it pushes the [regulus](#Regulus) onto public main as a fast-forward, never forced.
   It confirms public main now equals the [regulus](#Regulus) tip.
4. It names the tag, the public name going onto the commit just promoted, for good.
   Answer `y` and it pushes that one tag, never forced.
   It confirms the tag on the public repository comes to the [regulus](#Regulus) tip; from then on the links a delivered kit prints open.

If a push fails, [ostend](#Ostend) stops and names git's exit: fix the cause, relaxing the ruleset at its editable page and restoring it at once if it refused, and run [ostend](#Ostend) again; a staging push that already landed lands again as no change and is confirmed.
Where the promotion landed and the tag did not, declined or refused, run [ostend](#Ostend) again too, before any delete of the closeout: it passes the freshness check by, since public main already stands at the [regulus](#Regulus) tip, makes the two landed pushes again as no change, and asks for the tag.
If promotion is refused as a non-fast-forward, public main moved since the cut: stop, never force, and re-cut atop it.

<a id="FreshCloneRecipe"></a>[Ostend](#Ostend) makes the three public pushes itself, from the [regulus](#Regulus) to the public repository's URL, each naming one explicit refspec and never forced, and the [regulus](#Regulus) keeps no remote and no upstream through all of them.
No fresh clone is made for the promotion, and you type no push line in the reveal.

## <a id="Closeout"></a>Closeout

1. Confirm the public README serves at its URL and that every anchor in it resolves on the live page.
   Open the same page at the tag, `https://github.com/scaleinv/recipebottle/blob/«public name»/README.md`, the address the delivered kit's own links name.
   Links into main go live only at promotion, and those into the tag only once it is pushed; before the push only their structure was checked, by the `pyx` sweep.
   A reading that finds each id present has not proven a link lands: among the links you open by hand, open one to an anchor written with a capital, such as `#Provenance`, and see that the page moves to it.
2. Spot-check the repository front page and the github.io render.
3. Delete the public `POSTULANT_LOCAL` branch: the branch ruleset refuses the delete, so relax it at `https://github.com/scaleinv/recipebottle/settings/rules/1880505`, delete the branch, and restore the ruleset at once.
   Then delete the [narthex](#Narthex) repository at the foot of its settings page:
   - `https://github.com/scaleinv/recipebottle-staging/settings`

   An agent beside you may read both repositories to confirm the deletes.
4. Delete every `rbthdr_*` directory beside the maintainer repository.
5. Record the [olympiad](#Olympiad), its public name with it, in `RBSPH-ProjectHistory.adoc`, the project's history; this procedure carries no dated record.

## Glossary

<a id="Olympiad"></a>**Olympiad**

One dated public state of Recipe Bottle, one in a series: the tree public `main` carries once a reveal has promoted it, known ever after by its public name, its date and its commit.
The public name is three numbers joined by dots, as `0.4.0`, given once and to one commit: it stands as a tag on the public repository that never moves, and in the one constant of the kit that the kit's printed links are built from.
Each [olympiad](#Olympiad) stands as the public face until the next promotion makes its successor.
Named for the numbered span of four years by which the Greeks dated events, each one counted in its series.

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

The veiled application that conducts the release ceremony through three commands; it checks everything, and makes the reveal's five pushes itself, each on your answer.

<a id="Essai"></a>**Essai**

The repair command: checks the public name and the prepared text, gates, cuts the [regulus](#Regulus) and proves it, with no remote act.

<a id="Cohobation"></a>**Cohobation**

One run of [essai](#Essai), repeated until one runs dry: green, with a run of the walk scripts that has run dry on a cut carrying the same delivered tree as its [regulus](#Regulus).

<a id="Docimasy"></a>**Docimasy**

The proving command: previews the [regulus](#Regulus) into the [narthex](#Narthex) with its base, hands off the private reading, runs the `gauntlet`, and grants the [cachet](#Cachet).

<a id="Narthex"></a>**Narthex**

The private repository the preview and its base are pushed into and the private reading is merged in, created and deleted by hand.

<a id="Cachet"></a>**Cachet**

The recorded verdict that the `gauntlet` ran green against exactly this [regulus](#Regulus); [ostend](#Ostend) will not run without it.

<a id="Ostend"></a>**Ostend**

The showing command: the file-list review, the [kerygma](#Kerygma), promotion, and the tag that gives the public name.

<a id="Sepose"></a>**Sepose**

Moving a prior working directory aside to a timestamped sibling instead of deleting it.

<a id="Agora"></a>**Agora**

The real world: the public repository, the real [narthex](#Narthex) and the `rbthdr_` working directories; what is shown here is disclosed.

<a id="Palaestra"></a>**Palaestra**

The practice world: a private stand-in for the public repository, its own [narthex](#Narthex) and the `palaestra_` working directories; nothing shown here is public.
