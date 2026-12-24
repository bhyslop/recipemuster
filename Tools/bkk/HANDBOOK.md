# Bash Kennel (BKK) — the station handbook

This handbook carries two things the kit's README does not: the receiving station's road to the whistle, and how the kennel behaves in a repository with more than one worktree.
The README, `Tools/bkk/README.md`, is the kennel itself: its doors, its collars and its refusals.

## The road to the whistle

This kit is delivered as source.
The parcel carries `Tools/bkk/` whole, and the station you install it on builds the kennel itself, through its own whistle.

This is the road from an installed parcel to a whistle that answers.
It is three acts.
Walk them in order, from the repository root.

The parcel install writes kit directories and nothing else: it does not touch your `tt/` directory, so the doors are yours to mint.
That is one act, through the substrate's own emitters.

## What the kennel asks of the station

**A tackroom.** The kennel homes the pinned Rust toolchain and the cargo registry in a store beside the clone, apart from the station user's own rustup and cargo homes.
One store serves every clone standing beside it.
A station file may leave the tackroom out, so it is the kennel that refuses a station without one.

**rustup, on the path of the shell you run the doors from.** The kennel finds `rustup` on that path and runs the `cargo` standing in the same directory, so every build states its channel through rustup's own `cargo`.
It looks nowhere past the path, and it installs neither.
Lay rustup by its own installer and choose no default toolchain, the installer's `--default-toolchain none`: the kennel lays every channel it needs into the tackroom, so a default laid in your own rustup home serves nothing here.
The installer lays `cargo`, `rustc` and `rustup` together in Cargo's bin directory.
Before it runs it says that this directory will be added to your `PATH` by modifying the profile files it names, and once it has run it says you may need to restart your current shell.
A door takes its path from the shell that runs it: its script under `tt/` and every bash file that script execs on the way to the door, `Tools/buk/bul0/bul_turnpike.sh` and `Tools/buk/bud0/bud_dispatch.sh` among them, leave `PATH` as they find it, and a bash that is neither interactive nor a login shell reads no startup file.
So a shell started after the install finds rustup where that shell reads one of the files the installer named, and a shell already open when the installer ran does not, until it is started again.
Where the path offers no `rustup`, or no `cargo` stands beside it, every door that builds refuses naming this section.

**The pinned channel answering from it.** The kennel states its channel on every cargo invocation rather than inheriting whatever the store defaults to, and proves it by asking that toolchain's own compiler for its release before anything runs.
A routine invocation verifies and refuses; it never downloads unasked.
The toolchain is laid by the kennel's rebed door, on your word.

**A committed repository.** Every kennel door reads the repository a collar stands in and refuses while anything is uncommitted — a source file, a test file, an untracked file alike.
This is what makes each verdict map to a position, and it fires during the kennel's own build, so the acts below end with a commit before the whistle is blown.

**Kits under `Tools/`.** The kennel's own election file names its roots as `Tools/bkk/...`, so `BURC_TOOLS_DIR=Tools` in your `burc.env`.

**A pin at the repository root.** The kennel pins its own channel for its own crate, but every other crate it launches is answered for by the pin standing at your root:

```toml
[toolchain]
channel = "1.90.0"
```

A crate with no pin above it is refused by name rather than built against whatever the store defaults to.
This bites at the first collar you launch, not at the whistle.

**A `clippy.toml` at the repository root.** A collar names the directory whose lint governance it wears, and the substrate's own suite collar names `.` — your root.
The lint list is yours, not the kit's; an empty one is a valid answer:

```toml
disallowed-methods = []
```

A muzzle directory holding no lint list is refused as a muzzle nothing wears.

**A copy of `burc.env`, where a `vvp_parcels` directory stands beside the repository.** At a main checkout with that directory beside it, every kennel door but the whistle's own report refuses until `vvp_parcels/vvp_jetty/<BURC_ENDONYM>/burc.env` matches the repository's `burc.env` byte for byte.
The `vvp_jetty` directory is laid by hand, once per station, by the station's operator, at its setup and at mode `1777`, the mode of the directory beside it.
Where it stands nowhere, the refusal says so and prints the command that lays it, `mkdir -m 1777 '<parent>/vvp_parcels/vvp_jetty'`, the refusal spelling `<parent>`, the directory the repository stands in, whole.
Each repository's own subdirectory and copy are laid by the line the refusal prints after it, or alone where `vvp_jetty` stands; run before `vvp_jetty` stands, that line says so and lays nothing.
A repository with no `vvp_parcels` beside it needs none of this.

**The substrate already seated.** Act 2 drives two of its creation doors, `buw-tt-cbl` and `buw-tt-cbo`; a station that has not yet minted them mints them the same way, from `Tools/buk/README.md`.

**Every exergue a collar declares struck once first.** A collar's own `BKRR_STRIKE` field names the door that writes the generated file its `BKRR_EXERGUE` field points at, and a fresh seat's first derby refuses at the first collar whose exergue no door has struck yet — the refusal names that door.
Run it once, ahead of the first derby.

## Act 1 — Declare the tackroom

Add the tackroom to your station file — the one your `burc.env` names in `BURC_STATION_FILE`:

```bash
BURS_TACKROOM=../tackroom-buk
```

It is relative to the project root, as the station log's directory is; the station config regime refuses an absolute value, naming the variable.
A station file without it is admitted, so the kennel refuses a missing tackroom at the first kennel door, naming the variable and this line.
It must not be the station user's home directory, nor anything inside that user's `.rustup` or `.cargo` — keeping the kennel's store apart from the station user's own toolchain is the whole point of the redirection, and the kennel refuses a declaration that collapses it.

The pinned channel — the one named in `Tools/bkk/bk0/rust-toolchain.toml` — is laid into that store by the kennel's own door rather than by hand, so nothing is installed here.
Act 2 mints that door beside the others, and Act 3 runs it once, ahead of the whistle.

## Act 2 — Mint the door roster

Seventeen doors, each written by the substrate's creation doors, each naming the kennel's workbench by its path beneath the tools directory, `bkk/bk0/bkw_workbench.sh`.
A kennel door's file carries nothing of the repository it stands in, so the door these write is the door the kennel ships.

Twelve take the plain form:

```bash
tt/buw-tt-cbl.CreateTabTargetBatchLogging.sh bkk/bk0/bkw_workbench.sh \
  bkw-w.Whistle bkw-l.Lineup bkw-t.Tattoo bkw-h.Heel bkw-z.Muzzle \
  bkw-g.Gangline bkw-s.Scoop bkw-B.Bleach bkw-c.Scent bkw-n.Delouse bkw-k.Kennelman bkw-r.Rebed
```

Five — Mush, Derby, Futurity, bale and unbale — take the form whose command writes its own station log:

```bash
tt/buw-tt-cbo.CreateTabTargetBatchOwnlog.sh bkk/bk0/bkw_workbench.sh \
  bkw-m.Mush bkw-d.Derby bkw-f.Futurity bkw-A.Bale bkw-u.Unbale
```

That form's configuration line says `buuc_ownlog`: each of the five consumes its tenant's streams and renders the station log itself, and under that word the dispatch composes the names of the station log's three members and creates no file, leaving the kennel to write all three members or none — without it the dispatch curates the members line by line and destroys the interleaving the station log exists to hold.
A door minted in the plain form, its configuration line saying no word, still runs; it simply keeps a poorer station log than the kennel writes.

The workbench routes whatever doors stand, so mint the ones you use; the whole seventeen is the ordinary choice — and rebed is not optional, since every refusal that finds the pinned toolchain missing names it.
The substrate's roll call, `tt/buw-tt-rc.RollCall.sh`, lists any kennel door you have not stood, and names in red any that a later kennel edition no longer enrolls.

Then ignore the kennel's build directory, if your repository does not already:

```
**/target/
```

The kennel builds into `Tools/bkk/bk0/target/`, and the door law reads untracked files exactly as it reads modified ones.
Without this line the first whistle refuses on the output of its own build — it names the directory, so the refusal is legible, but it is cheaper not to meet it.

Now commit the doors and that ignore line.
The kennel's build refuses a dirty tree, so this commit is part of the road rather than housekeeping after it.

## Act 3 — Lay the toolchain, then blow the whistle

```bash
tt/bkw-r.Rebed.sh
```

It takes no argument.
It stands on the tackroom fence and lays each channel the kennel requires whose compiler does not answer, uninstalling it under the tackroom and installing it at the minimal profile with clippy and rustfmt, then proving it again; a channel that answers is left as it stands.
It then converges the kennel and performs every heel and strike the derby's preflight names, and it is safe to drive at any time.
This is the one door that downloads a toolchain, and it does so only when you run it; drive it again whenever a refusal names it.

```bash
tt/bkw-w.Whistle.sh
```

It takes no argument.
It stands on the tackroom fence, proves the pinned channel's compiler answers, builds the kennel binary where the seat has outrun it, and then reports the kennel's own making in three lines: the position it was built at, the channel its pin asked for, and the compiler that answered.

The first run compiles the kennel and takes a few minutes.
Later runs rebuild only when the source has moved.

A whistle that answers is the road walked.
What you can now do with it — the doors, declaring a collar, and the refusals you will meet — is the kit's README, `Tools/bkk/README.md`.

## Working across worktrees

A plain clone needs none of this section.
It is for a repository that carries linked worktrees — `git worktree add` — beside its [main worktree](#bkscl_main_worktree).

<a id="bkscl_main_worktree"></a>
**main worktree**

The worktree a repository's clone stands in, holding the administrative directory every other worktree of that repository shares — the concept is git's, defined in git's worktree documentation, and nothing here restates it.
To the kennel a [main worktree](#bkscl_main_worktree) is where self-geography runs, and it is the delivered root of every [linked worktree](#bkscl_linked_worktree) added from it.

<a id="bkscl_linked_worktree"></a>
**linked worktree**

A further worktree added to a repository beside its [main worktree](#bkscl_main_worktree), sharing that worktree's administrative directory — the concept is git's, defined in git's worktree documentation, and nothing here restates it.
To the kennel a [linked worktree](#bkscl_linked_worktree) is the tree a door derives a delivered root for: its [main worktree](#bkscl_main_worktree), whose built binaries the binary election may borrow.

### Where a door learns its geography

A kennel door asks git, from inside the repository it entered, where that worktree's own git directory stands and where the git directory its worktrees share stands.
Nothing is configured, and no file or variable states the answer.

- **A main worktree** — a plain clone's own working tree among them — answers the same directory twice. The door runs over itself: the tree it entered is the work tree, and its own build output is where the binaries stand.
- **A linked worktree** answers its own administrative directory and, as the shared one, its main worktree's `.git`. That main worktree is the linked worktree's **delivered root**: the tree whose built binaries the binary election may borrow.
- **A linked worktree whose main worktree does not stand** — removed, or a shared directory that is no main worktree's `.git`, as a bare repository's is — refuses, saying the geography does not derive and naming what git answered. It never falls back to running over itself.

The answer is read where a delivered root is consumed, and where a `vvp_parcels` directory stands beside the repository, to judge the shared copy of `burc.env` at a main worktree alone.
Suites, the muzzle, lineup, gangline, scoop and the leash never take it for themselves.
A linked worktree is never held to that copy, its siblings each free to hold a `burc.env` of their own.

### Two residences

In a linked worktree an app has two residences, and every verdict names both: the borrow candidate at the delivered root, and its own residence in the worktree, each joined from the collar's `BKRR_RESIDENCE` and `BKRR_BYNAME`.

- A reader borrows the delivered root's binary while the tree over its elected set is the same in both, and runs its own build once the worktree's source has outrun it. An own build that is absent or outrun refuses, naming heel.
- A reader holding no elected set never borrows: it runs its own build, current over its closure's package directories, or refuses naming heel.
- A writer is pinned to the delivered root's binary, so a binary built in a linked worktree never writes to a live store.
- Heel writes the worktree's own residence and nothing else, and refuses a residence that resolves inside the delivered root. A linked worktree added inside its own main worktree is the shape that meets this refusal.

Every verdict says which geography it read — self, or dispatched with its delivered root — on the election line and in the proclamation.

### The Loosebox under a dispatch

On a plain station the Loosebox stands beside the worktree, as the kit's glossary, `Tools/bkk/GLOSSARY.md`, says.
A door run in a linked worktree keeps its Loosebox on station ground beside that worktree, and a dispatcher that hands a door roots of its own places it where those roots say.

On every road a door reads the root from one variable and computes nothing, and an absent root refuses rather than falling back.
A door driven in a linked worktree is an ordinary door of that worktree — by its relative path, or through a dispatcher's own door that runs it there — so the door's working directory is that worktree, and the geography above derives there.
