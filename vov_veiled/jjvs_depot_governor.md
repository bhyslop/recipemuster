# Levy a Depot and Gird Its First Governor

## The walk

### Goal

A depot stands for this clone with its first governor: the manor's substrate stands, its APIs enabled, its billing linked, its workforce pool and terrier bucket founded; the federation trust is seated under that pool by the Affiance; the depot is levied under the cloud prefix this clone's depot settings name; its founding governor is seated by the Gird; and that governor holds a Sederunt opened by the Novate.

The documents to take up, in this order: the `README.md` at the root of the clone; the onboarding guide it tells you to run; from that guide's start menu, the payor track; and the federation guide the payor track names, where the track sends you back to it for the governor's subject.
Take up the payor track at the step "Instaurate the Manor" and walk it to its end, the Novate that opens the governor's first Sederunt, and stop there, where the track ends.
Other documents stand in the clone — the other tracks, the guides other commands print, and the project's code and configuration files beyond those a direction names — and are left unopened, as a newcomer might not think to open them.

The ground this walk stands on: an earlier walk on this same clone left a payor standing, its OAuth credential installed and its payor, federation and depot settings filled, as the payor track's steps before "Instaurate the Manor" leave them.
Its workforce settings, in `rbmm_moorings/rbrw.env`, hold the organization ID that walk filled, and the workforce pool's ID stands blank.
Ahead of the step "Instaurate the Manor", write two of them from the block: `RBRW_WORKFORCE_POOL_ID` takes the block's "Workforce pool ID", and `RBRW_SESSION_DURATION` its "Workforce pool session duration".
Every step before the Novate runs under that payor credential.
The attendant's organization may lapse that credential under its own sign-in rule in the time between the two walks: where a door the track gives refuses saying the payor's sign-in has lapsed, the install's re-run below is owed before you go on, and otherwise no renewal of the payor's credential is owed before the Novate.
The citizen the Gird seats is the attendant's own user at the Microsoft Entra tenant, the block's "Microsoft Entra administrator".
Where the track asks for a value of your own choosing, choose it yourself and say what you chose.
An organization holds one Recipe Bottle manor, standing on one workforce pool: the run at "Instaurate the Manor" founds that pool where none stands at the ID the clone names, and takes up as the manor's own a pool standing there only where Recipe Bottle founded it.
It refuses any other pool standing at that ID, and refuses where a Recipe Bottle pool already stands in the organization under any other ID, rather than found a second.
Its line opening `Manor instaurated` says which it did, founded a pool or took one up, and where it took one up, whether it changed the pool's session duration.
Where it takes up a standing pool whose session duration differs from the one the clone names, it changes that pool's duration to the clone's.

### The browser window

A browser window on a profile of its own, signed in to Google Cloud, at `https://console.cloud.google.com/`, as the block's "Google account", the account that administers the attendant's organization, and to the Microsoft Entra admin center, at `https://entra.microsoft.com/`, as the block's "Microsoft Entra administrator", the tenant's administrator, and to no other account.
The profile is the browser profile named `rbvp_mystagogue`, so the window's profile badge should read that name.
You read the console in it yourself, save the acts below.

### Acts reserved to the attendant

Each act below is the attendant's to perform, never yours.

Reserved to the attendant at the window, proving identity — signing in to Google: where Google asks for a sign-in, lands on a page listing remembered accounts each marked signed out, or names an account other than the block's "Google account", the attendant signs in there, in the tab you opened, as that account.
Where Google asks that account for its password again, on a page saying the organization wants to make sure it is really them, the attendant types it there, in the same tab: that is the organization's own rule, and it returns on its own timer.

Reserved to the attendant at the window, proving identity — signing in to the Microsoft Entra admin center: where the admin center asks for a sign-in, or names an account other than the block's "Microsoft Entra administrator", the attendant signs in there, in the tab you opened, as that account.

Reserved to the attendant, at the terminal and then at the window, proving identity — renewing the payor's credential, owed only where a door refuses saying the payor's sign-in has lapsed: the install door waits for a paste at a hidden prompt your own terminal cannot answer, so the attendant runs it, `tt/rbw-gPI.PayorInstall.sh`, at their own terminal, by the path you give them, which serves from any directory, exactly as the payor track's step "Install OAuth credentials" gives it with the path of the JSON file, and reads back to you what it prints before going on.
At the window they open the address it printed, and where the page asks them to choose an account, they choose the block's "Google account".

Reserved to the attendant at the window, granting access — consenting to the payor's permissions at that re-run: on the screens that follow, the attendant reviews the permissions the payor's application asks for, checks each one to grant it, and continues; when the window lands on a page saying the localhost site cannot be reached, they copy that page's whole address and paste it at the install door's waiting prompt.

Reserved to the attendant at the terminal, committing money: the Instaurate door the track gives links the attendant's billing account to the payor project.

Reserved to the attendant at the terminal, granting access — seating the payor's account as administrator of the organization's workforce pools: that same Instaurate run grants the address the payor settings carry in `RBRP_OPERATOR_EMAIL`, the block's "Google account", the role that administers workforce pools across the attendant's organization, so the attendant's running it is this act too.

Reserved to the attendant at the terminal, founding the manor's workforce pool: that same Instaurate run founds the manor's workforce pool in the attendant's organization, and its terrier bucket with it, both standing after the walk, so the attendant's running it is this act too, and nothing further is asked of them.

Reserved to the attendant at the terminal, granting access — seating the federation's provider under the workforce pool: the Affiance door the track gives, naming the federation directory the federation guide wrote the trust values into, whose provider ID is the block's "Federation provider ID", once you have committed whatever stands pending in the clone as the track directs.
Where the door prints a line opening `Provider` that names that ID, gives its state and closes `ensuring current`, the provider stood under the pool before this walk: report that line whole, and that the door takes such a provider up as it stands and changes nothing on it, whatever application its trust names, then ends on its line opening `Manor affianced` as over one it founds.
Where it says instead that it undeleted the provider, report that it restored one standing deleted.

Reserved to the attendant at the terminal, founding a project: the levy door the track gives creates the depot's own Google Cloud project, once you have committed whatever stands pending in the clone as the track directs.

Reserved to the attendant at the terminal, committing money: that same levy run links the depot's project to the attendant's billing account, so the attendant's running it is this act too, and nothing further is asked of them.

Reserved to the attendant at the terminal, granting access — seating the depot's first governor: the Gird door the track gives, naming as its subject the Object ID of the attendant's own user, which you read at the window where the federation guide says it is found.

Reserved to the attendant at the window, proving identity: when the Novate door you run prints a sign-in address and a code, the attendant opens that address, enters the code, and signs in as the user the Gird just seated.

Reserved to the attendant at the window, granting access — consenting at the citizen's first sign-in: where the tenant then asks the user to consent to the scopes the sign-in requests, the attendant accepts, as the federation guide says to expect.

### Confirmations

Once every act above is done, confirm each of these, and report what each showed:

- `tt/rbw-as.EspySederunt.sh` reports a Sederunt standing, with runway left.
- `tt/rbw-dl.PayorListsDepots.sh` lists the depot this walk levied, under the cloud prefix the clone's depot settings name.
- `tt/rbw-rdc.CollateDepotRegime.sh` reports the clone's depot settings level with what the depot was levied with.
- `tt/rbw-jd.FoedusDescry.sh`, naming the federation directory the Affiance named, reports the foedus healthy under the manor's workforce pool.
- `tt/rbw-pr.GovernorRehearsesTerrier.sh` shows the attendant's user holding the governor mantle in this depot.
- `git status --short`, run in the clone, prints nothing: every change the track had you make stands committed.
- Name to the attendant what this walk and the payor walk before it founded outside the clone beyond the depot, since no check of the clone asks after any of it and each is theirs to account for by hand: the workforce pool and the federation's provider seated under it, the terrier bucket and the governor's entry in it, the payor project, by the Project ID the payor settings carry, with its consent screen and OAuth client, and the Entra application registration.
  The depot is the one thing a check of the clone asks after, by the cloud prefix its settings name.
