<a id="bu.formulary"></a>
**Formulary**

The coordinator script dispatch runs for a Tabtarget, routing its [colophon](#bu.colophon) to the implementation and holding no command logic of its own.
It is either a [workbench](#bu.workbench) or a [testbench](#bu.testbench).

<a id="bu.workbench"></a>
**Workbench**

A [formulary](#bu.formulary) that routes commands for a kit, named `{prefix}w_workbench.sh`, or `{prefix}w0_workbench.sh` where lettered files of its family stand beside it.
Every command it routes runs in an executable CLI module its zipper enrolls.

<a id="bu.testbench"></a>
**Testbench**

A [formulary](#bu.formulary) that routes tests for a kit, named `{prefix}t_testbench.sh`.
Its scenarios invoke the doors under test and assess what each did, and BUK itself ships none.

<a id="bu.colophon"></a>
**Colophon**

The routing identifier in the filename of a Tabtarget, everything before the first dot, its hyphen and the case-significant suffix after it included, such as `rbw-cr`.
It determines which [formulary](#bu.formulary) handles the dispatch.

<a id="bu.frontispiece"></a>
**Frontispiece**

The human-readable description in the filename of a Tabtarget, in PascalCase, standing after the [colophon](#bu.colophon) and its dot, such as `Rack`.

<a id="bu.imprint"></a>
**Imprint**

An optional parameter embedded in the filename of a Tabtarget after the [frontispiece](#bu.frontispiece) and a second dot, naming a target, an instance or a configuration variant, such as `tadmor` in `rbw-cr.Rack.tadmor.sh`.

<a id="bu.config-regime"></a>
**Config Regime**

A structured configuration family: an [assignment](#bu.assignment) of values, and a config regime module enrolling each variable's type, constraints and purpose, which validates and renders them.

<a id="bu.assignment"></a>
**Assignment**

A shell-sourceable file of `VAR=value` lines carrying the values of one [Config Regime](#bu.config-regime).

<a id="bu.catena"></a>
**Catena**

A variable of a [Config Regime](#bu.config-regime) whose one value carries several elements, delimited by runs of whitespace, so that no element contains any.

<a id="bu.loosebox"></a>
**Loosebox**

The place a worktree's derived and rebuildable build products stand, outside every source tree, one per worktree.

<a id="bu.endonym"></a>
**Endonym**

A repository's own identity, as the repository itself declares it: the name it gives itself, which no reader derives from a directory, a remote or a path, distinct from every other repository's.

<a id="bu.regime-kindle"></a>
**Regime Kindle**

The silent initialization of a [Config Regime](#bu.config-regime) from its [assignment](#bu.assignment): it sets defaults, detects unexpected variables and builds derived structures.

<a id="bu.regime-validate"></a>
**Regime Validate**

The strict check of every variable the [Regime Kindle](#bu.regime-kindle) of a [Config Regime](#bu.config-regime) enrolled, against its type and constraints, rejecting on the first that fails.

<a id="bu.regime-render"></a>
**Regime Render**

The diagnostic display of the state of a [Config Regime](#bu.config-regime), the path of the file it was sourced from included.

<a id="bu.burc-regime"></a>
**BURC Regime**

The [Config Regime](#bu.config-regime) for project-level BUK settings, which define repository structure and Tabtarget infrastructure.
Its [assignment](#bu.assignment) stands as `burc.env` in the project's moorings directory.

<a id="bu.burc-station-file"></a>
**BURC\_STATION\_FILE**

Path to the developer's personal [BURS Regime](#bu.burs-regime) assignment file.

<a id="bu.burc-tabtarget-dir"></a>
**BURC\_TABTARGET\_DIR**

Project directory containing every Tabtarget the repository offers.

<a id="bu.burc-tabtarget-delimiter"></a>
**BURC\_TABTARGET\_DELIMITER**

The single character separating the tokens in the filename of a Tabtarget.

<a id="bu.burc-tools-dir"></a>
**BURC\_TOOLS\_DIR**

Project directory containing the BUK utilities and the project's tool scripts.

<a id="bu.burc-project-root"></a>
**BURC\_PROJECT\_ROOT**

The repository root, expressed relative to the location of the [BURC Regime](#bu.burc-regime) assignment file.

<a id="bu.burc-managed-kits"></a>
**BURC\_MANAGED\_KITS**

The kits this repository receives by parcel, carried as a [catena](#bu.catena).
Each element is a kit's own directory name beneath [BURC\_TOOLS\_DIR](#bu.burc-tools-dir).

<a id="bu.burc-temp-root-dir"></a>
**BURC\_TEMP\_ROOT\_DIR**

Parent directory for the scratch subdirectories, one per dispatch.

<a id="bu.burc-output-root-dir"></a>
**BURC\_OUTPUT\_ROOT\_DIR**

Parent directory containing `current/`, the output directory of a dispatch.

<a id="bu.burc-loosebox-root-dir"></a>
**BURC\_LOOSEBOX\_ROOT\_DIR**

Parent directory holding one [loosebox](#bu.loosebox) per worktree.

<a id="bu.burc-log-last"></a>
**BURC\_LOG\_LAST**

Filename stem of the Station Log member holding the most recent dispatch's stream.

<a id="bu.burc-log-ext"></a>
**BURC\_LOG\_EXT**

File extension of every Station Log member, without its leading dot.

<a id="bu.burs-regime"></a>
**BURS Regime**

The [Config Regime](#bu.config-regime) for developer-level BUK settings, its [assignment](#bu.assignment) personal to each developer and never committed to version control.
Every path value it carries is relative to the project root, and an absolute one is refused, naming the variable and the relative form.

<a id="bu.burs-user"></a>
**BURS\_USER**

The local developer's username.

<a id="bu.burs-log-dir"></a>
**BURS\_LOG\_DIR**

Directory where the Station Log stands, relative to the project root.
The station template writes it as `station-log-buk` beside the project root, so the clones standing side by side share one Station Log.

<a id="bu.burs-tackroom"></a>
**BURS\_TACKROOM**

Root of the tool store the clones beside a project draw from, the one place kits keep large immutable tooling rather than each clone holding its own copy, relative to the project root.
It is optional, and a kit whose store is missing refuses in its own voice, naming this variable.

<a id="bu.burs-hayloft"></a>
**BURS\_HAYLOFT**

Folder where a station keeps the archives of its aged Station Log members and run folders, relative to the project root.
It is optional, and a kit that needs the folder refuses in its own voice, naming the line to add.

<a id="bu.burd-regime"></a>
**BURD Regime**

The ephemeral runtime state dispatch assembles while a Tabtarget runs, written once to that run's dispatch file, which [BURD\_BURD\_FILE](#bu.burd-burd-file) names and every coordinator and CLI below the dispatch reads.

<a id="bu.burd-now-stamp"></a>
**BURD\_NOW\_STAMP**

Unique timestamp of the dispatch, combining date, time, process id and a random component.

<a id="bu.burd-git-context"></a>
**BURD\_GIT\_CONTEXT**

Output of git's describe command, capturing the repository's state at dispatch time.

<a id="bu.burd-config-dir"></a>
**BURD\_CONFIG\_DIR**

Absolute path to the project's moorings directory, handed on by the trampoline, `tt/z-coachman.sh`.

<a id="bu.burd-seat"></a>
**BURD\_SEAT**

The directory whose `tt/` the Tabtarget was reached through, absolute and symlink-resolved.
A trampoline that enters another tree than its own still hands on the seat it stood in.

<a id="bu.burd-burd-file"></a>
**BURD\_BURD\_FILE**

Path of this run's dispatch file, `burd.env` in [BURD\_TEMP\_DIR](#bu.burd-temp-dir), which dispatch writes once before the coordinator starts and copies under the same name into [BURD\_OUTPUT\_DIR](#bu.burd-output-dir).

<a id="bu.burd-token-3"></a>
**BURD\_TOKEN\_3**

The third token in the filename of the Tabtarget: the [imprint](#bu.imprint), if present.

<a id="bu.burd-target"></a>
**BURD\_TARGET**

The complete Tabtarget string as dispatch received it.

<a id="bu.burd-temp-dir"></a>
**BURD\_TEMP\_DIR**

Ephemeral scratch directory for this dispatch alone.

<a id="bu.burd-output-dir"></a>
**BURD\_OUTPUT\_DIR**

Fixed output directory for this dispatch, `current/`.

<a id="bu.burd-transcript"></a>
**BURD\_TRANSCRIPT**

Path to the transcript file within the temporary directory.

<a id="bu.burd-tools-dir"></a>
**BURD\_TOOLS\_DIR**

Path to the project's tools root directory, derived from [BURC\_TOOLS\_DIR](#bu.burc-tools-dir) during dispatch setup.

<a id="bu.burd-buk-dir"></a>
**BURD\_BUK\_DIR**

Path to the BUK directory beneath [BURC\_TOOLS\_DIR](#bu.burc-tools-dir), derived during dispatch setup.

<a id="bu.burd-log-last"></a>
**BURD\_LOG\_LAST**

Absolute path to the latest Station Log member, overwritten by each dispatch.

<a id="bu.burd-log-same"></a>
**BURD\_LOG\_SAME**

Absolute path to the curated same-name Station Log member, one for each combination of command and target.

<a id="bu.burd-log-hist"></a>
**BURD\_LOG\_HIST**

Absolute path to the timestamped historical Station Log member.

<a id="bu.burd-no-log"></a>
**BURD\_NO\_LOG**

A declaration the Tabtarget makes of itself, that its dispatch keeps no Station Log, said by the configuration word `buuc_nolog`.
It is a static property of the Tabtarget file and is never inherited.

<a id="bu.burd-interactive"></a>
**BURD\_INTERACTIVE**

A declaration of interactive mode the Tabtarget makes of itself, said by the configuration word `buuc_interactive`: output goes to the terminal uncurated.
It is a static property of the Tabtarget file and is never inherited.

<a id="bu.bure-regime"></a>
**BURE Regime**

The ambient [Config Regime](#bu.config-regime) for caller-supplied overrides to BUK's behavior, its variables set directly in the caller's environment rather than sourced from a file.

<a id="bu.bure-verbose"></a>
**BURE\_VERBOSE**

Verbosity level controlling diagnostic output, one of `0`, `1`, `2` or `3`.
`0` is quiet; `1` shows each module's verbose lines; `2` enables the bash trace in dispatch and shows debug messages; `3` shows debug and trace messages, without the bash trace.

<a id="bu.bure-color"></a>
**BURE\_COLOR**

Operator override for the color of output, one of `auto`, `0` or `1`, read during dispatch and never written.

<a id="bu.bure-hyperlinks"></a>
**BURE\_HYPERLINKS**

Operator switch for terminal hyperlinks, `1` or `0`, `1` by default, read during dispatch and never written.
`0` renders every link's URL beside its text, for a terminal or multiplexer that drops the escape.
