# Iris

A desktop mail client, written in Rust, designed to hold **a hundred mailboxes and a
million messages** on one machine without ever ceasing to be immediate. Beside the mail
sit a calendar, a task list with goals and habits, and notes, built on the same
principles.

Three stances set it apart:

1. **The organising axis is work, not filing.** A conversation is *to do*, *waiting* or
   *done*. No thematic filing is imposed.
2. **Performance is a design constraint**, not an optimisation. It dictates the
   architecture — cursor pagination, event coalescing, a view model off the display
   thread — and not the other way round.
3. **The kernel does not know what a mail is.** It carries typed events between the
   layers and coalesces them for the display; rules, protocols and sorting live in
   their own crates on top of it. (Until 7.0 it also held a module registry, and
   third-party WebAssembly plugins ran in a sandbox; neither had a use left.)

---

## Status

The foundation is complete and exercised: the suite holds about **1,500 tests** (1,358
tests and 142 interface scenarios, measured for 3.4.0),
including those that genuinely put synchronisation and the rendering engine at fault,
and two headless interface suites driven by real pointer and key events. (7.0 removed the
plugin sandbox and its tests; the count has not been measured again since.)

```bash
cargo test --workspace          # the full suite
cargo run -p iris-app -- doctor # checks the installation
cargo run -p iris-app           # starts the application
```

### Command line

```
iris [run]                     Start the application
iris doctor                    Check the installation
iris register                  Offer Iris to Windows as a mail client
iris unregister                Withdraw that offer
iris --tray                    Start into the notification area
iris mcp                       Serve an AI assistant (MCP over stdio)
iris mailto:<address>          Start and compose to that address
```

Since 7.0 the command line only starts, checks and registers Iris: adding, importing,
listing and synchronising accounts, which duplicated the window, are done there
(`add-account`, `import`, `accounts`, `sync` and `memory` are gone).

An address and a password are enough: discovery chains an embedded table, the domain's
autoconfiguration, the Mozilla database, DNS `SRV`, `MX` and probing — and **says where
the proposed configuration came from**, so that a guess never passes for a certainty.

A configuration profile (`.mobileconfig`) is the other way in: `iris-discover::mobileconfig`
reads its `com.apple.mail.managed` payloads from the XML property list. A signed profile
is a PKCS #7 envelope whose content signing tools often send in pieces (an indefinite
length, 1,000-byte octet strings) with framing between them. A small BER reader takes the
content out and puts it back together; the signature is not checked. Bytes that do not
read as an envelope are searched raw, between `<?xml` and `</plist>`. It only fills the manual screen, which the user reads
before saving. The encryption is decided by the port (993 and 465 direct TLS, any other
STARTTLS), never in the clear whatever the profile says; POP and binary profiles are
refused by name.

**Mail in 3.10.0.**

- **Folder in the reading header.** `shell::dossiers_du_fil` names the folder of the
  latest message by its role, or by the last segment of its path for a custom folder.
  It adds "+N" when other messages of the thread sit elsewhere, and says red for the
  bin and spam.
- **Search.** A text search now drops threads `Store::thread_is_binned` finds thrown
  away, by the queues' own rule: put aside, or no message outside trash and junk.
  Before, a conversation deleted from the results stayed in them. Results are sorted
  newest first unless the query holds `sort:relevance`, which `search::run` strips
  before parsing. The pills under the field (`shell::PASTILLES`) add or remove their
  words in the query and search again; which are on is read back from the query.
- **Invitations.** For each expanded message, `shell::invitation_du_message` looks for
  a `text/calendar` / `application/ics` / `.ics` attachment. It reads it from the raw
  message and has `calendar::invitation` set it against the first local calendar, by
  UID and `RECURRENCE-ID` as `import_ics` stores it. The result is one of five states
  on the message's `invite-state`: to add, in the calendar, changed since,
  cancelled-and-still-there, cancelled. The banner is on that message's card only.
  Its button runs `import_ics`, which upserts, so an invitation is never added twice.
  The conversation is then drawn again: its render cache is cleared and a full
  refresh is asked for.

**Mail in 3.11.0.**

- **Answering an invitation** (`iris-app::invite`) builds an iTIP `REPLY` (RFC 5546)
  from the invitation's own lines: UID, SEQUENCE, RECURRENCE-ID, DTSTART and
  DTEND with their parameters, and ORGANIZER. It adds one ATTENDEE, the mailbox
  answering: its line from the invitation with `PARTSTAT` replaced and `RSVP` dropped,
  or a bare one when it was not listed. The reply is folded at 75 octets and sent to
  the organiser as a `text/calendar; method=REPLY` attachment of a short message,
  from the mailbox the invitation came to, through the outbox with no undo delay.
  Accept and Maybe then `import_ics` the invitation; Decline takes it out of the
  calendar (`calendar::remove_invited`). The answer is kept by UID in
  `invite_replies` for the banner. A cancellation, an invitation one organises
  oneself, and one with no organiser are not offered the answer.
- **Sending later** keeps the draft, not a composed message, as JSON in
  `scheduled_mail` (attachments included), with its To and subject beside it for the
  list. A UI timer checks every thirty seconds: what is due is composed then (with that
  date) and queued with no undo delay through `AvisEnvoi::programmer`. It leaves the
  table only once the outbox says it has gone; one that failed is moved five minutes
  on (`postpone_scheduled_mail`) and said, and one on its way is not queued twice
  (`programmes_en_vol`). Until 4.5.3 it was taken out when queued, and a send that
  then failed (a laptop waking before its network) lost it. The times offered are computed by `later::options` from the local
  clock. *Scheduled* in the folder column lists what waits; *Edit* takes a draft out and
  back into the composer.
- **Sorting.** `ListQuery` carries a `Sort` (date, sender, subject, size). By date
  it pages by cursor as before; the others order by `lower(last_from_name)`,
  `lower(last_subject)` or the thread's largest message, and page by `OFFSET`, which
  costs more deep in a list but a queue is not that deep. The day titles do not show
  then, since the rows no longer run by date.
- **Undo in the calendar.** `calendar::retenir` keeps the last twenty changes (the
  event before a move or a stretch, a deleted event with its notes, a colour); Ctrl+Z
  in the calendar pops one and puts it back, a task's slot taking its task along.

**Accounts in 3.12.0.**

- **OAuth clients.** The OAuth clients live in the settings file
  (`OAuthSettings`: Google's client ID and secret, Microsoft's application ID). They
  are typed in *Settings › Sign in with Google or Microsoft* and take effect for the
  next sign-in or refresh (`services.oauth`). Google's desktop clients ask their
  secret back even with PKCE, so `iris_oauth::exchange_code` and `refresh` send
  `client_secret` when there is one. Adding an account whose provider signs in through
  the browser, with no client set but a password typed, goes the password way (an
  app password) instead of failing.
- **Aliases.** They sit in `account_aliases`. The composer's senders
  (`shell::EXPEDITEURS`) are each enabled mailbox followed by its aliases, read again
  when one is added or removed. Sending as an alias composes as the mailbox (its
  server, its signature) and then replaces `From`. A message sent later keeps its alias
  in its JSON.

The mail list's day titles (Today, Yesterday, This week, Earlier) are computed in
`iris_ui::format::day_headers` and ride on the first row of each day, not as items of
their own: the list keeps one item per conversation. They are given only when the rows
run newest first (never over search results). Each row carries how many titles stand
above it, so the right-click that goes through an open menu's veil still finds its row
by arithmetic.

---

## Measurements

Taken on an ordinary development machine, with
`cargo test -p iris-app --release --test budgets -- --ignored`:

| Measure | Budget | Observed |
|---|---|---|
| First list shown, 100,000 threads | ≤ 400 ms | **48 to 99 ms** |
| Rows held in memory, 100,000 threads | proportional to what is shown | **60** |
| List page served while scrolling | ≤ 10 ms | **0.7 to 0.8 ms** |
| Full-text search, 200,000 documents | ≤ 80 ms | **1 to 5 ms** |
| Triage action | imperceptible | **97 µs** |
| Cold open of every service | ≤ 2 s | **3.6 ms** |
| Insertion, 100,000 messages | — | **0.92 s** |

The ranges are real: from one run to the next, the first list varies by a factor of two
depending on what the operating system has cached. Publishing the best run would be more
flattering and less true.

A triage action cost **41 µs** in an earlier version. It now costs 97, and that is a
deliberate trade: every action is now announced on the bus — without which the rest of
Iris does not see the user's triage — and undoing it restores the snooze and the flags, not only
the state. A measure that never goes up is a measure that has stopped being confronted
with what the product must do.

The last row deserves its story: the first version took **192 seconds**. Attaching a
reply that arrived before its original queried `messages.in_reply_to` without an index,
which made synchronisation quadratic. A regression test now holds that property.

Memory is measured separately, on the real window (see [Rendering](#rendering)).

---

## Architecture

Five layers, plus a cross-cutting kernel. No diagonal dependency: a layer only knows the
contract of the one before it.

```
  Presentation   iris-ui (+ iris-ui-views) · iris-htmlview · iris-theme   never any I/O
  View model     iris-viewmodel                              testable without UI
  Domain         iris-workflow · iris-thread · iris-rules    pure, no I/O
                 iris-search · iris-mime
                 iris-calendar · iris-tasks · iris-growth
                 iris-notes · iris-sheets · iris-math · iris-board
                 iris-sound (generative audio: fills buffers)
  Data           iris-store (SQLite) · iris-index (Tantivy)  local truth
                 iris-blobs (zstd + LRU)
                 iris-vault (the notes' folders)
  Network        iris-sync · iris-imap · iris-smtp           tokio
                 iris-discover · iris-secrets · iris-oauth
                 iris-caldav · iris-peer (device to device)
  Cross-cutting  iris-kernel (event bus) · iris-types
  Protocol       iris-mcp (MCP: JSON-RPC lines, tools)       pure, no Iris type
  Assembly       iris-app                                    binary, wiring
                 iris-android (cdylib) + android/ (Gradle)  Android's entry point
```

`iris-app` is the composition root: the `iris` binary, the shell that wires the window to
the services, and the pieces that belong to no layer — updates, tray, single instance,
calendar and tasks wiring. The window itself starts in `gui::run` (6.3.0), which the
Windows binary and `iris-android` both call; what differs per system answers through
the `platform::Platform` trait (the desktop's code is its default; Android's is in
`iris-android`), and the clipboard and file dialogs through `presse` and `dialogue`
(`arboard` and `rfd` on a desktop, stand-ins on Android). On Android, `android_logger`
owns the `log` crate's logger (logcat) before the journal starts; `logging::install`
therefore uses `try_init`, which installs the `tracing` subscriber and leaves `log` to
logcat (`tests/divers.rs`, module `journal`). VIP, Office hours and Filer, WebAssembly
plugins until 7.0, are part of Iris (see [Sorting](#sorting-vip-office-hours-filer)).

### The four invariants

They take precedence over every other consideration, and each is held by a **structural
property**, not by discipline:

1. **Zero I/O on the display thread.** The view model lives in its own thread and only
   communicates by messages: the code that queries the database does not run where the
   frames are drawn.
2. **Nothing is loaded whole.** The list only holds a prefix, extended by cursor. Memory
   follows what is shown, never what is stored.
3. **Every local action is instant, then reconciled.** Immediate write, idempotent
   operation journal, replay to the server. No hourglass for a user's gesture.
   Since 4.5.3 (`journal.rs`, `replay.rs`):
   - the same intention queued twice in a row is one operation, but one that comes
     back after another (read, unread, read) is a new step. The key was kept for
     ever once acknowledged, and the third gesture never reached the server;
     acknowledged operations are purged after a week (`run_maintenance`);
   - each account replays its own queue (`pending_ops_for`). The hundred oldest of
     every account, filtered afterwards, let a removed or failing account hold back
     all the others; removing an account empties its journal;
   - a dropped connection, and the `NO` answers RFC 5530 calls passing (`INUSE`,
     `UNAVAILABLE`, `THROTTLED`, `LIMIT`), are network errors and retried
     (`protocol_error` in `iris-imap/src/client.rs`). Every IMAP failure was a
     protocol error, and replay dropped the action for good;
   - an operation whose folder can no longer be selected (deleted or renamed
     elsewhere) is dropped, not retried at every pass ahead of everything else;
   - deleting a folder (`DeleteFolder { rescue }`) moves everything the **server**
     holds in it to the inbox, checks it is empty, and only then deletes it. Moving
     what the local copy knew destroyed the rest.
4. **Events are batched.** Coalescing in 16 ms windows, and a batch touching more than
   256 threads degrades into a full refresh — the cost on the interface side stays
   bounded however intense the synchronisation. Since 4.5.1 the view model also takes
   every request waiting when it wakes, folds neighbouring diffs into one
   (`ViewDiff::merge`, `fold_diffs` in `controller.rs`; never past a request of the
   user's) and answers the lot with one snapshot. Handled one by one, a Gmail
   mailbox's first sync (twenty thousand messages, a diff every window, each a reload
   and the counts) kept it busy for minutes, with a click queued behind the diffs.
5. **No server holds back another.** Since 3.9.1 the accounts due (`tick`) and *Sync
   all* run side by side, `concurrency` at a time (4), with the IMAP pool still capping
   connections per host. Reaching a server and signing in must take less than
   `connect_timeout` (30 s), and an account's whole pass less than `account_timeout`
   (10 min). A pass brings at most 5,000 messages per folder and keeps them, so
   giving up loses only time. Dropping the pass drops its connection and frees its
   place in the pool. The failure is recorded like any other (the red ! on the
   account), and the account is tried again at its next turn. Before, the accounts went
   one after the other with no time limit, and a server that took the connection and
   then said nothing stopped every account after it and every later pass.
   Since 3.14.0 the TCP connection tries a server's IPv4 addresses first, then its IPv6
   ones, 8 s each: on a network whose IPv6 goes nowhere, Gmail's IPv6 addresses each
   held the whole attempt for Windows' twenty seconds and used up `connect_timeout`.
   Since 4.4.1 the sign-in reads the server's greeting first (`sign_in` in
   `iris-imap/src/client.rs`): `async_imap::Client::new` leaves it unread, `LOGIN`
   skips it, but `AUTHENTICATE XOAUTH2` took it for the end of the exchange and never
   answered Gmail's `+`, so every Google account timed out at sign-in. A refused token's
   reason is answered with an empty line, as SASL wants. Failed passes are written to
   the log once per new reason (`note_failure`).

   Deletions made elsewhere are looked for on any pass where a folder's count gives
   them away — fewer messages on the server than in the local copy once the new ones
   are in — and not only on the periodic scan (`deletion_scan_every`, one cycle in
   ten), which is now the backstop. Folders whose server keeps no `MODSEQ` see their
   deletions too; they were skipped before.

### Known departures

Stated here so they are decided rather than discovered:

- **Calendar, tasks (goals and habits included) and Home read SQLite on the display thread.** Their state lives on
  the UI thread and their queries are small and bounded (a visible period, a list, a
  handful of counts), but they break invariant 1 in letter. Moving them behind the view
  model is the fix if a large calendar ever shows up in a frame time.
- **The mouse's back and forward buttons are read from winit**, through Slint's
  `unstable-winit-030` accessor: inside the interface, whatever row or button is under
  the pointer takes the press first. The accessor is tied to Slint's minor version.
  The same hook closes a notes menu on a right press before Slint sees it (so the
  press reaches the row beneath and opens its own menu), and types the accent a dead
  key and Space make (`` ` ``, `^`): Slint reads the Space key as a space, the
  composed text unread (7.8.0).
- `iris-ui` and `iris-workflow` depend on `iris-store` directly.
- **A subscription's edits stay on their device** (`subscription_edits` does not
  travel), while its events do: a paired device shows the link's version again after
  its own refresh, and a deletion made here can come back from it until the next one
  here (7.10.0).
- **Office hours are in UTC**, as they were as a plugin: the settings say so. Following
  the machine's zone (as the calendar does) would shift the hours migrated from 6.x.
- **Filer sees an attachment's name only once the body is fetched**: the attachments are
  recorded with the body, and new mail is sorted at header time.
- **An attachment is read from the message as received**, never stored apart. The body
  cache is bounded, so opening or saving one first asks `fetch_body` (from the cache, or
  downloaded again within 25 s) on the runtime, then writes the file on the window's
  thread (7.19.0).
- **Migration 29 keeps `areas`** as a bare table of ids, because the `area_id` columns
  still reference it; dropping the columns would mean rebuilding three synced tables and
  their triggers.
- **Notes read and write their files on the display thread.** A note is read when
  opened and written after typing stops, in milliseconds; but search, backlinks, the
  graph and Home's widget read every note of the space there too. A space of a few
  thousand notes would want an index built on a worker, as the spec planned.
- **Notes look for changes by polling** (`Space::fingerprint` every two seconds while
  Notes shows) rather than with file-system notifications.
- **A whiteboard is drawn whole and changed on the display thread**: every item is in
  the canvas's model whatever the view, and a drag rebuilds the items' data (only the
  rows that changed reach Slint). Boards of a few hundred items are what it is made
  for; thousands would want the view culled as the charts' canvas does.
- **Reading mode draws the blocks** with `StyledText`, not the whole note through
  Blitz as the spec planned: highlight is coloured text, and inline maths is Unicode.
  Pages for keeping and printing are real HTML, opened in the browser.

---

## Interface

Five workspaces share one window, switched with `Ctrl`+`0` to `Ctrl`+`4` or from the
switcher at the top of each place's side column: **Home**, **Mail**, **Calendar**,
**Tasks** (4.0.0, after Apple's own apps; the rail and title strip of 3.x are gone;
goals and habits since 6.1.0) and **Notes** (4.15.0, workspace 4). **Growth** (5.0.0,
workspace 5) was removed in 6.1.0.
The window chrome lives in `shell/chrome.slint`:

- `SidebarFrame` is a place's side column: `SidebarHead` (the window's lights on a Mac
  setting, else the Iris badge, the "Trio" mark of `assets/iris.ico` drawn in paths;
  back and forward; the five-place switcher), the
  place's own rows. Its foot, `SidebarFoot` (settings, the palette), is drawn by the
  status bar in its stretch under the column (`side`), on the window's bottom edge.
  With `compact` (the mail's accounts column folded to 64 px, 6.0.0) the head stacks
  the mark, back and forward, and the places in one column, and a stretch under the
  rows keeps the column as tall as the window: without one, the folded column had a
  maximum height and the row of columns cut the window to it.
- The mail's folder column hides the subfolders of a folded folder
  (`folders::visible`); the folded paths are the setting `folded_folders`.
- The mail's Accounts and Folders sections fold by their titles (`SectionFold` in
  `lists/nav.slint`, or `SectionRow { foldable }`), remembered in the setting
  `mail_folded_sections`. Folded, a section keeps only its chosen row: the lists cannot
  be searched from Slint, so unseen, sizeless rows of the model report it (`trouve`),
  and a stretch takes the list's place so the column keeps no maximum height.
- `WindowToolbar` is the 52 px bar over a place's content: it moves the window
  (double click maximises), holds the place's actions, and ends on Windows' three
  buttons unless the Mac's lights are chosen (*Settings › Window buttons*,
  `mac_window_buttons`, by system by default). With no side column (a conversation
  read full screen) it takes the lights at its left end.
- Settings (4.3.0) is a page over the place's content, beside its side column
  (`cote`, the same width the status bar's foot uses), closed by Done, `Escape` or a
  change of place. The accent colour is a setting (`accent`, a place in
  `shell::ACCENTS`) laid over the theme's tokens by `appliquer_accent` after each
  `appliquer_apparence`; the theme's own blue is the first.
- The window is frameless; on Windows 11 its corners are rounded by the system
  (`DwmSetWindowAttribute`, corner preference *round*, set in `main.rs` once the
  window exists), which also gives it its shadow and keeps it square when maximised.
  "Once the window exists" is awaited (`WinitWindowAccessor::winit_window`, 4.7.2):
  before the event loop runs, `show` creates no system window, and a preference set
  then left a window opened maximised square once restored.
- The parts talk to the window through the `Chrome` global. Slint does not let a
  `.slint` component handle a global's callback, so a button calls `Chrome.ask(what,
  arg)`, which bumps a request counter; `app.slint` aliases that counter and acts in a
  `changed` handler. Dragging the window goes the same way (`drag-start-id`,
  `drag-id`).

`app.slint` holds a `workspace` property (3 is Home), aliased to `Chrome.workspace`, and
renders the matching view over the mail; `workspace.rs` fans the change out to every
Rust follower, because Slint keeps only one handler per callback. The status bar stays
at the bottom.

### Components in layers (2.0.0)

Since 7.0.0 the code Slint generates from those files is compiled by a crate of its own,
`iris-ui-views` (its `build.rs` reads `crates/iris-ui/ui`), and `iris-ui` re-exports it
(`pub use iris_ui_views::*`): the generated code is the heaviest thing the workspace
compiles, and inside `iris-ui` a test build compiled it twice (the library and its unit
tests), which ran the CI runner out of memory.

The generated code's size comes mostly from copies: Slint inlines a component into each
place it is used when its root has an animated built-in property, an `opacity`,
`visible`, a drop shadow or a `%` size (`i-slint-compiler` `passes/inlining.rs`), and
each copy brings its own tooltip popup. Since 7.0.0 `Icon`, `IconButton`, `Button`,
`MenuEntry` and `Pill` draw their plate in a child, so each exists once (about 530
places used to hold a copy); so do `BlockButton`, `ComboBox`, `Link` and `NavItem`.
Each `if` is a sub-tree of its own in the generated code, too: a small decorative
element placed by `x`/`y` (a dot, a hairline, a sheet's handle) shows by `visible`
instead (42 of them in 7.0.0). An element in a layout keeps its `if`, since an
invisible one still takes its room there, and so does any text, which the interface
tests find even when hidden.

The interface files sit in layer folders under `crates/iris-ui/ui/`, imported through the
`@iris` library path (`build.rs` maps it to that folder), so a file's imports read the
same wherever it lives. A layer only imports the ones above it in this list:

| Folder | Holds |
|---|---|
| `theme/` | `Tokens` (colours, sizes, radii, fonts), `Type` (the named text styles and tones) |
| `base/` | icons, surfaces (`Glass`, `Floating`, `Backdrop`, flat since 3.0.0), spinner, and the atoms: `Label`, `Dot`, `Kbd`, `Hairline`, `Avatar` |
| `controls/` | `Button` (primary, secondary, ghost, danger; two sizes; its key), `Link`, `Segmented`, `QueueTabs`, `Pill`, `Check`, `Toggle`, `PriorityTag`, the text fields, and `pickers.slint`: `CheckBox`, `ComboBox` (a pop-up button) and `SpinBox` with the standard widgets' API, so no screen uses the style's Fluent ones (4.0.0) |
| `lists/` | `NavItem`, `SectionTitle`, `SectionFold` and `SectionRow` (the side columns, one title row for all, foldable), `SectionHeader`, `ListRow`, `TimeRow`, `NowLine`, `PropertyRow` |
| `layout/` | `Rail`, `PageHeader`, `Plate`, `DetailPanel`, `Toolbar`, `EmptyState`, `Modal` + `ModalFooter`, `Popover`, menus |
| `shell/` | the window chrome (`Chrome`, `SidebarFrame`, `WindowToolbar`), toast |
| `screens/` | one file per screen, and its panels |

`types.slint` (the data crossing from Rust) and `app.slint` (the window) stay at the root.
`crates/iris-ui/tests/architecture.rs` holds the rules: a layer imports only the ones
before it, screens write no colour of their own (black shadows aside), and no field is
the style's `LineEdit` or `TextEdit`.
Every window over the others is a `Modal`: one veil, one card, one close button, one
`Escape`. A card beside what it is about (an event in the week) is a `Popover`. Each
control draws its hover and pressed states once; screens do not. Icons are stroked with
round caps and joins.

The screens were redrawn in 2.0.0 from HTML mockups kept outside the repository, each
port captured with its `apercu_*` example and compared with its mockup side by side.

**Home** (`home.rs`, `screens/home.slint`, 1.0.0, redrawn in 1.1.0, 2.0.0, 3.0.0 and
4.0.0) is read from the base when it shows, after each sync and each minute while it
stays. It holds the date, a greeting with the first name from the settings, a sentence
built from the To do count, the tasks due (and late) and the events left, then widgets
(4.0.0): **Up next**, the one thing coming, the event under way or next, or the next
task with an hour, whichever starts first (`home::day`, `upcoming`; what is late is not
"next"), and the two events after it; a **Goal**, the first not reached
(`goals::for_home`); **Today**, the first four tasks due or late; **To answer**, the
first three conversations of To do (`list_threads`, initials on the sender's tint), how
many there are in all, read or not (unlike the mail's badges, which count the unread),
and how many are in Waiting; with nothing more today, Up next takes tomorrow's first
event; **This week**, the tasks done a bar a day (`tasks::week`) and
the inbox zero streak. Its side column lists the places with their counts and the
mailboxes. It opens first unless `home_at_startup` is off.

The cockpit of 7.5.0 (every place's plate on one screen, without the side column) was
taken back in 7.7.0: users preferred this layout.

**Goals** (3.3.0, `iris-store::goals`, `iris-tasks::goals`, `iris-app::goals`). A goal is
counted (`goal_entries`, logged by hand with *Log one*) or made of milestones
(`goal_milestones`, ticked in order), due on a day. Its pace is the straight line from
the day it was set to its day: on track within half a step of it, behind beyond,
`pace()` saying by how many and at what rate per week. Rust draws the shapes as path
commands (the ring of the side column on a 16-unit grid, the pace chart on 520 × 120),
so Slint only strokes them. Tasks point to a goal (`tasks.goal_id`, set to NULL when the
goal goes); adding on a goal's page adds a step toward it. *Make time for it* writes one
weekly event (`FREQ=WEEKLY;BYDAY=…;UNTIL=` the goal's day) in the first local calendar.
Today lists up to three goals behind or due within the week. The Tasks view key is
`goal:<id>` or `goals`, so Back returns to them. Nothing is counted automatically.
Since 3.7.0 a goal is changed where it stands. A click on its title swaps the text for
a field, which is focused with the old title selected. The field sits in a `FocusScope`
that takes `Escape`, and closing it hands the keys back (`goal-rename-closed`). The
pencil opens the new-goal window with `editing` set: its fields are filled from the
goal, and `goals::creer(…, Some(id))` rewrites the goal with `update_goal`. The kind and
colour stay, because the log or the milestones belong to it.

**Repeating tasks and the week** (3.7.0). `tasks.repeat` (migration 15) holds `daily`,
`weekdays`, `weekly`, `monthly` or `yearly`. `tasks::toggle_done` is the only way a
task is ticked, from Tasks, Home and an event's panel alike. Ticking a repeating task
inserts its next one on `iris_tasks::repeat::next_day`: one step from its due day,
stepped again until after today, with a month from the 31st landing on the month's
last day. It does not insert when an open task with the same title, list, rule and day
already exists, so untick and tick again makes no second copy. `Vue::Week` (key `week`)
is a view without tasks of its own. It lays out its own sections (late, put off, next
week, done since Monday) and fills the nudges with up to three goals not yet reached.

**When to do a task** (3.4.0). `tasks.estimate` is its length in minutes
(`iris_tasks::goals::parse_duration` reads `45m`, `1h20`). *Find a slot* gathers the
day's timed events (`calendar::upcoming`) and timed tasks, and `iris_tasks::slots::
free_slots` offers the starts where the length fits between 8:00 and 20:00, from now
on. The slot chosen is an event in the first local calendar with the fixed UID
`task-<id>@iris` (so booking again moves it), tied to the task through
`event_uid`/`event_start = 0` so the event lists it; *Remove* deletes it and keeps the
task's hour. *Later* (`Later::day`) sets the day and counts `tasks.postponed`; at three
the details ask whether to split, book or drop the task; a booked slot goes with the
old day.

**Tasks** (the list redrawn in 3.4.1 after the web edition, then in 4.0.0 after
Reminders: a large title in the list's colour, rows as a ledger) puts in the header the
day's progress; it travels as one `TaskOverviewData`. Since 4.1.0 neither the day's
events nor the week's bars show there: Home has them (`tasks::week` counts the tasks
done from `done_at`). The add line parses what is typed at each keystroke
(`iris_tasks::parse`) and shows what it understood as tokens before `Enter`.

**Calendar** opens an event clicked in the grid in a `Popover` beside it: the grid
reports where the event is (`event-anchored`) before it opens it. Opened from Home or a
task, the same card comes up in the middle; the anchor is forgotten when the card closes.
Since 3.2.0 (redrawn after the web edition, the hour 48 px high) a click on a free slot
of the week opens a draft there: a bare field, focused at once, inside a `FocusScope`
that takes `Escape`; `Enter` sends `calendar-quick-event(day, minute, title)` and
`calendar::evenement_rapide` inserts an hour-long event in the first local calendar.
The draft lives in the grid, not in `modal-open`: while it has the focus the keys are
the field's, and closing it hands them back (`draft-closed`). Events are their
calendar's colour at 16 % with a 45 % outline, past ones at 55 % opacity
(`TimedEventData.past`); the small month tints the days shown (`MonthCellData.in-week`).
The column's *Still today* was removed in 3.8.1: the week in front of it already says
it.

A right-click on an event (3.9.0), in the week, the month or the all-day row, sends
`calendar-event-menu(key, x, y)`. Rust makes it the chosen event, as a click does
(`calendar::choisir` fills the card's data without opening it), and opens
`EventContextMenu`. *Edit* and *Delete* then go through the card's own `event-edit` and
`event-delete`, and *Open* opens the card beside the pointer. The colour is
`event_colors (calendar_id, uid, color)` (migration 16): kept beside the events, as the
notes are, because a subscription's events are replaced at each refresh.
`calendar::teinte` prefers it to the calendar's colour everywhere an event is drawn:
the grid, the month, Home's and Tasks' day lines (`upcoming`), the card.

The mail's columns are hidden (`visible: workspace == 0`) while another workspace is
shown. The calendar, the tasks and Home are laid over them, and Slint passes a click on
a part without a `TouchArea` to what lies under it; the software renderer also painted
bits of the mail through them in the regions it redrew. Inside the week's scrolled
grid, `absolute-position` is not to be trusted: what needs a place on screen (the
event card's anchor, a task dropped on the week) counts it from the `ScrollView`'s own
position plus its `content-x`/`content-y`.

Since 3.6.0 an event can be dragged. `TimedEventData.movable` is true for a local
calendar's event that neither repeats nor is an exception to a repeat. A press becomes a
drag past four pixels, measured in window coordinates (they stay put while the grid
moves). The event stays in place, faded, and a copy drawn after every other event
(Slint's `z` takes only literals) shows where it would land, by quarter hours. On release
the grid sends `calendar-event-moved(key, days, minutes)` or
`calendar-event-resized(key, minutes)`, and the click the release makes is swallowed.
`calendar::deplacer` shifts the event on the local clock, so summer time does not move
its hour, and keeps at least a quarter hour. When the event is a task's slot
(`task-{id}@iris`), `tasks::slot_moved` gives the task the new day and hour. The side
column's *To plan* list (`tasks::to_plan`, `PlanTaskData`) holds today's and late tasks
with no hour, six at most. A task is carried from there as the task list carries tasks:
a ghost under the pointer and a `drop` counter that the grid watches. The grid answers
with the day and quarter under the pointer, and `tasks::book` reserves the slot as
*Find a slot* does.

**Back and forward** (`nav.rs`, 1.0.0). A place is the workspace plus what each one last
showed: the mailbox or tag, folder and tab of the mail, the tasks' view, the calendar's
view. The interface reports every choice (`navigated(kind, value)`), and each new place
is a step; Back and Forward replay a place through the window's own callbacks, with the
recording off. The mouse's buttons, two arrows at the top of the side column, `Alt`+`←` and
`Alt`+`→`, 100 steps kept.

Mail is three columns (236, 380 and the rest, redrawn in 3.1.0 after the web design):
accounts with the folders under them (one column since 2.0.0, with an outlined **New
message** at its top and, at its foot, when the mail last synced), the work queue, and
the conversation with its toolbar and a Reply button (the built-in reply box was
replaced by the composer in 6.0.0). Above the list sit the search
box, the queues as pills (`QueueTabs`) and the filter chips, over a hairline. Rows run
edge to edge with a hairline under each, two lines (56 px at normal density, 45
compact, 73 comfortable with the excerpt on a third line); the chosen one takes the
accent's soft ground. Each sender gets a round mark with their initials and a stable
tint, the mailbox a dot, unread mail an accent dot in the margin. On hover a row shows
Done, Snooze and Archive; they have no touch area of their own — the row's reads where
it was hit (`action-at`), as it does for the tick box — and they go through the same
`menu-*` callbacks as the right-click menu. The accounts group under their tags by
default: a tag's title (its colour, the To do of its mailboxes) folds its accounts (the
folded tags are a setting) and a click on it filters the queue to its mailboxes, through
the same `FilterAccounts` request as one mailbox. Tags keep the order they are dragged
into.

Bulk actions run on the view-model's thread (7.5.0): *Mark all as read* on a mailbox
or a tag's title (`Request::MarkAccountsRead`, every folder through
`folders::mark_read_accounts`) or a folder (`MarkFolderRead`, before on the window's
thread), and *Send all to* (`SendAccountsTo`): `Store::queue_threads` takes the
mailboxes' threads in the other queues — never out of Done — and
`Workflow::set_state_many` moves them as one undo, the state keywords journalled per
folder rather than per thread. Flags go to the server 200 UIDs per command. The
snapshot's `notice` says what was done, and the folder and mailbox counts are read
again with it. A tag's title opens the account menu with `account-menu-tag` set, its
per-mailbox entries hidden.

The conversation runs up to 900 px wide, centred beyond: the subject, the mailbox it
came to, then each message on a framed card (face, name, address, date; the body under
the name; the attachments of the message read as file cards, as many to a row as fit).
The toolbar's Snooze and More open `ReaderMenu` (`reader-menu` in `app.slint`, part of
`modal-open`); snoozing "weekend" means Saturday 8:00 (`heures_de_report`). Read full
screen (`reading-focus`) folds the accounts and the list to nothing without destroying
them, so the list keeps its scroll; `Escape` brings them back.

The three side columns share `lists/nav.slint`: one selection (the active surface and a
bold label, as on the web; the pill inside the edge went in 3.1.0), one hover, one
section title in sentence case. The sizes are the `Nav` global's (the side columns'
"clear labels"): rows 32 px with a 14 px label, a 17 px icon and a 12.5 px
count (46 px and 15.5 px on a phone); a section's title row (`SectionRow`) 36 px, its
title 13 px / 600 in the secondary ink, its buttons 26 px (icons 16, "+" 17), and a
12 px fold chevron before the title (`SectionFold`). A title that does not fold keeps
the chevron's room where its column has some that do (`chevron-room`). The mail's
Folders title is a `SectionRow` like every other. Panels docked to the
window's edge are square, with a hairline between them; only floating cards are rounded.

### One interface at every width (6.3.0)

The same screens run on a PC and a phone (spec: `superpowers/specs/2026-10-26-iris-android-design.md`).
`ui/theme/layout.slint` holds the global `Layout`: the window's size (fed by `AppWindow`
on every change), its `width-class` — compact below 600 px, medium below 840, expanded
from 840 — and, from the platform, `touch-input`, the safe-area insets and the user's
`text-scale`. Width chooses the layout, input the sizes:

- `Type.size` reads a desktop or a touch table, times the text scale; `appliquer_apparence`
  scales the theme's three size tokens the same way (`shell::echelle_du_texte`). Buttons,
  nav items, rows and menu entries are at least `Layout.target` (48 px on touch).
- `Modal` has a `kind`: a `form` fills a compact window as a page, a `question` rises as
  a sheet (handle, pulled down 80 px to close). `Popover` and `MenuSurface` become
  sheets too, unless `anchored-in-compact` (the reader's ⋯ menu).
- The places: `shell/tabbar.slint` at the foot in compact, `shell/navrail.slint` at the
  left in medium; the side column's switcher only in expanded. `AppWindow.pied` and
  `rail` give every place its room.
- One column in compact: the mail's list fills the window and a conversation opens as
  the page `thread` (`AppWindow.page`, `Place.page` in `nav.rs`, so Back pops it); the
  list's title opens the accounts and folders as a page (`mailboxes-open`), *Lists*
  the tasks' column (`tasks-column-open`), *Notes* the notes' tree (`tree-open`). The
  calendar gains the Agenda (mode 4) and 3 days (mode 3) and opens on the Agenda.
- Touch: `lists/swipe.slint` (`SwipeRow`, on Slint's `SwipeGestureHandler`: Done right,
  Snooze left on a conversation), a 500 ms long press on `ListRow` and `NavItem` opens
  their menu, and hover-only buttons show on touch.
- `nav::system_back` is Android's Back: what is open closes first (by Escape), then the
  history goes back. `examples/apercu_mobile.rs` captures every place at 412 × 892.
- `tests/largeur.rs` drives the window at 390, 700 and 1280 pixels wide.
- Pages on a phone (6.4.0): the task and habit panels take the window's width while the
  list beside them is hidden (`visible` and a zero `max-width`, never an `if`, which
  would remove the panel nested beside the list); a goal uses its narrow, one-column
  form below 840 pixels. Settings in compact shows its groups as `GroupLink` rows and
  one group at a time (`SettingsPanel.group`, `AppWindow.settings-group`; Escape goes
  back to the list before it closes). `screens/welcome.slint` is shown when `gui::run`
  finds no account (`first-run`, in `modal-open`). `controls/formatbar.slint` sends
  a note the names of its shortcuts (`ctrl+b`…) through `note-canvas-key`, on touch
  screens only.
- Ported to the Android mockups (6.5.0, `..\Iris-design\android\`): a page `Modal` on a
  phone has a back arrow and a large title, and a `fit` form keeps its own height from
  the top; the mail list's bar keeps its icons while `PhoneMailHeader` holds the large
  title (which opens the mailboxes), the counts and `QueueSegments`; a row leads with
  the sender's `Avatar` in the touch sizes; `Fab` floats New message. `BlockButton` is
  a page's full-width button (welcome, Add an account).
- The system's bars and keyboard (6.6.0). `AppWindow` copies the window's own
  `safe-area-insets` into `Layout.inset-top` / `inset-bottom` on every change
  (`take-safe-area`): a phone that ignores the theme's request to keep its bars outside
  the window (Android 16 on HyperOS did) has every place start below the status bar.
  `clavier` is what `virtual-keyboard-position` covers; while it is up the tabs are
  removed and the places end above it, so the field typed in rises over it.
- Back from anywhere (6.6.0): a `FocusScope` that never takes the focus wraps the
  window's content and catches `Key.Back` with `capture-key-pressed`, before the field
  that has the keyboard: a key that only reached the focused field never got to
  `system-back` from New message or the reader. `system_back` closes windows (by
  Escape), then `close-layer` (a search, a task's or a habit's page, the tasks'
  column), then goes back in the history. A page closed (`navigated("page", "")`) is a
  step back, not a new step (`History::choose`). Tapping the current tab runs
  `place-root`: the mail's list, the calendar on today, the tasks with nothing open.
- The mail's second pass (6.7.0). `MenuSurface` in compact is the mockups' sheet: the
  full width, a plate rounded at the top over `Tokens.scrim` (drawn by the surface
  itself, taps going through to the owner's veil), a handle that calls `dismissed`
  past 60 px; `MenuEntry`, `MenuHeader` and `MenuSeparator` take the sheet's sizes in
  compact. The reader's ⋯ is no longer anchored: on a phone it carries the bar's
  actions too. `ThreadRow` under touch has no hover (no hover buttons, so a swipe is
  never cut by them), no `DragArea` (a press-and-move is the swipe), and a 500 ms
  `long-press` Timer that opens the row's menu; the chosen row is the accent at 9 %
  (the PC too). A swipe sets `toast` with `toast-undo: "mail"`, and the notice's Undo
  calls the mail's Undo (see *Motion and the notice*, 7.4.0). `MailToolbar.hidden` on a phone's list: the search sits in
  `PhoneMailHeader`. `Nav` in compact selects with `surface-active` and no hover.
  Tasks in compact: the overview page has a 32 px title and 78 px tiles, the page's
  head and rows the narrow screen's margins; a task or a note is carried by the mouse
  only (under a finger the drag scrolls).
  6.7.1: Notes in compact has the space as a 32 px title and `Fab`s (New note over the
  tree, Edit over a note read); Settings' tiles, rows and titles take the touch sizes
  and the list closes by a back arrow; a `question` `Modal` as a sheet has a 19 px
  title and no cross.
- 6.8.0, the mail and first run against the mockups. `partout.rs` searches the mail
  index, the tasks, the events (half a year back, a year ahead) and the notes of the
  space shown (`notes::search_words`), five of each, and cuts each title around the
  word found; `screens/search.slint` (`EverywherePage`, `everywhere-open`) is Home's
  magnifier in compact, its hits opened through Home's own callbacks. The Mailboxes
  sheet in compact is a second `Sidebar` on a plate over the list (`feuille-boites`);
  `Nav` rows are 46 px there. `ThreadListView.menu-row` heads the long-press sheet;
  `PhoneSelectionBar` replaces the large title while conversations are ticked. The
  composer in compact has its bar at the top (close, attach, later, Send); To's
  suggestions come with names, addresses and initials. `AccountFoundPage` follows a
  successful add on a phone (`add-account-found`). Android's clipboard goes through
  `Platform::clipboard_set/get` (JNI `ClipboardManager`), which `presse` uses there.
  `iris-android` is on jni 0.22 (the one Slint's backend uses): every call goes
  through `avec_activite`, which attaches the thread with a closure, hands it the
  activity, and returns a Java exception as an error; names and signatures are
  `jni_str!` / `jni_sig!`.
- The places' phone screens (6.8.0): `screens/calendar-phone.slint` (bar, `WeekStrip`,
  `PhoneAgenda`, `ToPlanBand`, `PhoneMonth`, `CalendarsSheet`), filled by
  `calendar::telephone()` into `calendar-phone`; the event sheet and New event page in
  `calendar-panels.slint`. Settings in compact (`settings.slint`, `root.large` keeps the
  PC page): the list with values (`settings-accounts`, `backup-when`, `version-number`),
  an account's page (`account-page`, `settings-account`), windows opened from a page go
  over it. Notes in compact: the tree as a page with pinned and counts
  (`notes-summary`), the writing and reading bars, `NotesPhoneSheet` (`notes-sheet`:
  the "/" blocks, the outline, open notes), the spreadsheet's phone bars, the graph's
  card, the revise page.
  Tasks, habits and goals in compact: `screens/tasks-phone.slint` (bars, titles, cards,
  rows, sheet options), the overview as its own page, task rows swiped (tick, Later),
  the add line as a dock, the task's page on cards, `LaterMenu` and `SlotPicker` as
  sheets (another day's slots through `task-slot-day-chosen`), `TasksMenu`; habits with
  day discs, the habit and goal pages, New habit as a page.
- The calendar in compact (6.6.0): the period as a 26 px title with its arrows and
  Today, the views as `QueueSegments` under it, New event as a `Fab`; the PC's one bar
  lost its title and arrows off a phone's screen.
- Quoted text and list items lay their words in a column set in from the bars or the
  bullet, never in a row beside them: a row measured the wrapped text as one line, and
  on a phone the lines ran over the next block.
- A panic writes `cache/logs/last-panic.txt` (message, file and line, version) beside
  the journal; the next start shows it once as a toast (`logging::take_last_panic`),
  because Android's crash dialog gives no place.

### Motion and the notice (7.4.0)

- `Motion` (`ui/theme/motion.slint`) is the vocabulary: durations `tap` 120 ms,
  `state` 200, `travel` 340, `draw` 900, `close` 140, and the curves `soft`
  (`cubic-bezier(.2,.8,.2,1)`) and `spring` (`cubic-bezier(.34,1.56,.64,1)`). Every
  duration multiplies `Motion.scale`. `Tokens.instant/quick/moderate` are the theme's
  base durations (`*-base`, set by `bridge::apply_theme`) times that scale too.
- Reduce effects: `Settings.reduce_effects` (default off, written by `system_changed`)
  or the system's own setting (`platform::system_reduces_motion`: Windows'
  `SPI_GETCLIENTAREAANIMATION`, Android's `animator_duration_scale` through
  `IrisActivity.reducesMotion`) gives `Motion.scale` 0 (`shell::appliquer_mouvement` sets `MotionScale`, the one global
  Rust sees: `Motion`'s `easing` curves cannot be public API, 7.13.0):
  every duration becomes 0 ms at once. `Settings::motion_scale` is tested. Only the
  spinner (work under way) still loops.
- A single sliding plate: the tab bar and the rail (fixed slots, an animated `x`/`y`
  under the tabs, so taps still reach them). `QueueTabs` already slides. Since 7.4.1
  the mail's folders (`FolderTree`: the chosen row writes its `y` in the list's content
  from `init`/`changed selected`/`changed y`, the plate under the `ListView` adds
  `viewport-y`) and `Segmented` (the chosen segment writes its `x`/`width`) slide one
  plate too. Since 7.4.4 the mail list as well (`ThreadListView`: the chosen
  `ThreadEntry` reports `y + row-top` and `row-height`, the plate under the list adds
  `content-y`; on a phone the rows keep their own tint, standing on white). The
  accounts and the task lists still fade their selection: their rows sit in several
  containers. Since 7.5.0 the side column's place switcher (`SidebarHead`'s well) slides
  one plate under its `PlaceTab`s, which keep only their hover.
- No fade on arrival (7.5.0). The reader and the places faded in from opacity 0 in
  7.4.4; under the software renderer the whole window drew as a layer from nothing at
  every change of place or of message, a dark flash that Reduce effects (0 ms) hid. A
  place or a message now shows at once.
- One notice: `Toast` (`shell/toast.slint`) is always instantiated so it can leave
  softly; `toast` is the line, `toast-undo` ("mail" or "calendar") adds an Undo that
  calls `undo()` or `calendar-undo()`. The calendar pushes `Annulable::Ajoute` /
  `Modifie` / `Supprime` and sets both through `avec_annulation`. `UndoSnack` is gone.
- Not done: a sliding plate in the mail list (virtualised), windows/menus that stay
  alive to close more quickly than they open, the empty/offline illustrations.

- Haptics (7.5.0): `Platform::haptic(Haptic)` — `Tick`, `Confirm`, `Success`, `Warning` —
  does nothing on a PC; Android calls `IrisActivity.haptic(int)`, which uses
  `performHapticFeedback` on the window (the phone's touch-feedback setting governs it,
  no permission). Gestures fire them from Slint through the `Haptics` global
  (`theme/haptics.slint`, connected in `gui.rs`): a segment, a pill or a switch chosen,
  a swipe or a pull crossing its threshold tick; a thing ticked done, a swipe or a pull
  let go confirm; a `danger` button warns. Outcomes fire from Rust: Success when the
  day's last habit is ticked or the queue reaches zero after holding mail.
- Pull to refresh (7.5.0): Slint's flickable does not run past its top, so the phone's
  mail list sits in a `SwipeGestureHandler` taking only downward drags while the list is
  at its top; the list follows at half the finger's pace, past 64 px a release calls
  `sync-all`.

### Keyboard, focus and clicks

These rules come from bugs users hit, and each has a scenario in
`crates/iris-ui/tests/saisie.rs`, driven by real pointer and key events:

- **One `FocusScope` for global shortcuts, placed beneath everything.** A Slint
  `FocusScope` that does not have the focus consumes the click that gives it focus; on
  top, it swallowed the first click on every field.
- **An open window owns the keyboard.** `modal-open` in `app.slint` is the OR of every
  overlay — compose, settings, rules, palette, menus, calendar and task panels. While
  it is true, only `Escape` (and `Ctrl`+`K`) get through; when it turns false, focus goes
  back to the shortcuts.
- Home, calendar and tasks have their own keys (Home has none) and accept them, so a
  mail key like `E` never acts on a thread that is not on screen. `Ctrl`+`Z` in Tasks
  brings back the last task deleted, not a mail action.
- Text fields are `TextField` / `TextArea` from `controls/field.slint`: focus shows on
  the border, never the background, and AltGr characters are accepted. A field inside a
  frame that shows the focus itself (the task add line, the reply) is `bare`.
- **Selecting a message's words (3.14.0).** Rich-text blocks are read-only
  `TextInput`s (`SelectableText`), which select and copy on their own; the keys they
  ignore bubble to a `FocusScope` around the body, which hands the keyboard back to the
  shortcuts and sends the key again a turn later (`key-redispatch`), so `E` still acts
  after a click in the words. Bodies painted by Blitz select in the document itself:
  a press and a drag on a tile go to `TiledDocument::select_from` / `select_to` in
  document pixels (a drag past its tile goes on into the next), Blitz paints the
  highlight, and the tiles on show are painted again. `Ctrl`+`C` at the shortcuts asks
  the document for its words and puts them on the clipboard through a hidden text
  field (`copy-text`), the only way to it Slint offers. It used to be read as `C`,
  *New message*.
- **Following a message's links.** A link is followed only if it is `http://`,
  `https://` or `mailto:` (`iris_htmlview::openable_link`): a web link goes to
  `platform::open_url`, a mail address to a draft (`shell::open_mailto_draft`, the path
  `iris mailto:` takes too). In a Blitz body, a tile's `TouchArea` sends a click
  (`body-link`) and, on hover, a question (`body-link-at`, for the pointing hand);
  Rust turns the point into document pixels as for a selection, and
  `TiledDocument::link_at` hit-tests the layout and walks up to the `<a href>`. A click
  that ends a drag with words selected is a selection, not a link. In a rich-text body
  a block holding a link is drawn by a `StyledText` (`LinkedText`) from markdown built
  in `bridge.rs`, where every character the sender wrote is escaped and only the links,
  bold and italic are markup; its `link-clicked` goes up as `message-link`. Those
  blocks cannot be selected, the others stay `SelectableText`. Until then a link was
  a click on nothing in a Blitz body, and plain words in a rich-text one: links only
  appeared once *Show* sent the message to Blitz, where they still did nothing.
  `platform::open_url` and `open_path` hand the target to `ShellExecuteW` (5.1.0).
  They ran `explorer.exe <target>`, which reads its command line as its own switches,
  split at commas: a tracking link it could not parse opened the Documents folder.
- **The link menu (5.1.0).** A right-click in a Blitz tile sends `body-menu`; Rust asks
  the document for `link_at`, `link_text_at` (the `<a>`'s text content) and the
  selection, and `shell::open_link_menu` fills `LinkMenu`. In a rich-text body the
  `StyledText` accepts every press, the right button's too, so nothing beneath or
  around it sees one: a `TouchArea` wrapping it only reports, at each move, the block's
  link (`bridge.rs` sets `link` and `link-text` when a block leads to one place only)
  as `hovered-link`, and the window's own winit events (`main.rs`, beside the back and
  forward buttons) open the menu one turn of the loop after a right press. Each move
  clears `hovered-link` first, so words that went away with their message never leave
  it set.
- **Copy and Select all (6.0.0).** A right-click in a Blitz tile opens the menu
  whatever is under it (`shell::open_menu`): *Copy* (dimmed with nothing selected,
  `MenuEntry.enabled`) and *Select all* (`TiledDocument::select_all`, first text block
  to last in layout order). In a rich-text body each block is its own
  `SelectableText`; the `MessageText` global keeps the selection while the menu holds
  the keyboard, a `TouchArea` beneath the words takes the right press, and the words'
  `FocusScope` passes modifier keys on, so `Ctrl`+`C` reaches the selection. Select
  all there copies the whole message from Rust (`message_text`, blocks joined by blank
  lines).
- **Make it a task (7.7.0).** With words selected, `LinkMenu` offers *Make it a task*.
  A text body's `SelectableText` keeps in `MessageText` its whole words and where the
  selection runs (`held-text`, `held-from`, `held-to`, bytes), and `selection-to-task`
  hands them to Rust, which cuts them; empty, Rust takes the Blitz document's
  selection, then the message "Select all" chose. `tasks::task_from_words` names the
  task after the first line (120 characters at most), puts the words whole in its
  notes when longer, and links the open conversation (`thread_id`, `source`).
- **Someone in a header (7.7.0).** A right-click on the sender (the whole header, under
  the fold `TouchArea` that now sits beneath it) or on one recipient
  (`MessageData.to-people`, `PersonData` name and address from `recipients_json`) opens
  `LinkMenu` with `kind` "person": *Copy email address*, *Copy name*, *Write to them*
  (a `mailto:` draft) and *Mail from them* (the search `from:<address>`).
- **Plain-text quotes (6.0.0).** mail-parser makes an HTML body of a text-only message;
  `iris_mime::Parsed::html_is_text` says so, and the reader then builds the body from
  the text with `iris_htmlview::plain_text_to_html`: nested `<blockquote type="cite">`
  per `>` level (`quote_level`), markers removed, remote content off, drawn by the
  rich-text renderer with one rounded bar per level. The stored text is untouched.
- **The tracker banner (7.5.0).** Two session sets in `shell.rs`: `images_shown`
  (**Allow**, which loads the remote content as before) and `remote_ignored`
  (**Ignore**); either sets `MessageData.remote-dismissed`, and Ignore rewrites the
  model row in place, without rendering the body again. Nothing is remembered past the
  session, by design.
- **Compose (7.5.0).** The quoted messages are read-only `QuoteText`s placed under the
  text inside the same `TextArea` (`controls/field.slint`: `after-height`,
  `inner-width`, `@children` in its `ScrollView`); folding one is visual only, so what is
  sent is unchanged. Since 7.20.0 a reply writes its quote (`Outgoing.text_body` of
  `reply_prefill`) into the body instead, editable, and the history is left empty; Send
  cuts the body at the quote's opening line (`separer_citation`, `EnReponse.entete`):
  what is above is signed by `compose_full`, the quote as it reads goes under it. No
  opening line left, nothing is quoted.
- **Reading (7.20.0).** Plain paragraphs that follow one another are one block
  (`bridge::fusionner_paragraphes`), so a selection runs across them. A body whose blob
  cannot be read is logged and shown as its preview, never cached (`corps_prepare`
  keeps only `CorpsPret::Html`), and the conversation's signature is cleared
  (`APERCU_A_LA_PLACE`) so the next snapshot draws it again. A recipient chip's click opens a `Popover` answered by
  `compose-card-asked` from `contacts_seen` (`Store::contact`, `Contact.last_seen`, no
  migration); it is in `modal-open` and `close-top()`.
- **Attachments written to disk** get a `Zone.Identifier` stream (`ZoneId=3`), the
  mark of a download, so SmartScreen and Office's protected view treat them as from
  the internet. A part is *inline*, hidden from the attachment cards, only when the
  HTML body names its `Content-ID` in a `cid:` (5.1.0): Apple Mail sends PDFs
  `inline`, Outlook gives every part a Content-ID.
- `?` opens the list of keys (`screens/help.slint`), a modal like the others.
- **The palette (`Ctrl`+`K`)** asks Rust for its list when it opens and at each key
  (`palette-query-changed`, filtered by `commands::filter`). The callback was declared
  and wired in Rust but never called, so until 3.14.0 the palette opened empty and
  stayed so.
- Slint is 1.18 since 3.14.0 (1.17 before): its software renderer no longer panics on
  very long lines of text, and skips what opaque elements cover.

### Rendering

- **The window is drawn by the CPU.** Measured with the `mesure` example, same window,
  same newsletter: **209.7 MB** with OpenGL (femtovg), **38.5 MB** with Slint's software
  renderer, for a picture the eye cannot tell apart. Remeasured after the 3.x redesign
  (the rail, message cards, goals, the draggable calendar): **44.0 MB** with the window
  open and the newsletter shown, 9.6 MB at start, 2.0 MB in the notification area. The difference is what the graphics
  driver reserves for a GL context, and it shows in no counter of the application. A
  mail client redraws little, and the software renderer repaints only what changed.
  Since 7.0 it is the only renderer built in: the OpenGL one (femtovg), kept for that
  comparison, is no longer compiled.
- **Message bodies** are rich text by default, and go to a **full HTML engine** (Blitz)
  only when the layout demands it — newsletters in nested tables, pixel-exact layouts.
  The choice is measured, not guessed. Blitz lays the document out **once**, at the
  width actually shown and the real display scale, then paints it **on the CPU, in
  512-point tiles**, straight into the interface's buffer. Only tiles near the viewport
  are painted; those scrolling away are released. There is no GPU device of our own and
  never one image the height of the message: a 51,000-pixel newsletter costs two tiles,
  which `cargo test -p iris-app --test memoire` enforces (on the heap's peak, counted
  by that test binary's own allocator).
- **How memory is measured**: the resident size (`vitals::resident_bytes`), with the
  `mesure` example and `tests/memoire.rs`. The status bar shows instead what Task
  Manager shows beside Iris (7.19.0): the private working set
  (`PROCESS_MEMORY_COUNTERS_EX2`, the shared pages of system libraries left out) and the
  CPU as a share of the whole machine, not of one core. Until 7.0 the application also
  carried a counting global allocator, a capture of where large blocks came from, an
  address-space breakdown and start-up milestones (`memory.rs`, `IRIS_MEMREPORT`,
  `iris memory`); they had done their work and are gone.
- Past 4 MB of HTML, 20,000 tags or 400,000 pixels of height, the body falls back to rich
  text, which cannot fail.
- **Only the layout is on the display thread** (7.10.1). A body is read, decompressed,
  parsed and sanitised on the view-model's side, as its snapshot leaves
  (`prepare_bodies_ahead`), and the newest message of the rows above and below the one
  read is prepared on a short-lived `iris-corps` thread. The prepared HTML is kept for six
  messages and 4 MB at most (`corps_prets`), so Suppr's next conversation only needs
  laying out. Blitz's document holds an `Arc` of a provider that is not `Send`, so the
  layout itself cannot leave the thread that paints it.
- **Delete and a click do not wait for the view-model** (7.10.1). A delete takes its
  rows off the list and lights the row the view-model will pick (the same index, or the
  last); a click lights its row. Requests are numbered (`Controller::send_counted`) and
  every snapshot says how many it has seen (`Snapshot::served`): one made before the
  request keeps the window's rows and highlight, the first one after has the last word.
  A delete that changed nothing still answers, so a row not deleted after all comes back.
  Since 7.12.0 the next conversation is shown at once too (`montrer_sans_attendre`): read
  from the store on the window's thread, its body already prepared; a snapshot whose
  selection is not the window's leaves the reading column alone. A delete from a key or
  a button within 200 ms of the last one is a bounce (`suppr_en_double`) and dropped.
  Since 7.12.1 the body of the row under the one read (above it, for the last) is also
  laid out ahead by Blitz, 150 ms after the window settles (`preparer_le_suivant`):
  one document at most (`EN_AVANCE`), its tiles unpainted, keyed by message, remote
  content, width and scale, taken whole when shown and dropped in the tray.
- **Bulk changes of whole mailboxes run on an `iris-bulk` thread** (7.12.0). *Mark as
  read* on a mailbox or a folder and *Send all to* are thousands of writes; on the
  view-model's thread every click waited behind them. The thread answers with
  `Request::BulkDone`, which is not counted in `Snapshot::served` (the window never
  sent it), and the lists are read again then.
- **Opening a conversation marks it read** (7.12.0): `SelectThread` and `Move` call
  `Workflow::mark_opened_read`, journalled like any flag change but without an undo
  entry, so `Ctrl`+`Z` still undoes the last real action. Only the row is read again,
  so a mail opened under the *Unread* filter stays in place.
- **The list's model is changed in place** (7.12.0, `poser_lignes`). Slint's virtual
  list forgets its rows and measures them again from the top when it is given a new
  model; with day titles making rows unequal, the place it was scrolled to landed
  elsewhere after every snapshot. Rows of the same list (same scope, tab, filters,
  order, search and accounts) are removed, inserted and rewritten one by one; another
  list gets a new model, read from its top.
- **Memory is given back in the tray.** When the window closes to the notification area,
  body tiles and painter caches are dropped (the layout is kept), then the working set
  is returned to Windows. Tiles repaint on demand when the window comes back.

### Light and dark

Since 3.0.0 Iris has one look in two lights: `iris-theme` ships `light` and `dark`
(TOML files compiled in: colours, radii, type sizes, row height, durations) and nothing
else. User themes, their folder and the watcher that reloaded them are gone, and so is
the glass: surfaces are flat, a hairline where two meet, a shadow only under what floats.
The user's `appearance` is System (the default), Light or Dark. System reads Windows'
`AppsUseLightTheme` at start and every three seconds after, and switches when it
changes; applying a theme also sets the style's `Palette.color-scheme`, so its own
controls (check boxes, scroll bars) follow. The font is Segoe UI Variable, Text for
reading and Display for titles; a note's words, headings and title are Inter (7.8.0,
`Tokens.font-note`), carried in the app (`theme/fonts`, four static cuts, OFL).

Since 3.14.0 the radii are 6, 9 and 12 px (5, 7, 9 before), and what opens eases in once:
modals, popovers and menus fade and move a few pixels, the task details slide in. Each
runs on an `entree` property set in `init`, so nothing animates afterwards and the
software renderer stays idle. Tasks are cards on the window's ground in a column of at
most 840 px; their details are a floating card rather than a docked strip.

3.15.0 adds the small motions, each played once: a tick is drawn before the box says
it was ticked (`Check.animated`, 300 ms, so the list is not redrawn under it), a new
task (`fresh`) and a dropped event (`landed`) are flagged by Rust for one drawing and
animate from `init`, the queue tabs' plate slides, the star bounces, the now point
pulses. Shadows come in three heights (`shadow-card`, `shadow-float`,
`shadow-window` in the tokens). Scroll areas use `controls/scroll.slint`, a Flickable
with a thin thumb of our own; list views keep the style's.

### Inbox zero

When the *To do* queue is empty, with nothing searched or filtered and a mailbox to
empty, `apply_snapshot` counts the day (`inbox_zero_day` and `inbox_zero_streak` in the
settings, through `settings::update`) and the list shows a medal and the days in a row
instead of an empty sentence.

---

## Calendar

`iris-calendar` is pure and knows nothing of the database or the window. All times are
UTC milliseconds; time zones matter only when reading and displaying.

- `ics` reads iCalendar (RFC 5545) — a subscription, or an invitation attached to a mail.
  A malformed event is dropped without taking the others with it.
- `recur` expands recurrence rules in the event's own zone, so 10:00 stays 10:00 across a
  daylight-saving change; exceptions and modified occurrences included.
- `layout` builds the month grid and the week/day columns, where simultaneous events
  share the width.
- `link` recognises subscription links (`webcal://` becomes `https://`).

The application side (`crates/iris-app/src/calendar.rs`):

- **Subscriptions** are read at once, then every 30 minutes, with `ETag` /
  `If-Modified-Since` and a 20 MB cap. A refresh replaces the calendar's events as a
  whole. Since 7.10.0 their events can be deleted, moved and changed (nothing new goes
  into a subscription): `subscription_edits` (migration 33) keeps, by calendar, UID and
  occurrence, a deletion, or the changed fields with the times the link gave
  (`source_start`, `source_end`). `replace_calendar_events` lays them over each
  reading: a deletion holds while the link has the event; a change holds while the link
  still gives the source times, and is dropped once the link moves the event itself;
  an edit whose event left the link is purged. An event taken out to another calendar
  counts as deleted; putting a deleted one back (Undo) drops its edit. The editor
  offers a subscription's calendar only for that subscription's own event.
- **Importing an `.ics` file** (7.10.0): the toolbar's import picks a file and runs it
  through the same import as an invitation, into the first local calendar.
- **Invitations**: opening an `.ics` attachment imports it into the first local calendar,
  matched on `UID` + `RECURRENCE-ID`. Opening the organiser's update or cancellation
  modifies the existing event — that is what "kept up to date" means. There is no import
  during sync.
- **Reminders**: a 30-second timer scans the next two days and shows a Windows
  notification. A reminder more than two minutes late (the PC was asleep) is skipped.
- **Event notes** (0.6.0) live in their own table, not on the event, because a
  subscribed event is replaced at every refresh. The key is
  `(calendar, UID, occurrence start)`, so a note on Monday's meeting is not next
  Monday's. Notes follow a local event moved to another calendar and go with it when it
  is deleted; an empty note is deleted.
- **Colours** (0.6.0): an eight-colour palette, written to the existing
  `calendars.color` column.
- **Tasks of an event** (1.0.0): added from the event's panel, due when the occurrence
  starts (the day alone for an all-day event), keyed like the notes by UID and
  occurrence but **not** by calendar, so hiding, unsubscribing or deleting the calendar
  leaves them in Tasks.
- **The view** opens on the week the first time, then on the one last chosen
  (`calendar_view` in the settings).
- **Video calls** (3.14.0): a link set by hand lives in `event_links` (migration 19), by
  calendar and UID like the colours, so a subscribed event keeps it; without one,
  `visio::find` reads the first Meet, Teams, Zoom or Webex link in the event's place or
  description, where invitations put theirs. The service is told by the link's host.
  The card and Home offer *Join*, which hands the `https://` link to the system
  (`platform::open_url`, nothing else accepted).
- **Stretching live** (3.14.0): while an event is stretched, each quarter hour lays the
  week out again with its new end (`etirer_en_direct`) and changes the grid's rows in
  place, so the events it reaches share the column as it grows. A new model would
  rebuild the rows and drop the drag under the pointer. A move still draws a copy.

**Calendars kept with a server** (4.13.0, CalDAV). `iris-caldav` is the protocol and
nothing else, over `reqwest`: `starting_point` turns what was typed into an address
(known servers by the address's domain — iCloud, Fastmail, Google, mailbox.org, Posteo,
Yahoo — else the domain's `/.well-known/caldav`, then `/remote.php/dav/`, `/dav/`, `/`),
`find_home` follows the principal to the calendar home, `calendars` lists those that
take events (name, Apple colour, `getctag`, whether the privileges allow writing),
`etags` reads every event's tag (`calendar-query`), `fetch` the changed objects by
fifty (`calendar-multiget`), `put` and `delete` write with `If-Match` (`If-None-Match:
*` for a new one) and say a `412` as a conflict. Redirections are followed by hand,
keeping the method and body. Multistatus answers are read with `roxmltree`.

`iris-app/src/caldav.rs` keeps them. An account (`calendar_accounts`, migration 23) is
a server and a user name, its password in the vault under `caldav:{id}`, or, for
Gmail, the mailbox's Google sign-in (`mail_account`): the token comes from the same
`CredentialsProvider` as the mail's, and connecting asks Google once more, in the
browser, for `GOOGLE_CALENDAR_SCOPE` (`begin_with`, with `include_granted_scopes`), so
the mail's own sign-in still asks for nothing more. Its calendars are rows of
`calendars` with `account_id`, `remote_href` and `read_only`; their events carry the
object's `href`, `etag` and its text as last read (`remote_ics`). Any write of the store
to such a calendar marks the row `dirty` (insert, update, cancel), and a deletion or a
move to another calendar leaves a `calendar_tombstones` row (a changed occurrence marks
its series instead). A sync, one at a time behind a mutex, lists the calendars again
(new ones made with the server's name and colour, gone ones dropped), **sends** first —
tombstones deleted, then each dirty UID written as one object, the stored text patched
by `iris_calendar::write::patch_object` (Iris's own properties replaced, `SEQUENCE`
counted up, attendees, organiser, time zones and unknown properties kept, alarms kept
unless the reminder changed) or written anew (`write::object`) — then **reads** when the
calendar's `getctag` moved or something was sent: objects whose tag differs are fetched
and replace their rows (`store_remote_object`), those gone are removed, rows changed
here and not yet sent are left alone. A conflict keeps the server's version. Every
account is synced a quarter of an hour apart, and those with changes waiting every
minute. Calendars on this computer still come first: invitations, tasks' slots and
goals' time go to the first local calendar (`own_calendar`), else the first writable.
Removing a remote calendar disconnects its account; the server keeps everything.

## Tasks

`iris-tasks` is pure as well:

- `quick` reads a one-line entry, in English or French — `tomorrow 9am Call Marie
  #Work !!`, `vendredi 14h30 Dentiste` — into title, due date, time, list and priority. It
  is conservative on purpose: a bare number is never a date, English day abbreviations
  are not read (`mon` is also a French word), and anything not understood stays in the
  title.
- `due` says when a task is due, in words, and which section it belongs to.

The application side (`crates/iris-app/src/tasks.rs`) builds the views — **Today**,
**Upcoming**, **All tasks**, **From mail**, and the user's lists. One predicate says
whether a task belongs to a view, for the open tasks and the completed ones alike, so a
task checked from Today stays there struck through until the completed are cleared.
Clearing archives them (`tasks.archived_at`, migration 32, travelling like the rest of
the row): `shown_done_tasks` leaves them out, while `done_tasks`, which the statistics
read, keeps them (7.10.0). The **Archive** (7.14.0) shows them: a modal
(`screens/archive.slint`, `TaskArchivePanel`, in `modal-open` and `close-top`), opened
from the archive icon of the Tasks toolbar, the *Archive* link of the goals' page or a
phone's ⋯, with a Tasks / Goals switch. Its tasks are `Store::archived_tasks` under the
local day they were done, newest first (`lignes_archivees`); *Restore* clears
`archived_at` (`unarchive_task`: back in its list, still done), the bin deletes for
good after a question (`TaskArchiveDeletePanel`). Unticking a task clears its
`archived_at` too (`set_task_done`). A modal rather than a view: nothing to go back to,
so `navigated` and `Place::after` stay as they were. A
task made from a conversation keeps the thread's identifier *and* a "Sender: Subject"
line, so it outlives the thread; there is at most one task per thread. Reminders use the
same 30-second timer pattern as the calendar, with the due-reminder state stored in the
database so a reminder fires once.

A delete keeps the task and its subtasks in memory; `Ctrl`+`Z` puts them back under
their own identifiers (`Store::restore_tasks`), unless their list has gone since.

Since 3.15.0 a list's order within a day is the hour first (timed tasks by time), then
the order given by hand: a task dropped on another goes above or below it (and takes
its day), and that day's tasks without an hour are renumbered as shown
(`Store::set_task_positions`). Priority no longer reorders; its tag says it.

After a quick add (3.14.0) the new task's length is asked in a bubble over the add bar
that takes nothing from the keyboard: while it shows, `Enter` sends the field to
`task-add-answered`, where nothing skips, a length (`goals::parse_duration`) is kept,
and anything else is the next task. `Later` has *Tonight* (today, 23:59).

**Plan my day** (4.13.0). Today's open tasks with no hour, late ones included
(`a_planifier`: the late first, then by priority, as *To plan* in the calendar lists
them), are laid one after another into today's free time from now: what the day holds
is read once (`occupe_le`: timed events and tasks with an hour), each task takes the
first stretch `slots::free_slots` finds for its length (half an hour when not said)
before the end of the working day, and is booked as *Find a slot* books one
(`reserver`: an event `task-{id}@iris` in the first calendar of one's own, the task's
day and hour set to it). Each booked stretch then counts as taken for the next. The
plan is kept for the day (`PLAN`: each task and the day it was due before), so
*Undo plan* frees the slots and gives late tasks their own day back.

## Notes

Notes (4.15.0) are Markdown files in folders the user owns, never rows of the
database: any other editor reads them, a synced folder carries them elsewhere, and
nothing is lost if Iris is. Four crates hold them, and the application wires them:

| Crate | Kind | Does |
|---|---|---|
| `iris-notes` | pure | blocks, inline marks, edits, completion, links, tags, flashcards and SM-2, templates, HTML, the graph's layout |
| `iris-math` | pure | LaTeX drawn as RGBA (`latex-rust`, STIX Two Math carried in the crate), with a cache of 256 formulas |
| `iris-vault` | files | spaces, the tree, atomic writes, conflicts, moves rewriting links, the Recycle Bin behind a trait, search, past versions, flashcard state |
| `iris-sheets` | pure (bytes in, bytes out) | cells, formulas, recalculation, formats, the `.sheet` file, CSV, Excel, charts read and laid out |
| `iris-board` | pure | whiteboards: items, colours, arrows' ends and ways, hit tests, the `.board` file |

**The text is the truth.** `iris_notes::block::parse` cuts a note into blocks without
losing a byte (`join` gives the file back exactly, a test over every block kind holds
it). Every key that changes a note goes through a pure function of `iris_notes::edit`
(`toggle_mark`, `on_enter`, `indent`, `move_block`…) that returns the new text and the
cursor; the note is parsed again and only the blocks whose rendering changed (a hash of
their kind, text, number, whether they hold the cursor, and the column's width) are
laid out and given back to the window. Iris's own marks (`__u__`, `--s--`, `{r}…{/}`,
`=={g}…==`, `^sup^`, `~sub~`) are read by `inline::parse_inline` into a tree of marks.
Undo keeps whole-text snapshots, keys closer than 700 ms being one step.

**The editor** (4.21.0). There is no `TextInput` in a note. Every block is laid out in
Rust by parley — the library Slint lays its own text out with, the same version and
the same fonts (`notes/editeur`) — and Slint draws what comes out: runs of words
placed where they were measured (`NoteRunData`, a `Text` each, so the letters are
Slint's own), rectangles (highlights, plates, bars, cells, boxes to tick), pictures
(formulas, images) and icons, in a `NoteViewBlock` per block. Rust therefore knows
where every character is: one cursor and one selection (byte offsets in the note,
`saisie::Editeur`) run across blocks, formulas and tables included; clicks, double and
triple clicks, drags, Up and Down at a remembered left, Home and End, Ctrl and an arrow
are all measured in those layouts (`parley::Cursor`, `Selection`), and the cursor and
the selection are rectangles drawn over the page. One `FocusScope` the size of the
note takes every key and hands it to Rust: a focused item is never out of view, so
Slint never takes the keyboard back. In the block holding the cursor, the inline mark
the cursor touches shows its source, its signs dimmed and its words in their style
(`riche::ecriture`); every other mark reads as printed, so a mark converts as soon as
the cursor leaves it (the block is laid out again at each move, its signature holding
the cursor's offset). The mark that starts a one-line block stays hidden and drawn as
what it makes. While a selection is not empty no block is written: everything reads as
printed and a table, a spreadsheet or a picture is selected whole. Pictures and
embedded spreadsheets are things rather than words: the cursor on one selects it (a
frame, and a picture's corner handles), Delete removes its line, typing starts a line
under it; a picture's corner carried writes its width in the embed (`|320`), and the
picture carried moves its line (`edit::move_block_to`). Pieces of a shaping run in
different styles are told apart by counting their glyphs over the run's clusters
(`texte_des_glyphes`), each drawing only its own words. The others read as printed (`riche::rendu`): marks gone,
links in the accent colour, and inline formulas drawn by `iris-math` as pictures in the
line — parley inline boxes, the picture's baseline (from the TeX layout) on the
text's, the lines under one that hangs low moved down. A map of each shown run to its
source (`Troncon`) turns a click on a read line into a place in the source. What a key
means for the note (Enter continuing a list, a mark around words, Tab nesting) is still
`touche`, block by block; the editor types, deletes, moves and selects.

**Tables, headings, menus** (7.8.0). A table being written is drawn as it reads, a
grid, each cell showing its source (`riche::source`): `edit::table_cells` gives every
cell's place in the source (an empty one, one space in), and the cursor goes from cell
to cell over the `|` — Left and Right at a cell's edge, Tab and Shift+Tab (a row added
after the last cell), Home and End within it, Backspace and Delete stopping at its
edges. Enter adds a row of empty cells (`edit::table_new_row`); on an empty last row
it leaves the table for a line under it. A `+` on the bottom and right borders adds a
row or a column (`edit::table_grow`, `Action::AjouterLigne`, `AjouterColonne`). A
heading's `#` are the one start mark the cursor may go into: they show dimmed while it
is at the words' start or among them, and Backspace there takes one away.
Ctrl+Left and Ctrl+Right go word by word (`saisie::mot_voisin`: Right to the word's
end, Left to its start), a cell's edge stopping them in a table, then into the block
beside (7.17.0; before, the line's start and end). Right just after typing (`Editeur::apres_frappe`) steps
over the signs that close the mark typed in (`saisie::fermantes`); any other move
clears it, so the signs can still be gone into. A mark put on a selection running
over several lines goes on each line's words (`blocs::marquer`): the break selected
after a line is no part. A numbered item nested starts at 1 (`edit::indent`).
A right-click in the note opens `NotesEditMenu`: a picture's (copy it, its link, its
size back, open, show, remove), the selection's (cut, copy, paste, the marks, colour,
link, a task) or the place's (paste, select all). A picture keeps its proportions
whatever is asked (a width, or a box `|300x200` it fits in) and resizes from anywhere
along its left and right edges.

**Tables, pictures, emojis** (7.17.0). A picture's own size is its pixels over the
screen's scale, and it is resampled in Rust (`render::resampled`, Catmull-Rom) to the
exact screen pixels it covers, so the software renderer draws it one to one: a
screenshot's letters are never picked pixel by pixel. The decoded file is kept for the
eight pictures used last (`dessin::SOURCES`) and each size drawn for 64
(`dessin::IMAGES`). While an edge is carried, `Editeur::vive` lays the block out again
at the width carried (the note's text untouched until it is let go), so the picture
and what is under it move as the pointer does. A table's right-click menu inserts and
deletes rows and columns through `edit::table_change`, which writes the table back
`| a | b |` a row (the header deleted, the first row takes its place; the last row or
column deleted, the table goes). Its borders are drawn as one line per row and column
edge, or, hidden (the `notes_table_borders` setting, shared), only the header's plate
and a line under it. A cell being written shows the spaces typed at its end (only the
one before the `|` is left out). Words never join a table's row: Backspace at the start
of the line under one goes into its last cell (an empty line simply goes), Delete
before or in one does nothing, and a selection deleted across a table's edge leaves
what remains of each line on a line of its own (`remplacer_plage`). `:name` opens the
emoji list (`complete::Trigger::Emoji`, from the `emojis` crate's shortcodes, skin tones
offered once, never in code or maths), and a closing `:` makes a whole name its emoji
(`edit::typographic`). Slint's software renderer paints a glyph in the text's one
colour, so a glyph of a colour font (`COLR`/`CPAL` layers, Segoe UI Emoji's) is drawn
by `swash` as a picture where parley placed it (`editeur::emoji`, 512 glyphs kept),
in the note and beside each name in the emoji list; a glyph without layers stays
text. Ctrl+Shift+V pastes the clipboard's text alone (in a cell, on
one line). The title typed renames the note's tab at once; the file follows 700 ms
after the last key, as before. Each tab keeps how far its note was scrolled
(`Etat::defilements`, from the page's `content-y`), forgotten when the tab closes or
shows another note. The words are laid out in Inter: the four files the window
registers through `theme/tokens.slint` are registered with the editor's own fontique
collection too, unless the system already has an Inter.

**Files.** `Space::write` writes beside the file and renames over it; if the file
changed on the disk since it was read, the other version is kept beside it as a
conflict copy and said. The open note is written 500 ms after the last key, on
leaving Notes, and before anything else is opened. Every two seconds while Notes shows,
`Space::fingerprint` (names and modification times, folders by name only) says whether
anything changed elsewhere; the tree is read again and the open note too when it was
not being edited. A space keeps its settings in `.iris/space.json`, its flashcards'
state in `.iris/review.json` and its notes' past versions in `.iris/history/<path>/`:
the text as it was before each session of editing, the last thirty. Deleting goes to
the Recycle Bin (`SHFileOperationW` with `FOF_ALLOWUNDO`, behind `RecycleBin` so tests
use a folder). Renaming or moving rewrites every `[[link]]` to what moved.

**Formulas** are drawn by `iris-math` at the size and colour of the text and the
screen's scale, with their baseline; inline maths is drawn in its line (Unicode, from
`math::to_unicode`, only when LaTeX cannot be read), and as a drawing in the card under
the cursor while it is typed. Pages made for keeping or printing
(`notes/export.rs`) carry their formulas and pictures inside as `data:` PNGs.

**Spreadsheets.** `iris-sheets` keeps what was typed in each cell; values are
computed when the file is read and after each change, by `eval::recalc`: every formula
is parsed, its references give the formulas it reads (a range reads the formulas inside
it), and they are computed in that order (Kahn's), each reading only values already
known. What is left depends on itself and is `#CYCLE!`; nothing recurses, so a column
of twenty thousand formulas each reading the one above is computed like any other (a
test holds it). Rows and columns inserted or deleted rewrite every formula's
references token by token (`formula::adjust`), as a copy or a fill moves the relative
ones (`formula::shift`). The grid (`notes/sheet.rs`, `screens/sheet.slint`) is drawn
from a `SheetGrid` global: only the columns, rows and cells in view and a margin, again
when the view moves past them. Excel files are read with `calamine` and written with
`rust_xlsxwriter`, from and to bytes; the region's decimal and date order come from
`HKCU\Control Panel\International`.

**Charts** (7.11.0). A workbook keeps its charts beside its sheets, in the same `.sheet`
file (`charts`: a name, a kind, the sheet by name, the header row, the columns of
categories and of numbers by letter; a file without them reads as before). A chart reads
the rows under its headers as far as the sheet goes, so rows added later show at once.
`chart::series` groups them by their categories as the table shows them (counted, or a
column added up; each category the colour of its cells' text); a flow goes from the
whole through each column in turn, a `>` in a category making more steps, and two
columns naming each other are chained bands instead (`chaine_de`, a band that would
lead back left out). `chart::guess` makes one from the cells selected. `plot::plot`
lays it out in a box 680 wide as SVG path commands and placed words, with no colour of
the theme in it (the grid and the words are named, not given): the sheet's chart tab
draws it with `controls/chart.slint` (one `Path` per shape, the box scaled to the
room), and the note's editor with its own `NotePathData` and placed words. Inserting
or deleting rows and columns, renaming or deleting a sheet carry the charts along
(`Chart::follow`). A note shows one with `![[Work/Budget.sheet#Spending]]` (the part
after `#` is a chart's name when it is not a range; the file found by its path, else by
its name anywhere in the space), laid out from the file each time the block is.

**The charts' canvas** (7.14.0). A chart tab opens every chart of the workbook on one
canvas, each on a card (`ChartCanvas`, `ChartCard` in `sheet.slint`; `notes/sheet.rs`
lays the cards out). Zoom (10–800 %, around the pointer) and pan scale and move the
geometry itself: `transform-scale` does not reach paths in the software renderer. The
renderer allocates a coverage mask the size of each `Path`'s whole box, so a chart at
800 % would cost tens of megabytes a shape: `controls/chart.slint` cuts every path to
the part in view (`view-x/y/width/height`, a view box for that part, strokes widened by
half their width), and no path is rasterised larger than the canvas. A card moved by
hand keeps its place in the file (`"at": [x, y]`, 100 % pixels, absent until moved);
cards never moved stand in two columns under the moved ones. The settings column is
300 px and folds (`sheet_chart_panel_folded`, this device's).

**Whiteboards** (7.15.0). A `.board` file (`EntryKind::Board`) is JSON written by
`iris-board`, a pure crate: `format`, `next` (the next id) and `items` in drawing order.
An item is a shape (eight outlines), a sticky note, a text, a frame, a connector or an
ink stroke; its colours are names of a 22-colour palette (`COLOURS`: nine soft fills,
nine strong inks, paper, ink, soft ink, line) or `#rrggbb`, so the board follows the
theme. A connector's ends are `{item, x, y}` (fractions of the item's box) or a free
point; `route` finds its way each time it is drawn — out of the side an end sits on,
straight, at right angles (`auto_elbow` when the user placed no corner; `orthogonal`
keeps the user's corners and adds one wherever two are not in line) or a Catmull-Rom
curve square to its items — rounds corners with quadratic pieces, pulls the line back
under its heads and gives the box around it all. Nothing is stored that the items say
already: moving a shape moves its arrows. The board has no size: `bounds` is the box
around its items. `notes/board.rs` holds the board and its undo (whole snapshots, one
per gesture, dropped when the gesture changed nothing) and turns presses, drags, keys
and the toolbar's choices into changes; `screens/board.slint` only draws, from the
`Board` global: each item as a `Rectangle` or a `Path` whose view box is its own box,
the outline or line given as path commands in that box (so zoom scales the geometry,
as on the charts' canvas), dots on the ground (every 20, 100… units, whichever stays
12 px apart: Rust makes one tile with one dot, as wide as that spacing rounded to a
whole pixel, again only when it changes; Slint repeats it with `horizontal-tiling` /
`vertical-tiling`, which the software renderer draws one tile pixel to one logical
pixel, tints it with `colorize` for the theme and offsets it by the same rounded width,
so a drag never shifts the dots), the handles, the toolbar placed over the selection, a minimap. The view (zoom
1–800 %, offset) lives in the window, which tells Rust with `viewport` so that hit
tolerances and the "+" handles (18 px out of their side) are measured on screen. Words
are typed in a `TextInput` placed over the item in its font; sticky notes and texts
grow with them. Copy and Paste keep items in the process (`PRESSE`), not on the system
clipboard. The assistant reads and draws through `boards_read`, `boards_add` (arrows
named by id or by a `ref` of the same call, tied to the sides that face each other) and
`boards_update`.

**Whiteboards, 7.16.0.** What the file keeps did not change: everything below is found
each time an arrow is drawn, so taking an item away gives the others back their place.
An end may tie to another arrow (`End.item` an arrow, `x` the fraction of its length);
`route::end_point_at` follows such a tie one level down and stops at a depth of two, and
nothing ties to an arrow that is itself tied to one, so ties never chain. Ends at the
same side's middle are spread along it (`port`, 22 units apart at most, in the order of
where their other ends are, so they never cross); two ends at the middles of sides that
face each other, within 24 units across and over a part both sides share, are drawn in
line (`aligner`), so a small misalignment never bends an arrow. `snap::align` gives the
shift that puts the moving box's edges or middle (or only the edge being pulled, when
resizing) on those of the boxes near the view, within 6 px, the nearest on each axis,
with a guide for every line now shared; `Ctrl` turns it off. `svg::to_svg` writes the
board in the light theme with its words wrapped by estimated widths (SVG does not
wrap); `notes/board.rs` draws it with `resvg` — the version and features Slint already
builds — at twice the size (8000 px a side at most), with the system's fonts read from
`%WINDIR%\Fonts`, and encodes it with `image`. A middle-button drag is the TouchArea's
press only for the left button: the view now follows the pointer from where it was taken
(`ancre-x/y`), whatever the button.

**Blocks and cells selected** (4.20.0, drawn by the editor since 4.21.0). A selection
running over several blocks makes Alt and an arrow, Tab and Ctrl+D act on those blocks
whole (`notes/blocs.rs`, pure functions of `iris_notes::edit`: `move_blocks`,
`indent`, `blocks_text`). An embedded spreadsheet's cells (`notes/cellules.rs`) are
counted as the note shows them and moved by the embed's range
(`render::origine_inseree`) into the file's; each change reads the `.sheet` file,
changes it with the spreadsheet's own `poser_dans`, writes it back through
`Space::write` (its time checked, a conflict kept beside), keeps the contents before
for `Ctrl`+`Z`, and lays the note's spreadsheets out again. The cells are the editor's
click targets (`editeur::Grille`); the cell typed in is a `TextInput` placed over its
cell (`NoteSelect.edit-x`…).

**Fences left open** (4.20.0). A ` ``` `, `$$` or `:::kind` line with no closing one
is a line of its own (`block::classer`), not the start of a block running to the end of
the note: typing one no longer turns everything under it into code or maths for a
moment. `Enter` at its end (`edit::close_fence`) writes the closing line.

**Tabs, plain text, live formulas** (4.19.0). The tabs are paths (`Etat::onglets`):
opening a note replaces the one shown unless a new tab was asked
(`nouvel_onglet`), and they are kept in the settings (`notes_tabs`, by space).
*Edit as plain text* empties the blocks and gives the whole note to one `TextInput`:
selecting across lines, `Ctrl`+`A`, copying and pasting are the field's own; its
edits replace the note's text and are written as usual. The live formula
(`formule_en_cours`) is a `$$` block's, or the `$…` opened and not closed before the
cursor, drawn in the card under it. A note ending with a line break has an empty
last block (`blocs_de`), so Enter at the very end has a line to put the cursor on;
before, it went back to the end of the line above. An embedded spreadsheet's column
widths are its sheet's (`col_widths`), changed from the note into the file; `|clip`
in the embed cuts its long words to one line.

**Marks converted as they are typed** (4.18.0). The mark that makes a one-line
heading, list item, checkbox or quote (`render::prefixe`) is hidden while the line is
typed, and drawn as the block is (a bullet, a number, a box, a bar, a heading's size);
the cursor never goes into it, and Backspace at its edge takes it away.

**Spaces and their folder** (4.17.0). A folder of the spaces' folder is a space only
when it holds `.iris/space.json`, which Iris writes when it makes one: the default
folder (`%USERPROFILE%\Iris`) may already hold something else — on one machine, a
clone of this repository — and its `crates`, `docs` and `packaging` showed as spaces.

**Wrapped text and its height.** A block's words, callouts, code and tables are given
their width (`largeur-mots`, from the column's) rather than taking it from their row:
`StyledText` and `Text` measure their height for a width (`text_layout_info`), and a
row asked for its height before it had one made them a line tall, the other lines
drawn over the blocks around.

**The `/` menu's card.** `notes/apercu.rs` says, for each block, what is typed, how
its result is drawn and what it is for; the `BlockPreview` global carries the one
highlighted to `BlockPreviewCard`, which types the source then shows the result. It is
driven by a `Timer` that runs only while the card plays (about 1.4 s), never in a
loop: an endless animation would keep the software renderer painting.

**Pasting** (4.16.0). `Ctrl`+`V` tries, in order: an image (saved to the attachments),
a web address over selected words (`[words](url)`), then the clipboard's `HTML
Format` when it carries formatting (`paste::is_rich`), turned into Markdown by
`iris_notes::paste::html_to_markdown` — a small tag reader over the copied fragment,
not a parser of the whole web; anything else is the field's plain paste. Links to a
place in a note (`[[#thm-2]]`, `[[Note#Heading]]`) are found by `render::ancre_bloc`
against the callouts' numbering as drawn, then the headings.

**Links with the rest of Iris.** `[[mail:<thread>]]`, `[[event:<key>]]` and
`[[task:<id>]]` open through Home's own callbacks. A checkbox made a task keeps
`[[task:<id>]]` on its line: ticking the line ticks the task (`tasks::toggle_done`),
and opening the note ticks the lines whose tasks were done meanwhile.

## Goals and habits

Growth (5.0.0, workspace 5, `Ctrl`+`5`) held the habits, the goals and the compass.
Design: `docs/superpowers/specs/2026-10-09-iris-growth-design.md`. 6.0.0 moved the
habits to Tasks and dropped the compass; 6.1.0 removed the place itself and put the
goals back in the Tasks column. Workspace 5 no longer exists; nothing persisted it
(the window starts on Home or the mail, and the history of places lives in memory).

`iris-growth` is pure, as `iris-tasks` is:

- `habits` reads a habit's `Schedule` (`daily`, `days:1010100` Monday first, `week:3`
  for three days a week, any of them) and says what each day shows (`Day`: done,
  partial, missed, rest, today still to do, to come, before the habit), the streak and
  the best one (`Streak`: due days in a row from today, today not done yet breaking
  nothing; in weeks for `week:N`), and the rate over a stretch (today left out until
  it is done). Less than a habit's amount is partial: shown, not a kept day.
- `quick` reads a habit typed in one line (`Read 20 pages every day`, `Run 3 times a
  week`, `Gym on mon, wed and fri`, `No phone in bed`), conservative as the tasks'
  quick entry is: three-letter day names only after *on*, the rest left in the name,
  the icon guessed from the words.

The application side (`crates/iris-app/src/habits.rs`) fills the habits' page by the
week, the month or the year (`cellules`), the panel (`detail`: six months as 182 days,
a column a week), the column's count and Home's widget (`fill_home`), and answers the
gestures. A day is ticked with the habit's whole amount (`basculer`); the panel's −
and + move today's amount by a quarter of it. Reminders use a 30-second timer, as the
tasks' do: a habit due today, not done, past its minute and not reminded today is
notified once (`reminded_day`).

The habits are the tasks' place `"habits"` (6.0.0): choosing it sets `tasks-habits`,
and `app.slint` then draws `TasksView` with `column-only` (its 232px column) and
`HabitsView` (`screens/habits.slint`) beside it. The habit keys (`N`, `J`/`K`,
`Space`, `Escape`) go ahead of the task keys while it shows. Back and forward record
it as a tasks place, so `Place::after` needed no new kind; Home's widget opens it
through `habits::open`.

A goal's page is the tasks' own view (`Vue::Goal`, steps, the add bar, a step's
details), and the goals are a section of the Tasks column (6.1.0): its title is the
place `"goals"`, each row `goal:{id}`, recorded by Back and forward as tasks places.
Home, a habit's goal and Today's nudges open them through `tasks::open`.

A goal is archived from its page or a phone's ⋯ (7.14.0, `goals.archived_at`,
migration 34, travelling with the row): `Store::goals` leaves it out (the column, the
overview, Home, the pickers), `archived_goals` lists it in the Archive's Goals tab,
`unarchive_goal` puts it back last in the order, and `all_goals` is what still names
it — a task's or a habit's goal, the assistant's `include_archived`. Its log,
milestones, tasks and habits are untouched: a habit keeps counting and keeps its link
(the habit window, which offers only goals not archived, leaves such a link alone). A
goal's page whose goal was archived, here or on another device, gives way to all the
goals.

**The compass** (5.0.0, removed in 6.0.0). Areas of life, monthly scores, cycles and
the vision were dropped from the interface in 6.0.0; the store's code for them
(`compass.rs`) stayed until 7.0, which removed it, and migration 29 drops their tables
(the `area_id` columns stay, emptied, and `areas` remains as a bare table they point to).

## Sending, and undoing a send

The outbox (`crates/iris-smtp/src/outbox.rs`) holds each message for a delay **before**
sending it, never after: recalling a sent message is impossible, and pretending otherwise
would lie. The delay is a setting (`undo_send_seconds` in `iris.toml`, 5 s by default,
0 to 30), and each message keeps the delay in force when it was queued.

The notice (`SendNotice`) sits over every place; since 7.7.0 `Ctrl`+`Z` takes the
message back from any of them while it counts, ahead of the place's own undo (the
shortcuts' `FocusScope`, unless a window is open), and the notice says so on a PC.

Before that, Send asks when the words speak of an attachment and none is attached
(7.7.0, `mentions::mentions_attachment`, English and French words, whole words only).
Only what is written counts: a reply's quote, in the field since 7.20.0, is cut off
before the check (`separer_citation`); a pasted quote is skipped too: `>` lines, and
everything from an "On … wrote:", "Le … a écrit :" or forwarded header on. *Send
anyway* sets `compose-attach-ok` and sends again.

The outbox's sender is `sending::AccountMailer` (`crates/iris-app/src/sending.rs`,
since 4.5.0). For each message it finds the mailbox that sends as its `From` — its
own address, or one of its aliases — reads that mailbox's credentials at that moment
through the engine's `CredentialsProvider` (a password, or an OAuth token refreshed if
due), and opens a `lettre` connection to that mailbox's SMTP server: `PLAIN`/`LOGIN`
with a password, `XOAUTH2` with a token. Until 4.5.0 one sender, built at start-up from
the first enabled mailbox, carried every message whatever its `From`, and a mailbox
signed in with Google or Microsoft could not send. Gmail files what its SMTP server
sends in Sent Mail by itself, so `on_sent` does not append a second copy there
(`server_files_sent_mail`); the next pass brings Gmail's down.

`SendService::queue` notes which mailbox each message is from (`sender_account`), and
`pump_outbox` files it in that mailbox's Sent folder once it has gone. Filing depended
on a `SendContext` tying the send to a thread, which nothing in the application ever
registered: until 4.5.0 no sent message was copied to Sent by Iris.

Sending closes the compose window at once and clears the saved draft. A notice at the
bottom of the window counts down; **Undo** cancels the queued message and reopens the
compose window from what was captured at Send time — recipients, subject, body,
attachments, sender. A second send replaces the notice, and the first message simply
goes out. `crates/iris-app/tests/envoi.rs` covers both paths on a headless window.

How each message ended reaches the window (4.5.3). `AvisEnvoi` keeps every message it
queued (`en_vol`) with what puts it back, until `pump_outbox` hands the outcome to the
`SendTracker` in `main.rs`, which passes it to the window's thread
(`shell::envoi_termine`). *Message sent.* is said then, not when the countdown ends; a
failure is said and puts the message back — in the compose window, or as a bar at the
foot of the window when the compose window holds another message. Until then the failure was
only logged, under a window saying *Message sent.* over a text already cleared.

Cancelling is decided under the outbox's lock: the send goes only if it still finds
its message in the pending map, which `cancel` empties. The timer and the cancel
signal only wake the task. With both ready, `select!` used to pick at random, and a
message the window called cancelled could still leave.

The sender is remembered as an address (`Draft::sender`, `Expediteur::address`), not
as a place in the sender list, which was forgotten on restart and shifted when an alias
came or went. Quitting waits for queued messages to settle (`SendService::wait_idle`,
at most the longest undo delay plus 90 s): the outbox lives in memory.

A reply goes to the thread's last message's sender, unless that message is the user's
own (their Sent copy joins the thread): it then goes to whom they had written to
(`reply_recipients`). Reply all adds the message's other recipients, without the
user's addresses and aliases.

A body is fetched only if the folder's `UIDVALIDITY` is still the one stored
(`fetch_body`): after a server rebuilds a folder the same UID names another message.

Folder roles (`iris-imap/src/client.rs`, 4.5.3): a role announced by `SPECIAL-USE` is
never also guessed from a name, and a name gives a role only at the top, under
`INBOX.` or under `[Gmail]/`, split on the server's own delimiter. The last segment
used to be enough: a label `Clients/Trash` became the bin. The folder menu acts on the
row's exact path, not on the first folder whose last segment matched its name.

Since 4.6.0:

- **Signing in.** IMAP on port 143 is upgraded with STARTTLS (`starttls_stream`):
  greeting and `STARTTLS` in the clear, a refusal is an error, and bytes buffered
  before the handshake are refused. An account may sign in with a login that is not
  its address (`Account::imap_login`, `smtp_login`), read from profiles
  (`IncomingMailServerUsername`, `OutgoingMailServerUsername`), autoconfig
  (`<username>`) or the manual screen; a profile's `OutgoingPassword` is kept as
  `SecretKind::SmtpPassword` and used by `CredentialsProvider::smtp_credentials`. A
  token refusal (`invalid_grant`) is recognised as such (`access_token` is optional in
  the answer), an unreadable answer is a passing failure, and the account's panel
  offers *Sign in again* (`oauth::authorize` for that address). Google Workspace is
  found by its mail servers (`google.com` among Gmail's domains).
- **Folder names** are decoded from modified UTF-7 as they arrive and encoded at every
  command (`iris-imap/src/utf7.rs`). The server's delimiter is kept on the account
  (`folder_delimiter`); folders are created where the server keeps the user's
  (`personal_prefix`: under `INBOX` and its delimiter if folders live there, else at
  the top) and renamed under their own parent. Gmail's Starred and Important
  (`\Flagged`, `\Important`) are left out of the listing: views of mail kept
  elsewhere.
- **Flags.** A server's flags replace only what IMAP knows (`Flags::PROTOCOL`); spam,
  attachment, tracker and unsubscribe are kept. Without CONDSTORE every flag of a
  folder is read again each pass (`fetch_flags`, on the deletion scan above 5,000
  messages).
- **Moving and undoing.** Archive moves the inbox copies (and, outside Gmail, those in
  folders of one's own), Delete everything but Sent and Drafts (`moves_copy`). Each
  move is recorded in the undo entry (`MoveRecord`): undoing withdraws it from the
  journal if the server has not heard of it, else queues
  `OpPayload::MoveByMessageId` back (`find_message_id`, `UID SEARCH HEADER
  Message-ID`). A message leaving the local copy leaves its thread's state in
  `thread_ghosts` (a trigger); coming back in another folder with no thread to join,
  its new thread takes that state. New messages in the inbox that are not copies call
  `Workflow::on_message_received`; automatic transitions are not put on the undo
  stack.
- **Deleting for good.** Emptying the bin or the junk folder sets `\Deleted` and
  expunges (`expunge`: `UID EXPUNGE`, or `EXPUNGE` without UIDPLUS, which the move
  fallback without MOVE uses too).
- **Scheduling.** Transient failures put an account aside for the longest interval,
  not for good; only a refusal waits for the user (`AccountSchedule::needs_user`).
  *Sync all* resumes what it synced, accounts switched off or removed leave the
  schedule (`load_accounts`), and a body download is bounded by `account_timeout`.
- **Replies** go to `Reply-To` when there is one, and Reply all adds `Cc`
  (`message_extras`). Invitation answers are the message's own
  `text/calendar; method=REPLY` part (`Outgoing::calendar_reply`), unsigned.

Since 4.7.0:

- **Fetching.** Headers come with the first 2 KB of the text
  (`BODY.PEEK[TEXT]<0.2048>`) and the spam filter's headers: the preview is made at
  arrival, and only a top-level type that can hold a file (`may_carry_files`) is
  marked as having an attachment; the whole body settles both once downloaded
  (`Store::set_body_facts`). A batch the library cannot read is fetched again one
  message at a time. A first sync (a folder whose `UIDNEXT` is not kept yet) goes from
  the newest UID down, and reads every flag once at its end. Accounts are polled at
  most every 15 minutes (`max_interval`), the one on screen every 2.
- **Trust.** IMAP verifies certificates with the system's store
  (`rustls-platform-verifier`, as `lettre` does for SMTP), the embedded roots as
  fallback. DNS service records are believed only for hosts in the address's domain
  or a known provider's (`srv_target_trusted`). A Google sign-in is refused when the
  identity it vouches for is not the address typed; a stored access token without an
  expiry is taken as expired.
- **Acting.** Flags set on a message a journalled move has sent elsewhere go where it
  went, by `Message-ID` (`OpPayload::SetFlagsByMessageId`, `Store::moved_to`); UID
  operations on a folder whose `UIDVALIDITY` changed since are dropped
  (`OpPayload::uses_uids`). Moving back to the inbox gives *To do*, any move clears a
  snooze, unstarring clears every star of the thread, and checked threads are
  unchecked with any change of list. A folder's view, its counts and the moves to it
  match it by its shown name (`display_path`: `Devis` and `INBOX.Devis` are one).
  Folders created or renamed are subscribed.
- **Sending.** A reply leaves from the alias the conversation was addressed to
  (`reply_identity`); drafts keep their Bcc (`keep_bcc`) and their alias; References
  list each message once; Microsoft 365 is left to file its own Sent copy. Scheduled
  drafts keep attachments as base64, and the half-minute check reads only what is
  due.

Since 4.7.1: the Sent copy keeps its Bcc line, with the `Message-ID` and `Date` of
the message sent (`sent_and_kept`); attachments are weighed together against
`MAX_ATTACHMENTS` (25 MiB) when added and when queued; quote and forward lines are in
English and in the machine's time (`chrono::Local`). Removing an account deletes its
documents from the search index. `Credentials` prints no secret (`Debug` by hand),
and only Dovecot's own file names are taken for its working folders.

Since 4.8.0 (a second audit's critical findings):

- **Answers read to their verdict.** async-imap's readers drop the tagged status of
  `FETCH`, `SEARCH`, `STORE` and `EXPUNGE`, and take a connection closed mid-answer for
  its end. `ImapClient::run` sends those commands, and `SELECT`, `LIST`, `CREATE`,
  `RENAME`, `DELETE`, `COPY` and `MOVE`, itself, reads every response with
  `Session::read_response` up to its own tag, and turns `NO`/`BAD` into errors and a
  closed stream into a network one. A connection that broke (cut, or holding an answer
  the library could not parse, whose bytes stay in its buffer) is marked `broken`, and
  the next command opens a new one with the same endpoint and credentials and selects
  the folder again (`revive`).
- **Capabilities by name** (`capability_name`): read through `Debug` they never matched,
  so no server had CONDSTORE, MOVE, UIDPLUS or IDLE. Without UIDPLUS, `expunge`
  unmarks other clients' `\Deleted` messages for the time of a bare `EXPUNGE`.
- **Nothing deleted on doubt.** A folder sync deletes local copies only with an
  `UIDVALIDITY`, and not when `SEARCH` finds nothing in a folder the server says holds
  mail. A batch refused or unreadable is fetched one message at a time; a message that
  still fails is kept as a placeholder (`placeholder`), since the next pass starts
  above it. A server that gives no `UIDNEXT` has it taken from `UID FETCH * (UID)`.
- **Operations carry their validity** (`op_journal.uid_validity`, migration 21),
  stamped by `enqueue_op` from the folder's; replay drops a UID operation whose
  validity differs from the server's.
- **Plain text says UTF-8**: a body without attachments is a `text/plain;
  charset=utf-8` part with `MIME-Version`, not a bare body.
- **Quitting waits for sends** (`shell::quit_after_sends`) while the window still runs,
  so a failure puts the message back and keeps Iris open, and a scheduled message that
  left is taken off the list. Emptying a folder is confirmed (`EmptyFolderPanel`).

Since 4.9.0 (the same audit's high findings):

- **Replay gives up only on what cannot pass.** A missing folder (`[NONEXISTENT]`,
  `[TRYCREATE]`) drops an operation at once; any other refusal is retried with the
  journal's back-off and given up after `replay::MAX_ATTEMPTS` (10), its reason in
  `ReplayReport::refused`, carried to `TickReport::actions_refused` and said in the
  status bar (`refused_line`). A pass whose folders fail on the network ends as a
  failure (the first error, after a second one stops it), so the account shows it and
  backs off.
- **Gmail labels** (`folders::labels_not_folders`) are deleted without a rescue move.
- **Undo after a sync** finds the thread again by its moved messages' `Message-ID`
  (`Store::thread_of_message_id`), or still reverses the moves on the server.
- **Back to inbox** (`Workflow::back_to_inbox`) moves the bin's and the junk's copies
  to the inbox, clears `SPAM` and sets `$NotJunk` (`Flags::NOT_JUNK`, a protocol flag);
  a message bearing `$NotJunk` is not taken for spam from its headers outside the junk.
- **Replies** answer `reply_target` (the last message that is not a draft, the copy
  whose body is here, else the inbox's) from `reply_account` (the mailbox already used
  in the thread, else the first own address written to).
- **Accounts.** Editing keeps the stored SMTP login; `accounts::set_password` writes
  the sending password too when there is one. Long secrets go into the keyring in
  parts of 1,000 characters (`iris-parts:N`), under Windows' 1,280. Every country's
  Outlook, Hotmail and Live domain is known, and `AUTHENTICATE failed` is a refusal.
- **Setting up.** A sending login is dropped only when it is the reading one (not when
  it is the address); a profile without an address gives its sending details for any
  (`du_profil`); `%EMAILDOMAIN%` is replaced; the sign-in check gives up after 30 s;
  the TLS boxes reset; *Continue with Google* takes Gmail's servers whatever the MX.
- **Sending.** `SendService::queue` finds a reply's thread by its `In-Reply-To`, so
  `pump_outbox` puts it in Waiting. A server offering no usable `AUTH` is sent through
  without a login (`LettreMailer::anonymous`); the `Message-ID` takes the sender's
  domain. The Sent copy is tried twice within 45 s each, and a missing one is said.
  Messages on their way are kept in `sending.json` until they leave
  (`noter_en_route`); found there at start, they come back as minimised drafts. A
  scheduled message is checked when scheduled, cannot be taken back while it leaves,
  and a permanent refusal waits a day (`IssueEnvoi::Echec(_, passager)`). A forward
  takes the message's files (`forward_attachments`) and puts the signature above the
  quote; a forward or a `mailto:` first sets aside what the window held
  (`liberer_redaction`). An invitation answer not sent is forgotten
  (`Store::clear_invite_reply`).
- **Receiving.** A message citing what a known message cites joins its thread (step
  1b of `resolve_thread`). `FolderReport` gives the new rows (indexed, and only they),
  the removed ones (taken out of the index), the fresh mail (not a copy nor a return
  from a move: `Inserted::came_back`, what the rules examine) and `inbox_arrivals`
  (what a notification counts). Every IMAP read gives up after 120 s of silence
  (`SILENCE`); an account's pass cannot run twice at once (`begin_pass`); the pool
  counts connections per mailbox (`pool_key`). `\Deleted` mail is not unread, and a
  message read again keeps the flags only Iris works out.
- **Order.** The journal hands an account's operations over up to the first one still
  in back-off (`pending_ops_where`).

Since 4.10.0 (the rest of its medium findings):

- **Undo.** Replay takes an operation (`claim_op`, `done = 2`) just before sending it,
  so undo can no longer withdraw one under way and reverses it instead. Undo entries
  carry a `group`: `begin_batch`/`end_batch` (per thread, `LOT`) make an action on
  several threads one entry, and `begin_automatic_batch` makes a sync's rules one too,
  without emptying redo. Depth counts actions (`actions_in`).
- **Moves.** Archiving takes the inbox's copies only; a mailbox with no archive folder
  gets `Archives` (under `INBOX.` where everything is) created through the journal
  (`make_archive_folder`); a role's folder is the one holding most mail where there
  are several (`Store::folder_for_role`); a missing destination skips that mailbox,
  and fails only when none has it. Mail coming back into the inbox from elsewhere
  makes its thread to do again (`Workflow::on_back_in_inbox`). A pass that leaves
  flag operations waiting does not read flags back (`keep_local_flags`), nor moves
  the change counter on. A row dragged outside the checked ones is grabbed alone
  (`Request::GrabThread`). The S key snoozes to tomorrow 8:00 local time.
- **Folders.** Renaming, deleting and creating find a folder on each mailbox by the
  name it is shown under (`Store::folder_paths_named`), and only one's own folders;
  the tree groups one's own and the server's apart, splits on each server's own
  delimiter (`UnifiedFolder::delimiter`) and strips `INBOX` at the start only. A
  rename takes effect locally at once (`Store::rename_folder_path`). The personal
  prefix is `INBOX.` only when every folder is under it. Mark all as read journals the
  copies in other folders outside Gmail (`unread_copies_elsewhere`).

Since 4.11.0 (its low findings):

- **Push.** `SyncEngine::watch_inbox` keeps one connection in `IDLE` on the inbox of
  the mailbox on screen (`watched_account`) and syncs it when the server says
  something changed; `main.rs` restarts it on another mailbox when the one on screen
  changes, and leaves a server without `IDLE` to polling.
- **Folders.** Names are matched with accents folded (precomposed or not) and more
  localised names; `\All` outside Gmail is left out; folders in shared namespaces
  are kept only when `LSUB` lists them; a created folder is kept locally at once;
  folder actions skip mailboxes switched off. A first sync whose UIDs are far apart
  plans its ranges from `UID SEARCH`. An action journalled under a folder's encoded
  name is replayed under its decoded one (`OpPayload::with_folder`).
- **Threads.** An inbox copy is an arrival unless another inbox copy exists or it
  came back from a move (`has_other_inbox_copy`), so a Gmail reply whose All Mail copy
  came first reopens its thread; a reply received ends a snooze; a mailbox leaves
  `thread_accounts` with its last message. `moved_to` sees moves taken back.
- **Sending.** A "Re:" message from the new-message window answers the last message
  of its correspondent under that subject (`Store::last_message_from_about`). A draft
  saved again replaces its previous copy, and sending removes it
  (`OpPayload::DeleteByMessageId`).
- **Sign-in.** Renewals are one at a time (`StoredCredentials::renouvellement`);
  Microsoft is asked for `openid`, and `preferred_username` read; the loopback waits
  for the redirect that carries its own `state` (`wait_for_redirect_from`). An
  encrypted profile is said as such.

Since 4.12.0, **unsubscribing**. A message whose headers carry `List-Unsubscribe`
(`Flags::UNSUBSCRIBABLE`) offers *Unsubscribe* beside its sender once its source is
here, asked again on the spot before anything is done. `iris-app/src/unsubscribe.rs`
reads the way back from the stored source (`iris_mime::parse`): a one-click address
(RFC 8058, with `List-Unsubscribe-Post`) gets the POST `List-Unsubscribe=One-Click`
over HTTPS only, with no cookie; a `mailto:` gets its message from the mailbox the list
wrote to, at once (forgotten if it does not leave); a page is opened in the browser and
not counted as done. The first two are kept by sender (`unsubscribed`, migration 22),
and the reader then says *Unsubscribed*.

Since 4.14.0, **a folder for some mailboxes**. *New folder* lists the mailboxes it can
be made on (`folders::mailboxes_for_new_folder`: the enabled ones, under a parent those
that have it), searched and ticked in Rust (`BoitesDuDossier` in `shell.rs`), and
`folders::create_on` creates it on the ticked ones only. Made for fewer than every
mailbox, the folder remembers which, by the name it is shown under (`folder_accounts`,
migration 24); the mailboxes that already had it stay in, so making it again never
hides mail, and every mailbox ticked leaves no row. Its view (`push_scope`, `Scope::Path`)
and its tree counts (`unified_folders`) take those mailboxes' messages only, so a folder
of that name on another mailbox is not part of it; moving mail into it
(`Workflow::move_thread`) and *Mark all as read* skip the others. Renaming carries the
rows (`rename_folder_path`); deleting drops them. The tree's orange mark (a folder
missing on some mailboxes) is left off such a folder (`FolderNodeData::restricted`) and
compares with the enabled mailboxes only (4.14.1).

Minimising (3.14.0) takes the message out of the window: `ranger` keeps it as a bar at
the foot of the window (`REDUITS`, written to `minimised-drafts.json` beside
`draft.json`, attachments kept only while Iris runs) and empties the window, so New
message writes another. A bar clicked puts its message back, opened minimised at the
bar's place and grown a turn later: the window's corners are worked out from its two
fixed shapes, not from the size being animated, so it rises and grows at once.
What the window held when a bar is opened goes down to a bar of its own first.

**Replying in the composer (6.0.0).** Reply, Reply all and Forward open the compose
window; the reply box under the conversation is gone. `SendService::reply_prefill`
(sharing `reply_base` with `compose_reply`) gives the account, the recipients, the
subject and the threading headers, and `SendService::thread_history` up to twenty
earlier messages, newest first, each cut to its own words (`iris_sync::own_words`:
quoted lines, "On … wrote:" and forwarded blocks out, 4000 characters at most). The
reply's context lives in a thread-local of `shell.rs` (`EN_REPONSE`) until the message
is sent, dropped or minimised; `compose_send` then threads it and quotes the original as
the old reply did, and Undo puts the context back. A reply minimised or scheduled loses
it and falls back to `compose_full`'s guess. *Reply all* in the composer adds the other
recipients as Cc, the user's own addresses left out.

Recipients are chips: the fields keep the comma-separated string the send path reads,
and the `ComposeRecipients` global's pure callbacks (`iris_ui::recipients`, in Rust)
split it into chips, join it back and say which entries are not addresses. Send's
tooltip lists To, Cc and Bcc from the same strings. *Expand* grows the compose window
for that opening only.

---

## Data

`iris-store` is SQLite in WAL mode, synchronous on purpose — SQLite is anyway, and an
async façade would only hide the real cost. Bodies and attachments live in `iris-blobs`,
full text in `iris-index`.

The schema version is `PRAGMA user_version`. Each migration runs in its own
transaction, a published migration is never edited, and a database written by a newer
Iris is refused rather than misread.

**Copies of one message** (4.5.1). A message whose `Message-ID` is already stored joins
that thread (`resolve_thread`, step 0): Gmail shows every message in the inbox and in
All Mail, and a message sent to two of one's mailboxes is one message too. Before, each
copy opened a thread, and a Gmail mailbox listed nearly everything twice. A thread
counts each message once (`refresh_thread`), and the reader shows one copy of each
(`Store::conversation`, the copy whose body is here); moving and marking still go
through every copy (`thread_messages`), since each folder must be told. Threads split
that way by an older version are joined when the base opens
(`join_copies_of_one_message`, a repair and not a migration: finding nothing costs one
grouped read of an index).

**A folder of one mailbox** (4.5.2). The list and its counts find a folder's threads
with a correlated `EXISTS` over `messages`, which also names the account when the
view is filtered to one. Without statistics, SQLite took `messages_by_account` for it
over `messages_by_thread`, reading every message of the mailbox for every thread. On
a 21,000-message Gmail one page took 3.1 s and the tab counts over two minutes, with
the window waiting on the store behind them. `push_scope` writes `+m.account_id`,
which keeps that term off any index, and a test pins the plan
(`a_folder_of_one_mailbox_reads_each_thread_by_its_own_messages`): 1 ms and 39 ms.

| # | Migration |
|---|---|
| 1 | Initial schema: accounts, folders, threads, messages, references, attachments, correspondents, operation journal, settings |
| 2 | Rules, and which message each rule has already acted on |
| 3 | Spam flag backfilled on existing mail |
| 4 | Binned mail taken out of the queue (reverted by 6) |
| 5 | Journalled moves that could never replay, repaired |
| 6 | The bin is a folder, not a state |
| 7 | A thread remembers which mailbox it came from |
| 8 | A signature per mailbox |
| 9 | Calendars and events, with a "Personal" calendar (0.3.0) |
| 10 | Task lists and tasks, with "My tasks" (0.5.0) |
| 11 | Threads put aside from Done, and event notes (0.6.0) |
| 12 | Tags on one's own mailboxes, and their links (0.7.0) |
| 13 | Tags in an order of one's own; tasks tied to an event's UID and occurrence (1.0.0) |
| 14 | Goals, their log and milestones; a task's goal, estimate and times put off (3.3.0) |
| 15 | A task's `repeat` rule (3.7.0) |
| 16 | `event_colors`: an event's own colour, by calendar and UID (3.9.0) |
| 17 | `scheduled_mail` (drafts to send later) and `invite_replies` (answers given, by UID) (3.11.0) |
| 18 | `account_aliases`: other addresses a mailbox sends as (3.12.0) |
| 19 | `event_links`: an event's video call link set by hand, by calendar and UID (3.14.0) |
| 20 | Logins (`imap_user`, `smtp_user`) and `folder_delimiter` on accounts; `cc` and `reply_to` on messages; `thread_ghosts` and its trigger (4.6.0) |
| 21 | `op_journal.uid_validity`: the folder validity an operation's UIDs belong to (4.8.0) |
| 22 | `unsubscribed`: the senders one has left the mailing list of, by address (4.12.0) |
| 23 | `calendar_accounts`; `account_id`, `remote_href`, `read_only` on calendars; `href`, `etag`, `remote_ics`, `dirty` on events; `calendar_tombstones` (4.13.0) |
| 24 | `folder_accounts`: the mailboxes a folder of one's own was made for, by its shown name; none means every mailbox (4.14.0) |
| 25 | `habits` (schedule, amount, goal, reminder) and `habit_checks` (a day kept, and how much) (5.0.0) |
| 26 | `areas` (six to start), `area_id` on goals, habits and task lists, `area_scores` by month, `cycles` and `cycle_goals`, `vision` (5.0.0; unused since 6.0.0) |
| 27 | `folders.accepts_keywords`: the folder's PERMANENTFLAGS hold `\*`, so the queue state travels there as `$IrisWaiting` / `$IrisDone` (6.2.0) |
| 28 | Sync between devices: `sync_id` and `sync_at` on every table of `sync::SYNCED`, with three triggers each (stamp on insert and update, a tombstone on delete, none while a merge writes); `sync_device`, `sync_tombstones`, `sync_peers`, `sync_settings`; seeded rows get fixed ids (6.3.0). Built from `sync::synced_v28`, which keeps the compass's tables as they travelled then |
| 29 | The compass goes: `area_id` emptied on goals, habits and task lists (the columns stay), `area_scores`, `cycles`, `cycle_goals` and `vision` dropped, `areas` made again as a bare table of ids (the `area_id` columns still reference it, and SQLite refuses inserts under a missing parent), their tombstones dropped (7.0.0) |
| 30 | Rows made before sync travel: the rows (and seeds) migration 28 left with an empty `sync_at`, which `changes_since` never sent, get `sync::BEFORE_SYNC`, the oldest clock, the same on every device; every `sync_peers.last_clock` emptied, so each pairing merges once again from the start (7.3.0). Built from `sync::SYNCED` (`schema_v30`) |
| 31 | `thread_states`, synced: a conversation's queue and snooze by mailbox address and the newest message's `Message-ID`; filled once from the threads not in To do or snoozed (clocks before every real one, Done above Waiting), every `sync_peers.last_clock` emptied again (7.9.0). Migrations 28 and 30 skip it (`sync::synced_until_v30`) |
| 32 | `tasks.archived_at`: *Clear* archives the completed tasks instead of deleting them; the synced table's triggers made again so the column travels (7.10.0). Built at runtime (`schema_v32`) |
| 33 | `subscription_edits`, local: what was deleted or changed here of a subscribed calendar's events, laid over each reading of its link (7.10.0) |
| 34 | `goals.archived_at`: a goal is archived rather than only deleted; the synced table's triggers made again so the column travels, as 32 did for tasks (7.14.0). Built at runtime (`schema_v34`) |

A new table or column always arrives as a new migration.

**Sync between devices: in use** (6.3.0, `iris-app/src/peers.rs`, `devices.rs`).
Nothing listens until a device is paired or *Pair a device…* is opened: then `Peers`
binds a TCP port (any free one) and `iris_peer::Discovery` announces the device id
over mDNS (`_iris-sync._tcp`, on its own thread) and watches for the others; on Android
the platform takes the Wi-Fi's multicast lock first. A pairing code (`Invite`) is
good for one connection within five minutes; the device that comes in with it gets
a long-term secret, kept on both sides in the vault as `device/<id>`, and every later
exchange opens with that. A paired device seen on the network is synced with when
its last sync is older than ten minutes, or at *Sync now*. *Remove* forgets a device:
its `sync_peers` row and its `device/<id>` secret go, so it must be paired again
(7.10.0). Each exchange runs on the
tokio runtime; the store's merge and the notes' files are blocking work done in it.
Notes travel by space (the folders Iris made in the notes' root, matched by name):
each side sends its manifest (path, size, time, BLAKE3), plans with
`iris_peer::notes::plan_copies` against the manifest of the last sync with that
device (`sync_peers.notes_manifest`), and fetches what is new or changed there,
deletes (to the Recycle Bin) what was deleted there and not changed here, and keeps
its own copy as a revision when both changed. Paths from the other side are checked
to stay inside the space.

The joining side (7.1.0) shows the exchange on a page of its own (`SyncPage`): the
events `Met` (the other device's name), `Step` (one kind arrived — accounts, tasks,
calendars, settings counted from the change set's tables in `apply_changes`, notes from
the files written) and `Done` tick its lines. `Done` also calls the window's
`devices-merged`, which reloads the accounts into the engine (`load_accounts`), the
senders, the shared settings and the place on screen: what came used to wait for a
restart. At launch the shared settings set away from their default and not yet in
`sync_settings` are written there once, so a first name typed before pairing travels.
On Android the code is read by Google's code scanner (`play-services-code-scanner`,
Play services' camera: no camera permission) through `IrisActivity`, Iris's subclass
of `NativeActivity` (`android/app/src/main/java`); it also takes the `iris-pair:` link
the phone's own camera opens Iris with (an intent filter; `onNewIntent` keeps the
intent). Rust asks both through JNI and polls the answers (`takeScan` every 200 ms
while the scanner is open, `takeLink` every second): no native method to register.
Before scanning, the activity asks Play services' `ModuleInstall` for the scanner's
screen and fetches it when missing; a failure comes back as U+0001 then the reason
(`Scan::Failed`), and the window shows the camera's help (`CameraHelpPanel`: Play
services' camera permission, an update, or the code typed). The same activity opens
Android's document picker for attachments (`pickFiles`, `ACTION_OPEN_DOCUMENT`):
what is chosen is copied into the cache on a thread of its own and the paths are
polled with `takePicked`, then read by the same `lire_les_fichiers` as the desktop's dialog
(`Platform::picks_files`, `pick_files`).

Every JNI call goes to the activity `AndroidApp::activity_as_ptr` gives, remembered when
`Android::new` runs: ndk-context's context is the Application since android-activity 0.6,
and on it `scanQr` and `pickFiles` came back "Method not found" (7.2.0). A paired device
leaves the list's "On this Wi-Fi" when mDNS reports it removed (`Seen::addr` is `None`)
or when *Sync now* finds no answer at its address in five seconds; Sync then says it is
away. What is set beside a server calendar's events (notes, colours, links) does not
travel, as the calendar does not: the merge refused a whole batch for a missing parent.

**Notifications, the battery and the widget on Android** (7.3.0,
`iris-app/src/permissions.rs`). `IrisActivity` posts notifications on its channel
(`notify`), asks `POST_NOTIFICATIONS` (`askNotifications`, polled with `takeAsked`), and
says whether Iris is left out of battery optimisation (`backgroundAllowed`), with the
pages to change either. Once the first setup ends (`first-run` goes false) and the
questions were never put (no `permissions-asked` file in the data folder), the window
shows `SetupPermissionsPanel`: the notifications, then the battery, each with three
steps when refused; Settings › Notifications greys the switch and shows the way while
Android holds them back (read again each second while either page is open). The home
screen's Today widget (`TodayWidget.java`) reads four lines `home::refresh` hands to
`Platform::update_widget`, written to `widget-today.txt` only when they change.

**The energy report** (7.3.0, `iris-app/src/energy.rs`). On Linux and Android a thread
reads `/proc/self/task/*/stat` once a minute and logs the CPU each thread name used,
the memory and the thread count (`target: "energy"`); the last two hours are kept for
*Settings › Updates › Copy the energy report*.

**Typing in a note on a phone** (7.3.0). The note's canvas takes keys in a `FocusScope`,
for which Android raises no keyboard. Under a finger the canvas focuses a transparent
`TextInput` at the cursor instead: it keeps what was typed since the cursor was put
there (so the keyboard capitalises and corrects as in a field), sends each change as
the keys it stands for (`note-canvas-ime`, `touches_du_clavier`), and the word being
composed (`preedit-text`) shows over the note at the cursor.

**The phone's lists and swipes** (7.2.0). The mail list is Iris's own `ListView`
(`controls/scroll.slint`): a `ScrollView` named so, which Slint builds row by row as
the style's, and which can be set not `interactive`. A Flickable takes a press that
moves eight pixels on its axis in the first half second, so a finger drifting down
while swiping a row handed the gesture to the scroll; `SwipeRow` now sets the
`Swiping` global while it is swiped and the list stops scrolling until it is let go.
The day and three-day grids sit in a `SwipeGestureHandler` and the `PeriodSlide` the
month and week use, keyed on the day chosen (`day-number`).

**Search as one types** (7.2.0). The mail index matches each word as a prefix
(`QueryParser::set_field_fuzzy(field, prefix, 0)`): a word begins itself, so the
results no longer came and went at each key. Tasks and events in the search
everywhere compare folded texts (`iris_notes::fuzzy::folded`: case and accents
aside), as the notes already did.

**Sync between devices: the model** (6.3.0; spec
`superpowers/specs/2026-10-26-iris-sync-design.md`). Each row of the tables in
`iris-store/src/sync.rs` (`SYNCED`, parents first: task lists, tasks, goals, habits and
their days, the local calendars and their events, event notes, colours and
links, invitation answers, account tags, accounts, aliases, rules, lists left, mail sent
later, conversations' queues; the compass's tables until 7.0) carries a `sync_id`, the same on every device, and a `sync_at`, a hybrid logical
clock (`clock.rs`: milliseconds, a counter, the device; fixed widths, so that string
order is clock order). SQLite's triggers keep both through two functions the store
registers on its connection, `iris_clock()` and `iris_merging()`; a delete writes a
tombstone. `Store::changes_since(clock)` reads what changed after a clock — foreign keys
as the parent's `sync_id`, no local id, nothing local (a task's mail thread, a server
calendar's state) — and `apply_changes` merges another device's set in one transaction
with the triggers silenced: the newer clock wins a row, a tombstone deletes only what
was not changed after it, rows made on both sides before they met are matched by their
natural key (an account by its address, a tag by its name) and keep the smaller id,
and **an account is never removed by a merge**: its address is returned for the app to
ask. Rows and tombstones of a table this version does not sync (the compass's, from a
device still on 6.x) are ignored, and `area_id` neither travels nor is written: a 6.x
device sends it as an area's `sync_id`. Settings shared between devices (`settings::SHARED`: first name, density, accent…)
go through `sync_settings`; after a merge the window applies them to the engine and the
workflow too (automations, triage, OAuth), not only to the settings panel (7.9.0).

A conversation's queue travels in `thread_states` (7.9.0, `iris-store/src/queues.rs`):
threads are local, so a row names the mailbox by address and the thread by the
`Message-ID` of its newest message when the state was decided. Only decisions are
written (`remember_thread_queue`: by hand, a move, undo, a snooze, a reply sent); what
each device works out on its own (a new message reopening, a rule, a follow-up, a
snooze running out) is not, or the later fetch on one device undid there what was
decided on the other in between. The merge applies a row it takes to the thread that
holds the message (threads have no sync trigger, so nothing is sent back), unless that
thread holds newer mail from someone else; mail fetched later takes the row through
`Workflow::adopt_other_devices`, after the arrivals' reopening. The IMAP keywords
`$IrisWaiting` / `$IrisDone` still carry the queue to other clients where a folder keeps
them. `iris-peer` carries the sets between devices: the pairing
invite of a QR code, a session sealed with XChaCha20-Poly1305 under a key derived from
the invite's (BLAKE3), and the symmetric exchange of records, secrets and notes.

**Backups of one's own data** (4.12.0, `iris-store/src/backup.rs`,
`iris-app/src/backup.rs`). Mail comes back from its servers; calendars, events and
what is set beside them, task lists, tasks, goals and habits do not. Once a day (looked at a
minute after launch, then every hour) `back_up_personal` attaches a new file and copies
those tables (the calendar accounts and their calendars, events, deletions not sent, notes, colours, call links, invitation answers, task lists, tasks, goals, habits and their days) into it with `CREATE TABLE … AS SELECT`, in one transaction, with
an `about` row (schema version, time); the file is written as `.partial` and renamed.
They sit in `data/backups/personal-YYYY-MM-DD.db`, fourteen kept. `restore_personal`
empties the same tables children first and fills them parents first from the backup,
by the columns both sides have, in one transaction: a backup from an older schema
restores into a newer one, its missing columns taking their defaults (`area_id` is never
restored: a 6.x backup's areas are gone). What was there is
first kept as `before-restore-….db`. *Export for other apps* writes each own calendar
and the tasks as iCalendar (`iris_calendar::write`: events with their zone named by
`TZID`, rules, exceptions, changed occurrences and first reminder; tasks as `VTODO`
with their list as `CATEGORIES`).

---

## Sound (7.18.0)

Soundscapes made as they play, to work, rest or sleep to. Nothing is recorded and
nothing loops: every sample is synthesised.

- **`iris-sound`** is the engine: no dependency, no I/O, it fills buffers of interleaved
  stereo. Additive voices (pentatonic only, so no two can clash), resonant modes (taps),
  bubbles, coloured noise, state-variable filters, a ping-pong delay and an 8-line
  feedback-delay reverb whose input is high-passed at 200 Hz (its low modes rang on some
  bass notes, 23 dB over their level, measured). Fourteen sounds; a theme sets a profile
  (a ceiling on intensity, brightness, density of events, beat swell). The pad's two axes
  map to timing (free ↔ on a grid) and intensity (density, tempo, brightness). Every
  sound is trimmed to about −20 dBFS RMS (ASMR, sparse, to its peaks). The ASMR soundscape
  (`asmr.rs`) renders each gesture for headphones near the head: a spherical-head model
  (a Woodworth delay and a one-pole/one-zero head shadow per ear), the distance to each
  ear (the near-field level difference) and a close microphone's bass lift; its families
  play on two or three lanes side by side, each moving on to the family heard least
  recently, so that every family switched on is heard. Unit tests render every sound at
  the pad's corners and check every ASMR family plays.
- **The output** (`iris-app/src/sound.rs`, `player`): a `cpal` stream (WASAPI) on a
  thread of its own, `iris-sound`, the engine inside its callback, orders through an
  `mpsc` channel the callback empties without waiting. The thread, the stream and the
  engine exist only while sound plays: play opens the default output, pause fades for
  0.3 s and closes it. `cpal` 0.18 builds on the same `windows` 0.62 as the rest. Not on
  Android yet (the player answers that it cannot; the button is hidden): playing behind
  the screen there needs a foreground service.
- **The session clock**: a `slint::Timer` on the interface's thread, twice a second,
  only acting while sound plays: fades at a session's end, a break's bell (the fade
  stops at 12 %, the bell rings over it at the user's volume, then it stops), deep
  work's reminder, sleep darkening, the time of day. The settings (`Settings::sound`,
  per device, positions and levels per mille since the settings are `Eq`) are written a
  second after the last change, not at every move of the pad.
- **Windows's media controls** (`sound::media`): `ISystemMediaTransportControlsInterop::
  GetForWindow` on the main window's handle, from the first play on; Play and Pause from
  the flyout, the lock screen or the keyboard's media key come back through
  `ButtonPressed` (another thread) and take the same path as a click.
- **The card** (`screens/sound.slint`) is a `Popover` beside the headphones (in
  `SidebarFoot` and `NavRail`, through `Chrome.sound`), in `modal-open` and `close-top()`.
  The light round the pad on a change is a linear gradient under it, turning once (the
  software renderer draws no conic gradient); the wave in the headphones is the one loop
  of the interface, built only while sound plays.
- **The assistant**: `sound_status`, `sound_play`, `sound_stop` (`mcp/sound.rs`), on the
  same state as the card.
- **Cost**: the engine's buffers are about 0.9 MB, held only while it plays. CPU,
  measured on the same code compiled to WebAssembly (the prototype's bench, 48 kHz
  stereo): about 1 % of a core on average, 6 % at worst (Pulse, sixteenths); natively
  it is lower, not measured on this machine (no Windows SDK to link).
- **Why these sounds**: from the research written for it (no lyrics, slow onsets, no
  crescendos, dark timbres capped near 2.5 kHz, no isolated high notes, the 16 Hz boost
  off by default, nature sounds for breaks, closeness and movement for ASMR, slow pulses
  never at sleep). The interface describes what each option does, never a study.

## Running in the background

- **Sound** (7.18.0): the `iris-sound` thread exists only while sound plays, and keeps
  playing when the window closes to the tray; see [Sound](#sound-7180).
- **One Iris per session.** A named mutex (`Local\Iris.SingleInstance`) and event make a
  second launch hand over to the first: it leaves any `mailto:` for it, wakes it, and
  exits. Before this, a second process found the database locked and died silently, and
  the shortcut seemed to do nothing. `Local\` means one per signed-in user, not per
  machine.
- **The tray.** Closing the window keeps Iris running in the notification area; the only
  way out is Quit. The icon is polled on the main thread every 200 ms rather than through
  callbacks, because a callback from another thread may not touch the window. The unread
  count in its tooltip is rewritten only when it changes. Since 7.19.1 the count is not
  read there: the `unread-count` thread (`compter_les_non_lus` in `gui.rs`) checks
  `Store::writes` (SQLite's `total_changes()`) every 150 ms, counts again only when it
  moved, and leaves the figure in an atomic the poll reads. Counted on the UI thread five
  times a second, a pass over every message waited behind each bulk write for the one
  connection: the window stalled and the badge lagged during *Mark all as read*.
- **The taskbar badge** (7.5.0, `taskbar.rs`): the same unread count, fed by that 200 ms
  poll, set through `ITaskbarList3::SetOverlayIcon` on the UI thread, only when the
  count or the taskbar's mode changes. Since 7.6.0 it copies the badge Windows draws for
  packaged apps (which an app without a package identity cannot ask for): a neutral
  disc, light on a dark taskbar (`SystemUsesLightTheme`), the figures (99+ beyond) in
  Segoe UI Variable Text, regular, half the disc high and centred on their ink (7.8.1,
  measured beside a packaged app's), laid out by GDI at four times the size and smoothed
  from those samples; `apercu_badge` draws it on both taskbars. A window subclass catches `TaskbarButtonCreated` (Explorer restarted)
  to set it again; the bitmaps and the icon are freed at once.
- **A notification's click** (7.5.0, `notify.rs`): toasts are built as XML through the
  `windows` crate (it replaced `tauri-winrt-notification`, which could not set a launch
  argument) with protocol activation, `iris-mail:thread/12`, `event/<key>`, `task/<id>`,
  `habit/<id>`, `mail`: the only activation an app without a COM server gets whether it
  runs or not. The scheme is written under `HKCU\Software\Classes\iris-mail` at each GUI
  start (not under `IRIS_ROOT`), removed by `iris unregister`, and a toast carries the
  link only once it is registered. A second `iris.exe iris-mail:…` hands the link to the
  running one through the single-instance pending file (which carries `mailto:` or
  `iris-mail:` links, `take_pending`); a cold start gets it as `GuiOptions.open`. Ids are
  parsed strictly, since any web page can open such a link.
- **Start at login** writes one value under `Run`, passing `--tray`, and is switched in
  Settings.

## Updates and releases

- **The changelog is compiled in.** `CHANGELOG.md` is included in the binary and parsed
  by `crates/iris-app/src/changelog.rs`; the same file feeds the Changelog window, the
  GitHub release notes and the repository. A test fails if its first section is not the
  `Cargo.toml` version, or if the format breaks.
- **The updater is part of the core.** Iris asks GitHub for the latest release 8 seconds after launch and then every 6 hours —
  it can sit in the tray for weeks, so "at launch" would mean "never". Since 3.8.0 it
  reads no API. Each release carries `latest.json` (version, tag, installer name, size,
  SHA-256) and `latest.json.sig`, an Ed25519 signature made by the release workflow with
  the project's key (the `UPDATE_SIGNING_KEY` secret). Iris fetches both from
  `releases/latest/download/`, which the site serves outside the API's sixty calls an
  hour per address; a school or an office puts everyone behind one address. Iris checks
  the signature against the public key compiled in (`update::UPDATE_PUBLIC_KEY`), and
  then that the manifest holds together (the tag and installer named for its version, a
  real digest). The installer is downloaded only from this repository's release URLs and
  must match the manifest's size and digest; it runs silently and Inno Setup reopens
  Iris afterwards. A manifest that does not verify is an error, never a reason to try a
  weaker way. A latest release without a manifest can only be older than any build that
  reads them, so it offers nothing. A failed automatic check is shown only in Settings;
  being offline is not news.
- **CI** (`.github/workflows/ci.yml`): format and clippy with warnings denied, the test
  suite on Windows without the HTML engine (no GPU there), and a Windows release build
  kept as an artifact, and for a new version Android's APK. There is no macOS run since
  7.0: Iris targets Windows and Android. The test jobs build unit and integration tests
  only (`--lib --tests`, no examples, no doc-tests); a push that only
  touches `docs/`, a README or `CLAUDE.md` runs nothing, and a newer push to a pull
  request cancels the older run.
- **Release** (`.github/workflows/release.yml`) runs after every green CI on `main`. If
  the `Cargo.toml` version has no release yet, it reuses the CI binary, builds the
  installer, tags `vX.Y.Z` and publishes it with that version's changelog section.
  The same version twice publishes nothing. See [packaging/README.md](../packaging/README.md).

---

## Sorting: VIP, Office hours, Filer

Until 7.0 these three were WebAssembly plugins, run by a wasmtime sandbox
(`iris-plugins`) with an SDK of their own. They never acted: the sync announces new mail
with an empty list of ids, and the plugin host only looked at the first. 7.0 removed the
host, the SDK, the Modules window's plugin half and the `wasm32` release target, and
made the three part of Iris:

- **The decision** is pure, in `iris-rules::triage`: `Triage::is_vip` (a whole address,
  or an `@domain` matched with its `@`, case-insensitive), `OfficeHours::reopens_at`
  (the start of the next working hour, in UTC, Saturday and Sunday closed or not; an end
  not after the start works until midnight), `parse_filer` and `filer_destination`
  (`pattern -> Folder` or `→`, `#` comments, faulty lines skipped one by one; a
  case-insensitive substring of the subject or an attachment's name; the first line
  wins).
- **The action** is the sync's rules pass (`iris-sync/src/rules.rs`,
  `SyncEngine::apply_triage`), on the pass's new mail, right after the rules and in the
  same undo batch, through the workflow: VIP stars the newest message and sets the
  thread to do; Office hours snoozes it until the hours open, unless that time has
  already passed (mail seen only after the morning has nothing to wait for); Filer calls
  `Workflow::move_to_folder`, which never makes a folder. Each acts once per message,
  recorded in `rule_applications` as `iris:vip`, `iris:office-hours`, `iris:filer`.
- **The settings** are `Settings::triage` (`iris.toml`, this device's), given to the
  engine at start and at every change (`SyncEngine::set_triage`), shown in Settings'
  *Sorting* group (a phone page of its own). `Settings::migrate_plugins` reads the old
  `<data>/plugins/{vip,office-hours,filer}/settings.toml` once, keeps what is already set,
  and removes that folder.

The rules people write themselves stay in their window (*Settings › Rules*, the former
Modules window).

Google and Microsoft accounts go through the system browser, never an embedded window:
one must see one's provider's address bar to know who is being given the password. The
client identifier is not in the binary — a secret handed to everyone is not one — it is
set in `iris.toml`, and its absence is stated plainly rather than disguised as an
authentication failure.

---

## An AI assistant (MCP, 7.13.0)

An assistant starts `iris mcp` and speaks the Model Context Protocol (revision
2025-06-18, older ones accepted) on its standard input and output, one JSON-RPC message
per line. The tools are answered by the Iris that is running, not by that process:

```
  assistant ──stdio──▶ iris mcp (bridge) ──TCP 127.0.0.1, token──▶ Iris (window)
                                                                  └ mcp::IrisTools
                                                                    store · workflow
                                                                    outbox · vault
```

- **Why the running Iris.** Tantivy's writer lock keeps the search index to one
  process, the sync engine writes the database, and a send goes through the outbox the
  window shows. Inside, a tool goes through the same `Store`, `Workflow`, `SendService`
  and `Vault` as a click: mail changes are journalled to IMAP and undoable, calendar
  edits are marked dirty for CalDAV, and the screen follows (`workspace-changed` for the
  place shown, the bus for the mail).
- **The bridge** (`mcp::bridge`) reads `cache/mcp-endpoint.json` (port, token, pid),
  connects, sends the token as its first line and relays bytes both ways. Iris not
  running: it starts `iris --tray` detached and waits up to 22 s (assistants give a server
  30 s to answer, then report a timeout and never read why; 7.16.1). The setting off: it
  serves MCP itself with one tool, `iris_status`, that says where to turn it on. It
  runs before the log is installed (installing it would rotate the running Iris's log)
  and writes nothing but the protocol to its standard output. It first puts back
  `SystemRoot` (from `windir`, else the system drive's `Windows`, holding `System32`)
  when its parent left it out: Winsock cannot start without it, and every `connect`
  failed while the same command in a terminal worked (the Claude app's Claude Code,
  7.20.0). Its unavailable answer names the last connect error, and `iris_status` tries
  again at each call.
- **Inside an app package (7.20.1).** The Claude app is packaged (MSIX): the programs it
  starts, `iris mcp` among them, carry its identity, and Windows gives them a copy of
  `%LOCALAPPDATA%` (`Packages\<family>\LocalCache\Local`) that hides the real files
  once written. An Iris a bridge had started there wrote its endpoint into that copy;
  gone, it left every later bridge knocking at its dead port. So the server also writes
  the endpoint to the credential store (`KeyringStore("Iris")`, entry
  `__iris_mcp_endpoint__`, removed at stop when its `pid` is ours), which packages do
  not virtualise; the bridge tries it first, then the file. A bridge inside a package
  (`GetCurrentPackageFullName`) does not start Iris: its writes would stay in the copy.
- **The server** (`mcp::Running`) is a `std::net::TcpListener` on 127.0.0.1, port chosen
  by the system, one thread per connection, started and stopped by
  `settings.mcp_enabled` (*Settings › System*). A new random 32-byte token each start;
  a connection that does not send it within 10 s, or sends a wrong one, is shut (the
  listener keeps a copy of each socket, so dropping it was not enough). Stopping removes
  the endpoint file only when its `pid` is this process's, and shuts every connection.
  The state goes to the status bar's dot (`mcp-state`, 7.20.0): off, none; could not
  start, red; listening with no assistant, orange; an assistant past its token, green
  (`CONNECTES`, counted per connection). Tools that wait on the network (a body to
  download, a send) block their own thread on the application's runtime: `serve` runs
  each `tools/call` on a thread of its own (answers share one locked writer), so a slow
  call never holds up `ping`, `tools/list` or the next call, and a body download gives
  up after 25 s (7.16.1).
- **The protocol** (`iris-mcp`) knows nothing of Iris: `initialize`, `ping`,
  `tools/list`, `tools/call`, empty `resources/*` and `prompts/list`, batches, and
  notifications answered with nothing. A tool's failure is a result with `isError`, so
  the AI reads it and corrects its call; only a malformed request is a JSON-RPC error.
  Every tool carries `readOnlyHint` / `destructiveHint`, which clients use to ask first.
- **The tools**, by place (`mcp/mail.rs`, `calendar.rs`, `tasks.rs`, `notes.rs`), with
  `iris_overview` for the day. Times are local ISO 8601 both ways (`mcp/time.rs`).
  `notes_syntax` returns the notes' whole syntax, written from the parser, so an AI
  writes notes Iris renders. `tasks_recap` (read, 7.14.0) is what was done over a
  period: tasks completed by day and list (archived ones included), goals reached,
  archived and logged, milestones ticked, each habit's days and streaks; nothing in
  the app shows it. `goals_archive` archives or restores a goal; `goals_list` and
  `tasks_list` leave the archived out unless `include_archived`. `boards_read`,
  `boards_add` and `boards_update` (destructive: it deletes) work on whiteboards
  (7.15.0).
- Not on Android (`#[cfg(not(target_os = "android"))]`): the module, the bridge and the
  settings' rows (`mcp-available`).

## Privacy

- Remote images blocked by default; merely loading them tells the sender when the
  message was read and from which IP address.
- Tracking pixels told apart from legitimate images by their dimensions, style or domain
  — confusing the two would make the warning useless.
- HTML sanitised before rendering: no script, no form, no external resource.
- Secrets in the system keychain, with a fallback to an Argon2id + XChaCha20-Poly1305
  vault. The type that carries them never displays its content, not even in debug
  output.
- Network traffic beyond the mail servers: the calendars the user subscribes to, and
  GitHub for the latest release, a request that carries nothing about mail or accounts.
  Once a device is paired: an mDNS announce of a random device id on the local
  network, and the exchanges with paired devices, sealed with a key only they hold.
- The assistant's server (off by default) listens on the loopback only and answers a
  connection only after it sends the token written in the user's own profile.
- No telemetry.

---

## Documentation

- [Design specification](superpowers/specs/2026-09-13-iris-design.md) — the original
  decisions and their reasons, and what changed since.
- [Implementation plan](PLAN.md) — epics and stories, with their status.
- [Comparison](COMPARISON.md) — Iris beside the clients people arrive from.
- [Packaging](../packaging/README.md) — the installer, and what it keeps.
- [Changelog](../CHANGELOG.md) — what users got, version by version.

## Licence

MIT or Apache-2.0, at your option. The Inter font carried for the notes
(`crates/iris-ui/ui/theme/fonts`) is under the SIL Open Font License 1.1, its text beside it.
