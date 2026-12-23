# Set Up a Payor

## The walk

### Goal

A payor stands for this clone: its manor project stands in the attendant's Google Cloud organization, with an OAuth consent screen whose audience is Internal and a desktop OAuth client of its own; the payor's OAuth credential is installed from that client; the Microsoft Entra application the federation trust will ride stands registered, allowing public client flows; the payor, workforce, federation and depot settings the track has you fill stand filled; and every settings change stands committed.

The documents to take up, in this order: the `README.md` at the root of the clone; the onboarding guide it tells you to run; from that guide's start menu, the payor track; and the guided procedures the payor track names in its first four steps, each where the track names it.
Walk the payor track from its first step through the step "Install OAuth credentials", and stop there, before "Instaurate the Manor": the steps after it belong to another walk.
Other documents stand in the clone — the other tracks, the guides other commands print, and the project's code and configuration files beyond those a direction names — and are left unopened, as a newcomer might not think to open them.

The ground this walk stands on: the attendant already administers a Google Cloud organization and a Microsoft Entra tenant, and holds an open Google Cloud billing account, and this walk founds none of the three.
In the organization guide, do only the steps it gives one who already administers an organization, steps 4 to 6, which read, save and validate the organization's numeric ID and commit the settings file.
Where the federation guide offers to skip founding a tenant to one who already holds it, take that road.
The user the attendant signs in as at the tenant, the block's "Microsoft Entra administrator", is the citizen a later walk Girds as the depot's first governor, and it stands already.
Where the track asks for a value of your own choosing, choose it yourself and say what you chose, save three the block carries: the cloud prefix is the block's "Cloud prefix" and the depot moniker its "Depot moniker", since the depots this clone founds are asked after later by that prefix alone; and the provider ID the federation guide has you fill in `RBRF_PROVIDER_ID` is the block's "Federation provider ID", fresh for this try.
Where the track has you fill `RBRP_OPERATOR_EMAIL`, fill it with the block's "Google account": the install checks it against the account that authorizes it.
The workforce pool's ID is not this walk's to fill: a later walk writes it ahead of "Instaurate the Manor", so leave it blank.
The attendant's organization may already hold a Recipe Bottle payor project: this walk founds its own beside it, under its own Project ID, and never opens, changes or takes up the one standing.
An organization holds one Recipe Bottle manor, standing on one workforce pool, and that pool is a later walk's to meet, at "Instaurate the Manor": this walk founds no pool.

### The browser window

A browser window on a profile of its own, signed in to Google Cloud, at `https://console.cloud.google.com/`, as the block's "Google account", the account that administers the attendant's organization and holds the billing account, and to the Microsoft Entra admin center, at `https://entra.microsoft.com/`, as the block's "Microsoft Entra administrator", the tenant's administrator.
The profile is the browser profile named `rbvp_mystagogue`.
To the attendant this window is the automated Chrome, and the profile's name only text to match: the hand-over asks no yes, and the walk says in its place, as a statement asking nothing, in the turn of its own reading of which Chrome runs, that it works in that Chrome and that the window is left alone until handed back, and it asks after an account only where a console shows one other than the file's line names; the attendant tells the window by the first line of text in the menu the round profile picture at the window's top right opens, which reads `rbvp_mystagogue`.
Whatever other account the profile holds signed in, this walk opens no page of it.
Where, at the hand-over, a notice titled `Project scheduled for deletion` stands over the Google Cloud page, the account picture shows no tooltip while it stands: close the notice by its own button, touching nothing else in it, open `https://console.cloud.google.com/` again in the same tab, and read the account the page then names; where a sign-in page, or one asking the account to verify it is them, stands in that tab instead, read the account that page names.
You work the consoles in it yourself, save the acts below.
Name a project, to the attendant and in what you report, by its Project ID and never by its name alone: more than one project may wear one name.

### Acts reserved to the attendant

Each act below is the attendant's to perform, never yours.

Reserved to the attendant at the window, proving identity — signing in to Google Cloud: where Google Cloud asks for a sign-in, lands on a page listing remembered accounts each marked signed out, or names an account other than the block's "Google account", the attendant signs in there, in the tab you opened, as that account.
Where Google asks that account for its password again, on a page saying the organization wants to make sure it is really them, the attendant types it there, in the same tab: that is the organization's own rule, and it returns on its own timer.

Reserved to the attendant at the window, proving identity — signing in to the Microsoft Entra admin center: where the admin center asks for a sign-in, or names an account other than the block's "Microsoft Entra administrator", the attendant signs in there, in the tab you opened, as that account.

Reserved to the attendant at the window, granting access — admitting the application to the tenant: in the Microsoft Entra admin center, once you have filled the new application registration as the federation guide directs, the attendant clicks the button that registers it.

Reserved to the attendant at the window, granting access — allowing public client flows: on the new registration's authentication page, the attendant sets public client flows to enabled and saves, or sets the manifest value the federation guide names where the page reads otherwise.

Reserved to the attendant at the window, founding a project: on the project creation page, once you have set the project name, the Project ID and the organization, the block's "Google Cloud organization, as the console shows it", as the establish guide directs, and have read the Project ID back to the attendant beside the one the payor settings carry, the attendant clicks the button that creates the project.

Reserved to the attendant at the window, committing money — choosing the billing account that funds the manor: on the billing accounts page the establish guide sends you to, read each "Active" account listed there to the attendant by its name and its Account ID, and name the one whose Account ID the block gives as "Billing account ID"; the attendant's yes to that one, as the account that funds the manor and every depot this clone founds, is this act, and on it you write that Account ID into the payor settings as the guide directs.

Reserved to the attendant at the window by name, as an act none of the kinds above fits — accepting a service's terms on the account's behalf: at the last step of the OAuth consent screen's configuration, the attendant reads the linked terms, checks the box agreeing to them if they accept, and then clicks the buttons that continue and create the configuration.

Reserved to the attendant at the window, bringing a secret into being: on the payor project's Credentials page, under APIs & Services, once you have started a new OAuth client there from "Create credentials" and then "OAuth client ID", and set the application type and name, as the establish guide directs, the attendant clicks the button that creates the client, downloads its JSON file, and moves that file from wherever their browser saved it into the `client_secrets` subdirectory of the secrets directory, whose path you tell them.

Reserved to the attendant, at the window and at their own terminal, proving identity: the install door waits for a paste at a hidden prompt your own terminal cannot answer, so the attendant runs it, `tt/rbw-gPI.PayorInstall.sh`, in a terminal of their own, exactly as the track gives it with the path of the JSON file, and reads nothing back to you while it runs.
Give them one block to paste at their terminal, which starts the door inside a tmux session named `rb-payor-install` and copies everything that session shows into a file, then puts them in that session; name that file outside the clone, where you can read it, and spell the block with its path in place of FILE, the clone's in place of CLONE and the JSON file's in place of JSON:

```bash
tmux new-session -d -s rb-payor-install
tmux pipe-pane -t rb-payor-install -o 'cat >> FILE'
tmux send-keys -t rb-payor-install 'CLONE/tt/rbw-gPI.PayorInstall.sh JSON' Enter
if test -n "${TMUX:-}"; then tmux switch-client -t rb-payor-install; else tmux attach -t rb-payor-install; fi
```

The door prints an address to open in a browser and names none: the attendant pastes it into the address bar of the window, the automated Chrome, the one whose profile menu's first line of text reads `rbvp_mystagogue`, and does not click it in the terminal; where the page asks them to choose an account, they choose the block's "Google account".
Once the door has ended and the attendant says so, read that file for what it printed, stripping the terminal's control codes as you read.

Reserved to the attendant at the window, granting access — consenting to the payor's permissions: on the screens that follow, the attendant reviews the permissions the payor's application asks for, checks each one to grant it, and continues; when the window lands on a page saying the localhost site cannot be reached, they copy that page's whole address and paste it at the install door's waiting prompt.

### Confirmations

Once every act above is done, confirm each of these, and report what each showed:

- `tt/rbw-rpv.ValidatePayorRegime.sh` passes.
- `tt/rbw-rpr.RenderPayorRegime.sh` shows `RBRP_OAUTH_CLIENT_ID` holding the client ID of the OAuth client the attendant created, and `RBRP_OPERATOR_EMAIL` holding the block's "Google account"; this fails where either stands blank, since the validate door above passes them blank.
- `tt/rbw-rov.ValidateOauthRegime.sh` passes.
- `tt/rbw-rdv.ValidateDepotRegime.sh` passes, its cloud prefix and depot moniker the block's "Cloud prefix" and "Depot moniker".
- `tt/rbw-rfv.ValidateFederationRegime.sh` passes, its provider ID the block's "Federation provider ID".
- `tt/rbw-rwv.ValidateWorkforceRegime.sh` fails naming `RBRW_WORKFORCE_POOL_ID`, the blank pool ID a later walk's step fills, as the organization guide says it will, and names no fault in the organization ID.
- At the window, the payor project, the one whose Project ID the payor settings carry as `RBRP_PAYOR_PROJECT_ID` in `rbmm_moorings/rbrp.env`, stands under the block's "Google Cloud organization, as the console shows it", its OAuth consent screen's audience reads Internal, and it holds exactly one OAuth client.
- At the window, the Entra application registration shows public client flows enabled.
- `git status --short`, run in the clone, prints nothing: every change the track had you make stands committed.
- Name to the attendant what this walk founded outside the clone, since no check of the clone asks after any of it and each is theirs to account for by hand: the payor project, by its Project ID, with its consent screen and OAuth client, and the Entra application registration.
