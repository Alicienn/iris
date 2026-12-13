# Iris — Implementation plan

Reference: [design specification](superpowers/specs/2026-09-13-iris-design.md).

Order imposed by the dependencies: the contract, then the kernel, then the data, then
the domain, then the network, then the presentation. A story is done when it compiles,
its tests pass, and it is committed.

**Test convention**: each crate keeps its unit tests in `src/` and its integration
tests in `tests/`. No test depends on the network; protocols are tested against
in-memory simulated servers.

---

## E0 — Foundations

- [x] **S0.1** Git repository, `.gitignore`, specification, plan.
- [x] **S0.2** Cargo workspace, build profiles, shared lints.
- [x] **S0.3** Check access to the package registry and to the heavy dependencies.

## E1 — `iris-types`: the shared contract

- [x] **S1.1** Typed identifiers (`AccountId`, `MessageId`, `ThreadId`, `FolderId`, `BlobId`).
- [x] **S1.2** Address, headers, message envelope, flags.
- [x] **S1.3** Workflow states and legal transitions.
- [x] **S1.4** Common error type and conversions.

## E2 — `iris-kernel`: modular kernel

- [x] **S2.1** Typed, multi-subscriber, asynchronous event bus.
- [x] **S2.2** Time-based coalescing of diffs (16 ms window).
- [x] **S2.3** Module registry and lifecycle (`init` / `start` / `stop`).
- [x] **S2.4** Capabilities: declaration, grant, refusal.
- [x] **S2.5** Typed, reloadable configuration.

## E3 — `iris-store`: metadata

- [x] **S3.1** SQLite opened in WAL mode, performance settings, versioned migrations.
- [x] **S3.2** Schema: accounts, folders, messages, threads, states, known correspondents.
- [x] **S3.3** Cursor (keyset) pagination on the main list.
- [x] **S3.4** Idempotent operation journal: write, read, acknowledge.
- [x] **S3.5** Synthetic data set and measurement on 1 M messages.

## E4 — `iris-blobs`: bodies and attachments

- [x] **S4.1** zstd-compressed write and read, addressed by identifier.
- [x] **S4.2** Size-bounded LRU cache, eviction, statistics.

## E5 — `iris-index`: full-text search

- [x] **S5.1** Tantivy schema, incremental writer, commit.
- [x] **S5.2** Queries, pagination, match highlighting.

## E6 — `iris-mime`: message parsing

- [x] **S6.1** MIME parsing: envelope, parts, attachments, encodings.
- [x] **S6.2** HTML sanitising: scripts, forms and external resources removed.
- [x] **S6.3** Detection of tracking pixels and known trackers.
- [x] **S6.4** Unsubscribe extraction (RFC 2369 and RFC 8058).

## E7 — `iris-thread`: grouping into threads

- [x] **S7.1** JWZ algorithm on `Message-ID`, `In-Reply-To`, `References`.
- [x] **S7.2** Fallback on normalised subject within a time window.
- [x] **S7.3** Cross-account joining, opt-in.

## E8 — `iris-workflow`: state machine

- [x] **S8.1** Manual transitions with an undo stack.
- [x] **S8.2** Automatic transitions, each one switchable.
- [x] **S8.3** Snooze and follow-up when due.

## E9 — `iris-rules`: rules engine

- [x] **S9.1** Rule model: conditions, actions, order, stop.
- [x] **S9.2** Evaluation against a message.
- [x] **S9.3** Dry run over the history, with a sample.

## E10 — `iris-search`: query language

- [x] **S10.1** Lexing and parsing (`from:`, `has:`, `older_than:`, `state:`, free text).
- [x] **S10.2** Planning: what goes to the store, what goes to the index.
- [x] **S10.3** Pinned searches as persistent views.

## E11 — `iris-discover`: automatic configuration

- [x] **S11.1** Mozilla ISPDB and the domain's autoconfig.
- [x] **S11.2** SRV records, then MX, then probing of the usual ports.
- [x] **S11.3** Guided manual fallback and validation of the configuration.

## E12 — `iris-secrets`

- [x] **S12.1** OS keychain.
- [x] **S12.2** Encrypted fallback (Argon2 + AEAD).

## E13 — Protocols

- [x] **S13.1** IMAP client: connection, capabilities, select, header fetch.
- [x] **S13.2** IDLE, CONDSTORE, QRESYNC with a `UIDVALIDITY` fallback.
- [x] **S13.3** Bounded connection pool, per-server quotas.
- [x] **S13.4** SMTP: sending, authentication, error handling.
- [x] **S13.5** Google and Microsoft OAuth2, token refresh.

## E14 — `iris-sync`: orchestration

- [x] **S14.1** Scheduler by account priority.
- [x] **S14.2** IDLE assignment and adaptive polling.
- [x] **S14.3** Incremental reconciliation and divergence detection.
- [x] **S14.4** Operation journal replay and conflict resolution.

## E15 — `iris-viewmodel`

- [x] **S15.1** Row window, prefetch, targeted invalidation.
- [x] **S15.2** State selectors and diffs for the interface.
- [x] **S15.3** User actions: immediate local application, journalling.

## E16 — `iris-theme`

- [x] **S16.1** Token schema and TOML loading.
- [x] **S16.2** The three shipped themes: `mono`, `ice`, `sand`.
- [x] **S16.3** Hot reload by watching files.

## E17 — Plugins

- [x] **S17.1** Versioned WIT contract.
- [x] **S17.2** wasmtime host, permissions, CPU and memory quotas.
- [x] **S17.3** Example plugin and end-to-end tests.

## E18 — `iris-ui`: Slint interface

- [x] **S18.1** Three-column shell, theme tokens anchored.
- [x] **S18.2** Sidebar: unified, pinned, groups, account search.
- [x] **S18.3** Virtualised list fed by the row window.
- [x] **S18.4** Conversation view and collapsed threads.
- [x] **S18.5** Command palette.
- [x] **S18.6** Inline reply and sending with a 10 s undo.
- [x] **S18.7** Glass material: blur, edges, grain.

## E19 — `iris-htmlview`: body rendering

- [x] **S19.1** `HtmlRenderer` trait and a rich-text fallback implementation.
- [x] **S19.2** Blitz engine, off-screen rendering into an image.

## E20 — `iris-app`

- [x] **S20.1** Module assembly, configuration, entry points.
- [x] **S20.2** Adding an account end to end.
- [x] **S20.3** Performance measurements against the specification's budgets.

---

## E21 — Keeping the specification's promises

The foundation is complete, but three chains stop before their last link: bodies are
never downloaded, nothing is indexed, and replying sends nothing. Until they are
closed, reading, search and the workflow only work in theory.

- [x] **S21.1** Indexing during sync, then re-indexing when the body arrives.
- [x] **S21.2** Body downloaded on open, cached and attached.
- [x] **S21.3** Sending a reply: composition, send queue, move to Waiting.
- [x] **S21.4** Waking due snoozes and follow-ups, in the background loop.
- [x] **S21.5** Search from the interface, wired to the planner.

## E22 — The missing screens

- [x] **S22.1** Manual account configuration, when discovery fails.
- [x] **S22.2** Settings: theme, density, workflow automations.
- [x] **S22.3** Suspended accounts: reported and resumed.

## E23 — What is built but nobody reaches

An audit of the application layer reveals four complete, tested chains that are never
called from the interface. These are not design gaps: the code exists and works, but
nothing invokes it. An unreachable feature costs the same as a missing one, and lies
about what the application can do on top.

Two of them touch requirements set from the start: Google support, and "everything is a
module".

- [x] **S23.1** Plugins run: loaded at startup, subscribed to the bus, their commands in
      the palette.
- [x] **S23.2** Google and Microsoft OAuth from the add-account screen.
- [x] **S23.3** Attachments: recorded on download, listed, savable.
- [x] **S23.4** Per-account counters in the sidebar.
- [x] **S23.5** Sync status, visible while it happens.
- [x] **S23.6** The comments that became wrong once the screens existed.

## E24 — Software, not a prototype

Two reservations raised at the end of E23 still hold, and one of them is embarrassing:
Slint was chosen over Makepad **partly for its accessibility**, and no element of the
interface declares a role. The argument was right; not using it makes it hollow.

The two go together: Slint's headless test harness finds elements by their
accessibility label. Writing interface tests therefore forces the interface to be
accessible, and accessibility stops being an intention.

- [x] **S24.1** Accessibility roles and labels on everything clickable.
- [x] **S24.2** Headless interface tests, driving the real window.
- [x] **S24.3** Continuous integration: build, tests, format and lint.

## E25 — Foundations: the engines nobody was calling

An audit of what the application actually invokes found three crates entirely
unwired, and two of them duplicating logic that was live elsewhere. A feature that
cannot be reached costs as much as one that does not exist, and lies about what the
application can do on top.

- [x] **S25.1** One state machine: undo, snooze and follow-ups in a single engine.
- [x] **S25.2** Rules: stored, run on arrival, and simulated before they are trusted.
- [x] **S25.3** Subject-based regrouping, opt-in and bounded.

## E26 — English, and the screens for the modules

- [x] **S26.1** Everything the user reads, in English: interface, palette, status bar,
      command line, doctor report, log lines, error messages, dates.
- [x] **S26.2** A modules screen: rules read as sentences, plugins with their powers.
- [x] **S26.3** Compose: a new message, not only a reply.
- [x] **S26.4** More themes, and a picker that shows them.

## E27 — What only an installed copy can do

Three capabilities Windows grants through the registry and a Start Menu shortcut, and
withholds from a loose executable. They are grouped because they share a prerequisite:
an installer. Until one exists, none of them can be built and tested honestly.

The ordering below is by how often the absence is felt, not by effort.

- [x] **S27.1** `mailto:` links. Registering under `SOFTWARE\Clients\Mail`,
      `RegisteredApplications` and the `Capabilities` key so Windows offers Iris as a
      default mail client. Without it, an address clicked in a browser can never open
      Iris — the most visible gap of the three.
- [x] **S27.2** System notifications. Windows toasts require an `AppUserModelID`
      declared by a Start Menu shortcut; without one, nothing appears, or it appears
      under a generic host name. "New mail has arrived" is the whole point of a client
      that syncs in the background, so this decides whether background sync is worth
      having.
- [x] **S27.3** Start at login, as a setting rather than an installer checkbox. The
      installer registers the possibility; **the switch lives in Settings**, next to
      the other automations, because starting itself is something the application does
      on its own and every one of those is switchable in one place.

Prerequisite, not a story of its own: an installer (Inno Setup produces a single
`.exe`; WiX produces an `.msi` for managed deployment). Two things it will not fix —
SmartScreen, which only a signing certificate silences, and portability: Iris keeps
its data in `%APPDATA%\Iris`, so a copy on a USB stick still leaves traces. A portable
mode that keeps the database beside the binary is a separate, small piece of work.

## E28 — What sixteen screenshots showed

An epic written from a user's own list rather than from a plan. Half of it turned out
to be one cause with many faces, which is the usual shape of a bug report: people
describe symptoms, and the symptoms are further apart than the fault.

- [x] **S28.1** An opaque ground for anything that floats. Every `surface` token is a
      white wash at three to nine percent — right on our own backdrop, invisible over
      the application. The context menu, the tooltips and the settings panel were all
      the same mistake, and there are now `panel` and `panel-high`, mixed from each
      theme's own two colours so they stay right in both directions.
- [x] **S28.2** Icons instead of characters. "◆▣◉⏱" exist in Unicode and in almost no
      interface font: a starred thread showed a lozenge because that is the one Inter
      carries, and an attachment showed an empty box. Also the last two "✕" glyphs and
      a gear that looks like a gear.
- [x] **S28.3** The grain tiles. `image-fit: preserve` centres what it cannot fill, so
      a 64-pixel texture drew one square in the middle of every empty panel — the grey
      patch that hovered above "Nothing to do".
- [x] **S28.4** A Delete that deletes, and errors that reach the user. Moving mail that
      is already in the bin produces nothing to send, so the action reported
      "unchanged" and the button appeared dead; and a failed action was a log line in a
      build with no console.
- [x] **S28.5** The bin is not work to do. 485 of 740 messages were in Trash and every
      one of them was in the queue. Schema 4 clears the backlog, ingest stops it coming
      back, and a thread with one message deleted and a reply in the inbox stays.
- [x] **S28.6** Remote images, end to end. No image had ever rendered — Blitz fetches
      through a `NetProvider` and none was installed, so the button under "N images
      blocked" had nowhere to go. There is one now: `data:` with no network, HTTPS only
      for a message the reader has unblocked, once, no redirects, capped at 8 MB.
- [x] **S28.7** An account is reachable from its own row. Right-click for sync,
      password, servers, pin, disable, remove — changing a password used to require the
      mailbox to fail first so the warning marker would appear. Editing rewrites the
      account in place, because deleting and recreating would cost the user their
      mailbox history over a hostname typo.
- [x] **S28.8** Counts shorten to 1.2k and 1.24M with the exact figure on hover, the
      collapse chevron stays in its column, the density chips match the queue tabs, and
      "After N days" is a row rather than a box the height of the panel.

## E29 — Folders, batches, and the system

- [x] **S29.1** A log on disk. A release build has no console and aborts on panic: a
      crash left one event-viewer line saying `0xc0000409` at an offset in a stripped
      binary. Everything tracing produces now goes to a rotated file, a panic hook
      writes the message and backtrace straight to it, and the release profile keeps
      its symbol table so the backtrace has names in it.
- [x] **S29.2** HTML signatures show their logo. The logo is not a web address — it is
      a part of the message, referenced by `cid:`. Nothing could fetch it because there
      was nothing to fetch. The parser keeps those parts and they go back into the body
      as data: URLs before rendering.
- [x] **S29.3** Bulk selection. A marked set beside the current thread, never folded
      into it: the current row decides what the reading pane shows, the marked set
      decides what the next action hits. Extending only ever adds.
- [x] **S29.4** Folders as one set across every mailbox. A folder is a name, not a
      place; creating one creates it everywhere, through the operation journal; picking
      an account *and* a folder crosses the two.
- [x] **S29.5** A tray icon. Left click restores, right click offers open or quit,
      hover gives the unread count. It is what makes closing the window reversible, and
      therefore what makes background sync honest.
- [x] **S29.6** E27, all three. `mailto:` needs three registry entries agreeing, not
      one. Notifications are real toasts under Iris's own AppUserModelID, which means
      an installed copy — the workaround is to borrow PowerShell's identity, and a
      notification that lies about its sender is worse than none. Start at login writes
      one value under `Run` and passes `--tray`.
- [x] **S29.7** An installer. Inno Setup, no elevation, everything in the user's
      profile. The Start Menu shortcut carries the AppUserModelID, which is the one
      line that makes notifications exist. Uninstalling removes the cache and keeps the
      mail.
- [x] **S29.8** A module browser and per-module settings. Install from a folder with no
      network at all, or from an HTTPS catalogue whose address is a setting with no
      default. Permissions above the install button, never behind it.
- [x] **S29.9** The build directory had reached 188 GB and filled the disk, which is
      what took the application down. Line tables only in dev, no debug info for
      dependencies, and free space in `iris doctor`.

## E30 — Releases that reach people (0.2.0)

- [x] **S30.1** A changelog written for users, compiled into the binary, shown from the
      status bar. A test ties its first section to the `Cargo.toml` version.
- [x] **S30.2** Updates from GitHub releases: checked at launch and every six hours,
      verified by size and SHA-256, installed silently in one click.
- [x] **S30.3** Publishing is a push: a green CI on `main` with a new version builds the
      installer, tags it and releases it with its changelog section.

## E31 — A window five times lighter (0.3.0)

- [x] **S31.1** Slint's software renderer instead of OpenGL: 38.5 MB against 209.7 MB
      for the same window.
- [x] **S31.2** Message bodies laid out once by Blitz and painted on the CPU in tiles, at
      the width shown. No GPU device of our own, never one image the height of the
      message.
- [x] **S31.3** Memory given back while Iris waits in the tray.
- [x] **S31.4** One Iris per session: a second launch hands over to the first.
- [x] **S31.5** One click reaches its field, and no shortcut reaches the mail behind an
      open window — each rule with a scenario in `saisie.rs`.

## E32 — A calendar beside the mail (0.3.0, 0.4.0)

- [x] **S32.1** `iris-calendar`: iCalendar reading, recurrence in the event's own zone,
      month and week layout, subscription links.
- [x] **S32.2** Local calendar, events that repeat and remind (schema 9).
- [x] **S32.3** Subscriptions by link, re-read every half hour.
- [x] **S32.4** An invitation opened from a message goes into the calendar, and its
      updates and cancellations modify the same event.
- [x] **S32.5** A right-click menu on calendars; dates picked in a small month.

## E33 — Tasks (0.5.0)

- [x] **S33.1** `iris-tasks`: one-line entry in English or French, due dates in words.
- [x] **S33.2** Lists, steps, notes, due dates and reminders (schema 10).
- [x] **S33.3** Today: tasks due or late, today's events, conversations still to do.
- [x] **S33.4** A conversation becomes a task that opens the message again.

## E34 — Undo a send, and notes on events (0.6.0)

- [x] **S34.1** Sending closes the window at once; a notice offers the undo and brings the
      message back as it was. The delay is a setting, 5 s by default.
- [x] **S34.2** Personal notes on any event, subscribed calendars included, kept apart
      from the event so a refresh cannot erase them (schema 11).
- [x] **S34.3** A colour per calendar.
- [x] **S34.4** Conversations in Done can be deleted.

## E35 — Tags for the mailboxes, calendars of one's own (0.7.0)

- [x] **S35.1** Tags on one's own mailboxes: made, renamed, recoloured in their window,
      ticked from an account's right-click menu with a search that can create one
      (schema 12). The accounts column groups by tag.
- [x] **S35.2** Local calendars besides Personal, each event put in the one chosen.

## E36 — Drafts, and tasks one can carry (0.8.0)

- [x] **S36.1** The software renderer selected where the window opens, not only for the
      memory command: 55 MB instead of 161 MB with OpenGL.
- [x] **S36.2** Save draft to the account's Drafts folder, kept locally if the server
      refuses; closing a started message asks.
- [x] **S36.3** Tasks dragged onto a list or Today; the add line at the bottom; priority
      as a tag; checked tasks stay struck through where they were checked.

## E37 — Home, and a way back (1.0.0)

- [x] **S37.1** A Home screen behind the name in the title bar: greeting, a quote, four
      figures, the tasks coming up and the week's events, each leading to its place.
      Opens first unless switched off in Settings.
- [x] **S37.2** Back and forward between the places visited: the mouse's own buttons,
      two arrows beside the window buttons, Alt+Left and Alt+Right.
- [x] **S37.3** Tags fold, show their mailboxes' mail on a click, and keep the order
      they are dragged into (schema 13). Grouping by tag is on by default.
- [x] **S37.4** Tasks added from an event, due when it starts, kept if its calendar goes.
- [x] **S37.5** One look for the three side columns; square corners where a panel meets
      the window, no straight line through a rounded one; one-line fields that keep
      one line's height; compact rows of two lines that fit.
- [x] **S37.6** A task deleted from its panel comes back with Ctrl+Z; the calendar opens
      on the week, or on the view last chosen.

## E38 — Designed first, then built (1.1.0)

Screens are now drawn as a mockup before they are written in Slint, restricted to what
the software renderer can draw, and the port is compared with the mockup side by side.
The mockups are a working tool and stay out of the repository.

- [x] **S38.1** Home redrawn: a dial of the day (the 24 hours round the Iris mark,
      today's events as arcs, the present), one sentence on what is waiting, and mail,
      today and tasks on one plate. A conversation opens from Home.
- [x] **S38.2** `ui/kit.slint`: buttons, links, column headers, checks, avatars and
      priority tags drawn once, with their states.
- [x] **S38.3** Icons stroked with round caps and joins.

## E39 — One set of parts for every screen (2.0.0)

Ten kinds of buttons, five checks, five section titles, four side-column rows and seven
window frames had grown screen by screen. They are now one set, in layers, and every
screen is drawn again from an approved mockup with it.

- [x] **S39.1** Interface files in layer folders (theme, base, controls, lists, layout,
      shell, screens), imported through `@iris`.
- [x] **S39.2** The shared parts: text styles, atoms, one `Button`, `Segmented`,
      `QueueTabs`, `Pill`, `Check`, `NavItem`, list rows, frames, `Modal`, `Popover`.
- [x] **S39.3** One `Modal` for every window (settings, modules, changelog, account,
      folders, calendars, tasks, signature, source).
- [x] **S39.4** Home v3: the day in a sentence, the next three things, three ways out.
- [x] **S39.5** Tasks v2: the day and its calendar above the list, the day's progress,
      the tokens understood while typing, a panel of properties, the week's work.
- [x] **S39.6** Calendar v1: a range title, one view switch, today in red, the hour of
      now, an event's card beside it.
- [x] **S39.7** Mail v2: folders under the accounts, the queues as the list's title,
      rows of two lines, a named toolbar, a one-line reply.

## E40 — The web edition, brought home (3.x)

An interactive web edition of Iris, with sample data, served as the design reference;
the application is brought to it screen by screen.

- [x] **S40.1** Two themes, light and dark, with the reference's colours, sizes and
      radii; the appearance follows Windows by default. User themes and glass removed.
- [x] **S40.2** The rail on the left: the Iris mark for Home, Mail, Calendar and Tasks
      with their counts, search and settings at its foot; a thin strip for the window.
- [x] **S40.3** Home as in the reference: the day in a sentence, the one thing next,
      three ways in; the greeting takes the first name set in the settings.
- [x] **S40.4** Mail as in the reference (3.1.0): outlined New message, tags with their
      colour and count, the last sync at the column's foot; the queues and filters as
      pills; flat rows with Done, Snooze and Archive on hover; a toolbar with Snooze
      until when, Waiting, full-screen reading and More; each message on a framed card
      up to 900 px wide, its attachments as file cards. No summary or other AI feature.
- [x] **S40.5** Calendar as in the reference (3.2.0): outlined New event, a click on a
      free slot creates the event in place, tinted translucent events, overlaps side by
      side, the week tinted in the small month, what is left of today.
- [x] **S40.6** Goals as in the reference (3.3.0): a target or milestones by a date,
      their pace and chart, a log kept by hand, steps as tasks, time blocked weekly in
      the calendar, nudges on Today. Nothing counted automatically.
- [x] **S40.7** Task timing as in the reference (3.4.0): how long a task takes, Later
      with how often it was put off and a question at three, a free slot found in the
      day and booked in the calendar.
- [x] **S40.8** The last gaps with the reference (3.5.0): the mail list cut into days,
      a goal's log behind a switch when the page is narrow; and an account added from a
      configuration profile (`.mobileconfig`).
- [x] **S40.9** A calendar one can move things in (3.6.0): events dragged and
      stretched by quarter hours, today's tasks without an hour dragged onto the week,
      a task's slot carrying the task with it.
- [x] **S40.10** Goals changed where they stand, tasks that come back, the week in
      review (3.7.0): a goal renamed by its title and edited with the pencil, repeating
      tasks (migration 15), *This week* in Tasks.
- [x] **S40.11** Updates behind a shared address (3.7.1): the check falls back to the
      release page when the API's hourly limit turns it away.
- [x] **S40.12** Signed updates (3.8.0): a manifest signed with the project's Ed25519
      key beside each installer, read from the site instead of the API; the unsigned
      fallbacks removed. Memory remeasured after the redesign: 44 MB, window open.
- [x] **S40.13** What was seen in use (3.8.1): clicks and paint no longer reach the mail
      under the other workspaces, the event card and a dropped task placed with the
      grid's scroll counted, *Still today* removed.
- [x] **S40.14** An event's menu (3.9.0): right-click to open, edit, delete, or give it
      a colour of its own that outlives a subscription's refresh (migration 16).
- [x] **S40.15** Sync that never hangs (3.9.1): a time limit on reaching a server and
      on each account's pass, and the accounts synced side by side.
- [x] **S40.16** Mail that says where it is (3.10.0): the folder in the reading header,
      invitations as a banner over their message, search pills and results by date, a
      deleted conversation gone from the results.
- [x] **S40.17** Accessibility of what 3.x added (3.10.1): named combo boxes in the task
      details, the pace chart and the folder said in words, how an event moves told,
      and *To plan* usable without a mouse (its clock button and default action book
      the first free time).
- [x] **S40.18** What the other clients have (3.11.0): answering an invitation (iTIP
      REPLY), sending later with a Scheduled list, sorting the list, Ctrl+Z in the
      calendar (migration 17).
- [x] **S40.19** Accounts (3.12.0): browser sign-in with an OAuth client set in
      Settings (Google's secret sent), aliases to send as (migration 18), a profile's
      account chosen among several, app passwords accepted for Gmail and Outlook.
- [x] **S40.20** Fixes (3.12.1): table rows in a body wrap (an unwrapped layout table
      made a card over 32,767 px wide and the software renderer aborted on its rounded
      corner), the invitation's answer buttons laid out in a row of their own, the
      window opened maximised.
- [x] **S40.21** Cozier and quicker (3.14.0): words selected and copied in both kinds
      of body, inbox zero with its streak, a task's length asked after a quick add,
      Tonight in Later, `?` for the keys, every folder named over "Inbox +2", tasks as
      cards in a centred column with floating, shorter details (no Goal field), larger
      radii and one-time entrance animations.
- [x] **S40.22** Several drafts, video calls, Google (3.14.0): messages minimised to
      bars at the foot of the window and kept on disk, reopened rising and growing at
      once; video call links on events (migration 19, found in invitations) with Join
      on the card and Home; Continue with Google; recipients over Send and Reply all;
      a tag's "!"; a manual sync said in the status bar; the palette filled and
      filtered (its query never reached Rust); an event stretched live with the week
      laid out again; the goal page compacted, its title kept on leaving the field;
      IPv4 first, 8 s an address, for Gmail on networks with dead IPv6; Slint 1.18;
      visual fixes (today's disc, key caps, the folded column, Home's line, the
      changelog's wrapping).
- [x] **S40.23** Motion and order (3.15.0): the tick drawn before it is said (300 ms,
      tasks, steps, milestones), the title struck through as it goes, a new task
      sliding in with a halo, the star's bounce, the queue tabs' sliding plate, the
      progress bars filling, the now point's single pulse, a dropped event's bounce;
      three shadow heights; our own thin scroll bar; tasks reordered by dragging
      (`set_task_positions`, the order given after the hour within a day); Send and
      Reply all laid out again.

## E41 — After Apple's own apps (4.0.0)

An HTML mockup in the style of Apple's Mail, Calendar and Reminders, with a Windows
variant, brought into the application.

- [x] **S41.1** The window chrome: each place's side column with the four-place
      switcher, back and forward at its top, settings and the palette at its foot; a
      52 px toolbar over the content; the Mac's lights or Windows' buttons, chosen in
      the settings. The rail and the title strip removed.
- [x] **S41.2** Apple's palette in both themes, segmented controls on a grey well,
      round blue checks, blue selections with white text in every side column.
- [x] **S41.3** Mail: one toolbar for the queues, the actions and search; rows with a
      blue plate when selected and an inset hairline; messages without frames.
- [x] **S41.4** Calendar: today on a red disc, the time in a red capsule, events pale
      with a coloured edge. Tasks: tiles for the four views, the title in the list's
      colour with its count, a white page.
- [x] **S41.5** Home as widgets: up next, a goal, today's tasks, mail to answer, the week.
- [x] **S41.6** A pass against the mockup, screen by screen and in both themes: one
      section title row, Mac push buttons, white fields, our own check box, pop-up
      button and stepper in place of the style's, grouped settings with switches,
      scroll bars that fade, a `group` colour for inset plates.
- [x] **S41.7** Closer still (4.1.0): rounded window corners on Windows 11, a
      message's recipients in its header (`StoredMessage::recipients_json`), calendars
      and lists as the mockup draws them, the account filter behind a magnifier, the
      week card and the day strip removed from Tasks; starring no longer re-renders
      the open message (its signature ignores the read, star and answered flags).
- [x] **S41.8** Home, Calendar and Tasks laid flush with the window as the mail is
      (4.1.1): the pixel's inset kept from the old frame showed as a pale border.
- [x] **S41.10** The column's foot (settings, search) in the status bar's stretch under
      it, on the window's edge (4.2.0); the header's line across the pane; events
      rounded all round (their bar inset); subjects regular; no search on Home.
- [x] **S41.9** Home tells the truth (4.2.0): To answer counts every To do
      conversation, every mailbox is listed (`home-accounts`, unfolded) with its
      failure in red, faces by sender, tomorrow's first event when today is done.
- [x] **S41.11** Settings as the mockup's page (4.3.0): beside the side column, groups
      of rows each led by a coloured tile, switches and pop-ups at the right; an accent
      colour among eight, over the theme, light and dark.
- [x] **S41.12** A new mark (4.4.0), chosen among six proposals: "Trio", three arcs
      (mail blue, calendar red, tasks orange) round a pupil, on a white plate; in
      `iris.ico` (16 to 256 px: the executable, the installer, the notification
      area), the README and the side column's badge.
- [x] **S41.13** Mail that tells the truth (4.4.1): Google accounts sign in (the IMAP
      greeting is read before `AUTHENTICATE XOAUTH2`), a message binned on another
      device leaves Inbox at the next pass, not the next deletion scan, and a sync
      failure is written to the log.
- [x] **S41.14** Each message leaves through its own mailbox (4.5.0):
      `sending::AccountMailer` picks the account from the `From` (its address or one
      of its aliases) and signs in to its SMTP server with its password or, for Google
      and Microsoft, `XOAUTH2`. Before, everything went through the first enabled
      mailbox. Sent messages are filed in their mailbox's Sent folder (they never
      were); Gmail's is left to Gmail, which files one itself.
- [x] **S41.15** A first Gmail sync that does not freeze the window (4.5.1): the
      view model folds the diffs waiting into one and answers with one snapshot; the
      copies of one message (inbox and All Mail) share a thread, are counted and read
      once, and threads split that way before are joined when the base opens.
- [x] **S41.16** A folder of one mailbox read by its threads' own messages (4.5.2):
      `+m.account_id` keeps SQLite off `messages_by_account` in the scope's correlated
      subquery. Measured on a 21,000-message Gmail: one page 3.1 s → 1 ms, the tab
      counts over two minutes → 39 ms.
- [x] **S41.17** The critical findings of an audit of sending, receiving, folders and
      message state, fixed (4.5.3). Sending: a failure is said and the message put
      back (it was announced as sent), a scheduled message leaves the list only once
      gone, quitting waits for queued mail, Undo decided under the outbox's lock, the
      sender kept as an address, a reply after one's own message goes to the
      correspondent. Journal: repeated intentions reach the server, a dropped
      connection is retried, each account replays its own queue, a vanished folder
      no longer blocks it. Folders: deletion empties what the server holds first,
      roles guessed only at the top and never over a `SPECIAL-USE` one, the menu acts
      on the exact path. A body is not fetched across a `UIDVALIDITY` change.
- [x] **S41.18** The high findings of the same audit, fixed (4.6.0). Accounts: IMAP
      STARTTLS, logins other than the address (profiles, autoconfig, a *User name*
      field) and a separate sending password, *Sign in again* for Google and
      Microsoft, Google Workspace recognised, duplicates and edits that no longer
      touch another account. Receiving: flags re-read without CONDSTORE and merged
      with ours, accounts that recover on their own, disabled ones out of the
      schedule, bounded body downloads. Managing: undo reaches the server, copies in
      Sent and Gmail labels left alone, thread state kept across moves
      (`thread_ghosts`), replies reopen done threads, emptying deletes for good, no
      duplicate without MOVE. Folders: modified UTF-7, the server's delimiter and
      prefix, Gmail's Starred and Important left out, unread counted once. Sending:
      Reply-To and Cc, invitation answers as a calendar part.
- [x] **S41.19** The medium findings of the same audit, fixed (4.7.0). Previews and
      attachment marks at arrival from the start of the text, spam headers read, an
      unreadable batch fetched one by one, first syncs newest first, polling every
      15 minutes at most. System certificates for IMAP, DNS records outside the
      domain refused, Google identity checked, old tokens renewed. Flags after a move
      by `Message-ID`, UID operations dropped after a rebuild, rescues to the inbox,
      snoozes, stars, checks and bulk errors put right; folders matched by their shown
      name and subscribed. Replies from the alias written to, drafts with Bcc and
      alias, Reply-To-safe recipient lists, lighter scheduled sends.
- [x] **S41.20** The low findings of the same audit, fixed (4.7.1). Quote lines in
      English and local time, attachments weighed together, Bcc kept in the Sent copy,
      a removed account gone from search, credentials never printed, a folder named
      `dovecot` shown.
- [x] **S41.21** Rounded corners after restoring a window opened maximised (4.7.2):
      the corner preference waits for the system window to exist.
- [x] **S41.22** A second mail audit's critical findings, fixed (4.8.0): UTF-8 declared
      on plain text, IMAP answers read to their verdict with the connection reopened
      when it breaks, capabilities recognised, no deletion on a doubtful answer,
      partial fetches completed one by one, operations stamped with their folder's
      validity, quitting that waits for sends, emptying a folder confirmed.
- [x] **S41.23** Its high findings, fixed (4.9.0): refusals retried and said, Gmail
      labels deleted in place, undo after a sync, rescues from the bin and the junk
      with `$NotJunk`, whole quotes and the right sending mailbox in replies, SMTP
      logins and passwords kept, failing passes reported, Microsoft tokens stored in
      parts and every Microsoft domain known.
- [x] **S41.24** Its medium findings, fixed (4.9.0 and 4.10.0): profile logins and
      passwords, sign-in limits, Workspace behind a filter, replies to Waiting,
      relays without AUTH, sends kept on disk, scheduled sends checked, forwards with
      their files; threads joined by siblings, search and notifications on new mail
      only, per-mailbox connections, one pass per account; ordered and claimed
      journal, batch undo, archive folders made, folders found by their shown name.
- [x] **S41.25** Its low findings, fixed (4.11.0): IMAP IDLE for the mailbox on
      screen, folder names and shared namespaces, Microsoft identity and loopback
      state, one token renewal at a time, replies kept in their thread from the new
      message window, drafts replaced on the server. Left: an alias two mailboxes
      share, folder names that are not valid modified UTF-7, reopening a server draft.

## E42 — One's own data, and the day planned (4.12.0–)

What exists only on this computer kept safe and taken elsewhere, the mailing lists
left in one click, the day's tasks laid into the calendar, and calendars kept with
their server.

- [x] **S42.1** One-click unsubscribe (4.12.0): beside the sender, asked on the spot;
      RFC 8058 POST, the list's `mailto:`, or its page; remembered by sender.
- [x] **S42.2** Daily backups of calendars, tasks and goals, fourteen kept, restored
      from Settings after keeping what is there; export as `.ics` (4.12.0).
- [x] **S42.3** Plan my day (4.13.0): today's tasks without an hour, late first then
      by priority, laid into today's free time and booked; taken back the same day.
- [x] **S42.4** Calendars kept with their server (4.13.0, CalDAV): iCloud, Fastmail,
      Nextcloud, mailbox.org, Posteo, Google through the mailbox's sign-in; changes
      sent within a minute (patched objects, `If-Match`), read by tag every quarter
      hour; the server wins a conflict. `iris-caldav`, migration 23.
- [x] **S42.5** A folder for some mailboxes (4.14.0): New folder ticks the mailboxes
      (search, Select all; all or the one on screen by default); made for fewer than
      all, its view, counts, moves and Mark all as read keep to them. Migration 24.
      The tree's orange mark spares such folders, counts enabled mailboxes only, and
      says on how many a folder is (4.14.1).
- [x] **S42.6** A message's links followed (4.20.1): a click on a link of a newsletter's painted
      body hit-tests its layout (`TiledDocument::link_at`), a pointing hand over it; a
      text body draws its links as links (`StyledText` from escaped markdown), before
      *Show* as after. `http(s)://` opens in the browser, `mailto:` in a new message,
      nothing else is followed; `&amp;` in an address read as `&`.

## E43 — Notes (4.15.0)

An "Obsidian, better" inside Iris, made for course notes: Markdown files in folders of
one's own, written as they look, with LaTeX, links, flashcards and spreadsheets.
Spec: `docs/superpowers/specs/2026-10-07-iris-notes-design.md`; plan:
`docs/superpowers/plans/2026-10-07-iris-notes.md`.

- [x] **S43.1** Spaces and the tree: `%USERPROFILE%\Iris\<space>`, any folder opened as
      a space, `.iris/space.json`; drag and drop, inline rename, pin, duplicate,
      Recycle Bin, moves and renames rewriting links; filter, quick open, search with
      `tag:`, `path:`, `is:task`. `iris-vault`.
- [x] **S43.2** The block editor: exact parse and join, the block under the cursor as
      its source, the others drawn; Iris's marks (`__u__`, `--s--`, colours,
      highlight, sup, sub), callouts numbered per note, columns, flashcards, tables,
      embeds; shortcuts, the selection bubble, the colour card, completion for `[[`,
      `#`, `@`, `\`, `/`, `{`; undo. `iris-notes`.
- [x] **S43.3** LaTeX drawn in the note (`iris-math`), snippets with Tab, Unicode in
      the line; reading mode; outline, backlinks and tags beside.
- [x] **S43.4** Courses: *Take notes* from an event, templates, flashcards revised
      with SM-2 (`.iris/review.json`), focus mode, a note beside, pages to keep or
      print as PDF.
- [x] **S43.5** Spreadsheets (`iris-sheets`): formulas computed in dependency order
      without recursion, forty-seven functions, formats, rows and columns, sort, fill,
      clipboard with Excel, undo; Excel and CSV in and out; `![[x.sheet]]` in a note.
- [x] **S43.6** With the rest of Iris: `[[mail:]]`, `[[event:]]`, `[[task:]]` and
      *Copy link for a note*; a checkbox made a task, ticked both ways; past versions
      kept and restored; the graph of links; Home's Notes widget.
- [x] **S43.7** What 4.15.0 left (4.16.0): the spaces' folder in Settings, pasting a
      web address as a link and a page's HTML as Markdown, folder colours, links to a
      numbered callout or a heading, `Ctrl`+`\` for a note beside, a folder's
      flashcards revised together; a preview of Notes (`apercu_notes`).
- [x] **S43.8** What the first days of use showed (4.17.0): folders that were not
      spaces kept out of the list (the default folder held a clone), wrapped words no
      longer drawn over their neighbours, a new note's title selected and renaming
      its file as it is typed, a card for what is dragged, a fuller and clearer row
      menu (Move to…, Copy path, Open with the default app), and the `/` menu with
      icons, scrolling and a card that plays what each block becomes.
- [x] **S43.9** Block marks converted as they are typed (4.18.0): `# `, `- `, `1. `,
      `[] `, `> ` hidden while the line is written, the block drawn around it;
      Backspace at its start makes it plain text.
- [x] **S43.10** Tabs and the rest of the first week's list (4.19.0): tabs kept
      between launches, a menu for the tree's empty room, formulas drawn as they are
      typed (a setting), embedded sheets with columns to drag and long words cut,
      the note as plain text for selections across lines, Enter at the end of a note
      fixed, spaced inline maths read.
- [x] **S43.11** Selecting and a review of the marks (4.20.0): an embedded
      spreadsheet's cells selected, typed in, copied, cut, pasted and cleared in the
      file itself; whole blocks selected by dragging, Shift and a click or an arrow,
      `Ctrl`+`A` twice, and copied, cut, moved, nested, duplicated together; a line made
      below the page keeps the keys; fences left open stay a line and Enter closes
      them; lists numbered as drawn; Enter at the start of a heading or a ticked box;
      `_italic_`, nested colours, highlights past `a == b`; `Ctrl`+`K` web links;
      `->`, `=>`, `!=`, `<=`, `>=` made into signs.
- [x] **S43.12** An editor of its own (4.21.0): every block laid out by parley (as Slint
      lays text out) and drawn by Slint as placed words, rectangles and pictures; one
      cursor and one selection across the note; one `FocusScope` for the keys; the line
      written shows its marks dimmed and its words styled; inline formulas drawn in
      their lines on their baseline.
- [x] **S43.13** The editor's first round (4.21.1, 4.22.0): each style's piece of a run
      drawn alone; a mark open only while the cursor touches it; a selection reads as
      printed, a table or a picture selected whole; pictures resized by their corners
      and dragged elsewhere; spreadsheets without empty rows; `@` links a note, note
      links as bubbles opening with a click; a link pasted over words keeps them; a
      link to a spreadsheet opens it.

## E44 — Growth (5.0.0–)

A sixth place, after Notes, for who one wants to become: habits, goals, the balance
between the areas of one's life, the week reviewed. Design:
[2026-10-09-iris-growth-design.md](superpowers/specs/2026-10-09-iris-growth-design.md).

- [x] **S44.1** The place (5.0.0): the switcher's sixth segment, `Ctrl`+`5`, its column
      (Habits, Compass, Goals), its keys, Back and forward (`Place::growth`).
- [x] **S44.2** Habits (5.0.0): every day, some days or so many a week, an amount,
      *do less of*; the week, the month and the year as circles; streaks, best, rate,
      six months in the panel; a line typed into a habit (`iris-growth`); a reminder;
      the goal it supports. Migration 25, in the daily backup.
- [x] **S44.3** Goals moved from the Tasks column to Growth's (5.0.0): their page is the
      tasks' own, drawn beside Growth's column.
- [x] **S44.4** Home's Habits widget (5.0.0): today's habits ticked from Home.
- [x] **S44.5** Compass (5.0.0): areas of life holding goals, habits and lists, scored
      by hand each month on a wheel over last month's; their time this month against
      the time wanted; cycles of weeks with their goals and what was planned, done; a
      vision. Migration 26, in the daily backup.
- [ ] **S44.6** Weekly review, wins, and today's three on Home.
- [x] **S44.7** Growth narrowed (6.0.0): the compass dropped (its tables left unused),
      the habits moved to Tasks as a place under the tiles; Growth opens on the goals.
- [x] **S44.8** Growth removed as a place (6.1.0): the goals are a section of the Tasks
      column again, under Habits; five places, `Ctrl`+`0` to `Ctrl`+`4`.

## E45 — The mail, looked over (5.1.0)

- [x] **S45.1** Links open in the browser every time: through `ShellExecuteW`, not
      `explorer.exe`, which opened the Documents folder for links with a comma (5.1.0).
- [x] **S45.2** A right-click menu on a message's links and selected words: open, copy
      the address, copy the text, copy the selection (5.1.0).
- [x] **S45.3** Fixes from a review of the mail (5.1.0): no crash on Turkish capitals
      (HTML sanitising, spam markers, search snippets) nor on `%` before a wide
      character in a `mailto:`; attachments sent inline or with a Content-ID listed;
      attachments marked as from the internet; device names (`NUL`, `CON`…) and control
      characters out of saved file names.
- [ ] **S45.4** *Show images* loads remote images (the feature is off in the build), off
      the interface's thread.

## E46 — Replying, and the mail column (6.0.0)

- [x] **S46.1** One Reply button opening the composer filled in (sender, subject,
      threading), Reply all and Forward beside it, `Ctrl`+`R` / `Ctrl`+`Shift`+`R`; the
      conversation shown under the body; Expand; Send names its recipients; address
      chips in To, Cc and Bcc.
- [x] **S46.2** Right-click in a message: Copy the selection, Select all; `Ctrl`+`C`
      reaches a plain-text selection.
- [x] **S46.3** `>` quotes in plain-text mail drawn as quotations, a bar per level.
- [x] **S46.4** Subfolders folded away, remembered; the right-clicked conversation
      outlined while its menu is open.
- [x] **S46.5** Folding the accounts column no longer cuts the window's height nor
      crowds its head.

## E47 — Iris on PC and Android, and between devices (6.2.0–)

Plans: `docs/superpowers/plans/2026-10-26-iris-mobile-index.md`.

- [x] **S47.1** To do, Waiting and Done written as `$IrisWaiting` / `$IrisDone` on the
      thread's newest message where the folder keeps keywords, and read back from
      another computer's changes and from mail that arrives already marked (6.2.0).
- [x] **S47.2** `Layout` (width classes, touch, insets, text scale), the touch scale,
      modals as pages or sheets, popovers and menus as sheets, the tab bar and the rail,
      `Place.page` and Android's Back, swipe and long press, `apercu_mobile` (6.3.0).
- [x] **S47.3** Home, Mail, Calendar (Agenda, 3 days), Tasks, habits and Notes in one
      column; the composer as a page; text size in Settings (6.3.0).
- [x] **S47.4** `gui::run` shared by Windows and Android, the `Platform` trait,
      `presse` and `dialogue`, `iris-android`, the Gradle project, the APK built by CI
      and attached to each release (6.3.0, preview).
- [ ] **S47.5** Android services: keystore, notifications and actions, background
      mail, intents, document picker, widgets.
- [x] **S47.6** Sync between devices, the model: the hybrid clock, migration 28 (ids,
      clocks and tombstones kept by triggers), the change sets and the merge, shared
      settings; `iris-peer` (the invite, the sealed session, the exchange) (6.3.0).
- [x] **S47.7** Sync between devices, in use: discovery, pairing by QR code, Settings ›
      Devices, notes (6.3.0).
- [x] **S47.8** Pages on a phone: a task and a habit as pages, a goal in one column,
      Settings as a list of pages, the welcome page, the notes' formatting keys on
      touch screens, search in the mail's bar, Android's Back (6.3.0–6.4.0).
- [x] **S47.9** Android starts: the journal no longer aborts when Android's logger is
      already installed (6.4.1).
- [x] **S47.10** Android: accounts connect (the embedded roots for IMAP), the window keeps
      out of the system bars, the mail list fills a phone (6.5.0).
- [x] **S47.11** The phone screens ported to the Android mockups, first pass: welcome
      (O1), Add an account (O2), the mail list (M1: large title, queue segments, rows
      with faces, floating New message); `BlockButton`, `Fab`, `QueueSegments` (6.5.0).
- [x] **S47.13** Phone navigation and fixes: Back from any field, the current tab back to
      its first screen, the places below the status bar and above the keyboard, the
      add-a-task line as a card, quotes and lists that no longer overlap, the event
      editor without its keyboard on open, the last panic shown at the next start
      (6.6.0).
- [x] **S47.14** The mail ported to the mockups, second pass: menus as sheets (handle,
      pulled down to close, 56 px entries, a 19 px title), the long press (four large
      gestures), Undo after a swipe, the reader's ⋯ as a sheet with every action, the
      list without a bar (search beside the title), round scrolling pills, full-width
      rows and a light selection (the PC too), the folder as a pill, Mailboxes' head and
      grey selection; no hover and no drag-and-drop under a finger (6.7.0).
- [x] **S47.15** Notes, Settings, Home and the question sheets brought closer to the
      mockups on a phone (6.7.1).
- [x] **S47.16** Mail, search and first run against the mockups: Mailboxes as a sheet,
      white rows on grey, the long press's head, selection as a bar, the composer's
      bar and To's suggestions, the search everywhere, the account found page,
      Android's clipboard (6.8.0).
- [x] **S47.17** Calendar (bar, week strip, agenda, To plan, month list, event sheet,
      New event page, quick add, Calendars sheet), Settings (list with values, account
      pages, Appearance, Rules and plugins, Updates, Devices) and Notes (tree page,
      writing and reading bars, "/" sheet, spreadsheet, graph card, revise page, open
      notes) against the mockups (6.8.0).
- [x] **S47.18** Tasks, habits and goals against the mockups: pages, swipes, the task's
      page, Later and Find a slot as sheets, habits' day discs (6.8.0).
- [ ] **S47.12** The rest of the mockups: the mail's sheets and conversation, calendar,
      tasks, notes, settings, sync pages.

## E48 — Lighter (7.0.0)

- [x] **S48.1** VIP, Office hours and Filer part of Iris: decided in `iris-rules::triage`,
      run by the sync's rules pass on new mail, set in Settings › Sorting, their plugin
      settings taken over on first start; the WebAssembly host, SDK, bundled plugin
      crates, plugin settings window and the installer's modules task removed; the
      Modules window keeps the rules (7.0.0).
- [x] **S48.2** Dead code out: the kernel's module registry, capabilities and config
      store; the compass's store code, its tables dropped by migration 29; the femtovg
      renderer; the memory diagnostics (`memory.rs`, `IRIS_MEMREPORT`, `iris memory`);
      the command-line `add-account`, `import`, `accounts` and `sync`; the macOS
      workflow; three iris-app test binaries made one (7.0.0).

## E49 — The phone, finished (7.1.0)

- [x] **S49.1** Pairing from the phone: Google's code scanner from the welcome page and
      Settings › Devices, the `iris-pair:` link the camera opens Iris with, a page that
      ticks off what each sync brings; what arrives (accounts, tasks, notes, the first
      name) shows without a restart (7.1.0).
- [x] **S49.2** Back closes the top window wherever the keyboard is (`close-top`), and
      returns to the welcome page and to the calendars' sheet; the Home tab leaves
      Settings (7.1.0).
- [x] **S49.3** Rows centred again (a padded layout's top was written over their `y`),
      sheets sliding down, the month and week sliding in, live dark mode on Android,
      sheets over the keyboard, Move to… no longer crashing, empty new spaces (7.1.0).

## E50 — The phone, polished (7.2.0)

- [x] **S50.1** First run: Add account from the top, the password's eye, the keyboard
      down on Continue; the found page's ticks filling in turn and the messages counted
      as they come (`passing()` on the engine, a poll while the page shows) (7.2.0).
- [x] **S50.2** Mail on a phone: the sync button with its ring (`SyncButton`), the
      search kept open when emptied and closed first by Back, the swipe's colour at
      once and the list still while a row is swiped (Iris's own `ListView`, whose
      Flickable can be made not interactive), a message opened again from its top,
      the Mailboxes sheet's head, the long press that came back, the title that did
      nothing (7.2.0).
- [x] **S50.3** New message on a phone as the mockup M10: rows edge to edge, chips one
      under the other, suggestions after a letter, the formatting keys over the
      keyboard, the draft question as a sheet; Android's document picker for
      attachments (7.2.0).
- [x] **S50.4** The day and three-day grids swiped and sliding, Home's date docking in
      its bar, the Tasks tab on Tasks, rows whose passed-in children are centred
      against the row (no inset), one ground for every place, prefix search in the
      mail index and folded matching in tasks and events, the camera's help when the
      scanner fails (7.2.0).

## E51 — The phone, completed (7.3.0)

- [x] **S51.1** Android's Java reached again: JNI on the activity `AndroidApp` holds,
      not ndk-context's Application (the scanner's "Method not found", attachments);
      notifications posted on a channel; the setup's two questions (notifications,
      battery) with their steps, and Settings' warnings (7.3.0).
- [x] **S51.2** Sync between devices sends the rows made before 6.3.0 (migration 30:
      their empty clock made oldest, every pairing merged again from the start);
      what is set beside a server calendar's events stays home (7.3.0).
- [x] **S51.3** The keyboard in a note on a phone (a field at the cursor whose changes
      become keys), formatting on the selection in New message, notes dragged into
      folders, the Mailboxes and event sheets sliding in and out (7.3.0).
- [x] **S51.4** Home's cards open what they show, the Habits card laid out by count,
      devices away in red, the habit's page full width, the titles aligned, the
      Today widget, the energy report (7.3.0).

## E52 — Motion and the web edition's look (7.4.0)

- [x] **S52.1** `Motion` global (durations, curves, `scale`); Settings › Appearance ›
      Reduce effects, and the system's animation setting (Windows, Android), turn every
      duration to 0 (7.4.0).
- [x] **S52.2** The tab bar and the rail slide one plate; switches and task circles
      spring; popovers and sheets ease in (7.4.0).
- [x] **S52.3** One notice for everything (`Toast`), with Undo for mail swipes and for
      adding, editing and deleting an event (7.4.0).
- [x] **S52.4** The Calendar in the web edition's style: accent for today and the
      selection, today a rounded square, calendars as coloured boxes, events and card
      with its borders and radii (7.4.0).
- [x] **S52.6** The mail's folders and the segmented choices slide one plate (7.4.1).
- [x] **S52.7** The APK signed with the project's own key, the same for every
      version (7.4.3; 7.4.2 shipped without its APK: a missing `ANDROID_KEY_PASSWORD` secret reaches Gradle as an empty string).
- [x] **S52.8** The mail list's plate slides; the reader and the places fade in
      (7.4.4).
- [x] **S52.9** Notes changing the place itself (a date link, an event's note) no
      longer re-borrows its state and stops Iris (7.5.0).
- [x] **S52.10** A mailbox's or a tag's mail at once: Mark all as read, Send all to
      To do / Waiting / Done, on the view-model's thread, thousands of messages in a
      few commands; a folder's Mark all as read moved there too (7.5.0).
- [x] **S52.11** Home as a cockpit: every place's plate on one screen, two bands on a
      PC, one column on a phone; the place switcher's plate slides; no fade on arrival,
      which flashed dark at every change of place (7.5.0).
- [x] **S52.12** The mail screen: Reply on the right; the tracker banner's Ignore /
      Allow; the PC's filters as rounded chips; on a phone the reader's action bar
      (Reply's second tap replies), pull to refresh, no window outline (7.5.0).
- [x] **S52.13** Compose: a recipient's card on a click, with copy buttons; the earlier
      messages inside the writing field, each folding on its own (7.5.0).
- [x] **S52.14** Windows: the unread count on the taskbar button; a notification's
      click opens what it is about, running or not, through `iris-mail:` links (7.5.0).
- [x] **S52.15** Android: haptics (tick, confirm, success, warning) on the gestures that
      commit something; the tab bar's plate centred on five equal columns (7.5.0).
- [x] **S52.16** The taskbar's count drawn as Windows' own badges: neutral, following
      the taskbar's mode, in Segoe UI (7.6.0).
- [x] **S52.17** A row's menu: Mark as › To do / Waiting / Done, in place of Mark as
      done (7.6.0).
- [x] **S52.18** Small things of every day: a right-click on someone in a message's
      header (copy, write, their mail); Send asks when "attached" has nothing attached,
      quotes aside; Ctrl+Z takes a send back from any place; selected words made a
      task; Mail opens on All accounts, All folders; Home back to its earlier layout
      (7.7.0).
- [x] **S52.19** The notes' editor, by use: a right-click on words or a picture; pictures
      never stretched, resized from their edges; Inter; the tree's menus one right-click
      apart; each tab back where it was scrolled; a dead key and Space typed; marks over
      a line and its break; tables written as a grid (Tab, Enter, `+`); Ctrl and an
      arrow to the line's ends, Right out of a mark just typed; a nested numbered list
      at 1; a heading's `#` reachable (7.8.0).
- [x] **S52.20** The taskbar badge's figures matched to Windows' own beside them: regular
      weight, half the disc high, centred on their ink (7.8.1).
- [x] **S52.21** Between paired devices: a conversation's queue (To do, Waiting, Done)
      and its snooze travel, keyed by the mailbox and the newest message's Message-ID,
      also to mail that arrives later; VIP, office hours and Filer travel; settings from
      the other device take effect without a restart (7.9.0).
- [x] **S52.22** A subscribed calendar's events deleted, moved and changed, kept over
      the link's readings while it does not change them itself; an `.ics` file
      imported from the toolbar; a task's right-click menu; *Clear* archives, the
      statistics still count; the add field grey and centred; a paired device
      removed; the icon in Alt+Tab; the pending-changes count kept current (7.10.0).
- [x] **S52.23** Delete and a click answered at once: the rows a delete reaches leave
      the list and the next one lights before the view-model answers, a clicked row
      lights under the click, numbered requests keep an earlier snapshot from undoing
      either; bodies read and parsed off the window's thread, the rows above and below
      prepared ahead (7.10.1).
- [x] **S52.24** Charts of a spreadsheet's tables (flow, bars, columns, donut, line), in
      tabs beside its sheets, shown in a note by `![[file.sheet#name]]` and offered by
      `/chart`; the notes' tabs in one strip, the open one joined to its page (7.11.0).
- [x] **S52.25** Delete shows the next conversation at once, read from the store on the
      window's side; a second Delete within 200 ms is a bounce and ignored; the list's
      rows changed in place, so a click or a delete keeps where it is scrolled; a
      conversation opened is marked read (no undo entry of its own) and `R` turns it
      over; a whole mailbox sent to a queue or marked read on a thread of its own;
      double- and triple-click select a word and a paragraph of a painted body, and a
      drag from off the words starts at the nearest ones; the add-task bar centred
      (7.12.0).
- [x] **S52.26** The body of the row under the one read laid out ahead while the window
      is idle, so Delete shows the next mail's content at once (7.12.1).
- [ ] **S52.5** Left: a sliding plate in the accounts and task lists, closing
      faster than opening, the empty/loading/offline illustrations, Mail and Tasks
      matched to the web edition.

## E53 — An AI assistant in Iris (7.13.0)

- [x] **S53.1** `iris-mcp`: the Model Context Protocol over JSON-RPC lines (initialize,
      ping, tools, batches, notifications), tools with read-only and destructive hints,
      lenient arguments (7.13.0).
- [x] **S53.2** The server inside the running Iris on 127.0.0.1 with a token, started and
      stopped by *Settings › System › Let an AI assistant use Iris*; **Copy setup**; the
      `iris mcp` bridge, which starts Iris in the notification area or says the setting
      is off; nothing on Android (7.13.0).
- [x] **S53.3** The tools: the day's overview; mail search with every filter, lists,
      conversations, marking, filing, snoozing, sending, attachments; the calendar by
      day, week or range, events created, moved, changed and deleted with their notes,
      meeting links and subtasks; tasks, lists, habits and goals; note spaces, notes read,
      written and edited, the full syntax, search, links, versions; spreadsheets and
      charts (7.13.0).
- [x] **S53.4** The assistant's recap (`tasks_recap`) and archives: `goals_archive`,
      archived tasks and goals listed only when asked (7.14.0).

## E54 — Archives, a chart canvas, folding side columns (7.14.0)

- [x] **S54.1** The Archive: cleared tasks by day and archived goals, restored or deleted
      for good; a goal archived from its page, its habits still counting (7.14.0).
- [x] **S54.2** A workbook's charts on one canvas: zoom, pan, Fit, cards dragged into
      place and kept in the file; paths cut to the view; the settings column wider,
      scrolled and foldable; `Segmented` takes a segment padding (7.14.0).
- [x] **S54.3** Mail's Accounts and Folders fold by their title, the selected row kept
      (7.14.0).
- [x] **S54.4** Side columns made larger after the mockups' variant B: 13 px section
      titles, 36 px title rows, 26 px buttons, 32 px rows; the accounts' search still
      behind its button (7.14.0).

## E55 — Whiteboards (7.15.0)

- [x] **S55.1** `iris-board`: items (shapes, sticky notes, texts, frames, arrows, pen
      strokes), a palette that follows the theme, the `.board` file, hit tests, frames
      holding what lies inside, copies that keep their arrows tied (7.15.0).
- [x] **S55.2** Arrows' ways: ends tied to a side or the outline, straight, at right
      angles (found, or through the corners the user moved, kept square) or curved;
      round corners, heads (7.15.0).
- [x] **S55.3** The board in Notes: an endless canvas zoomed 1–800 %, a grid, the tools,
      the toolbar over the selection (fill, border, width, font, size, colours, shape,
      way, heads), handles to resize, "+" to grow a diagram, corners and pieces dragged,
      text typed in place, a minimap, undo, copy and paste (7.15.0).
- [x] **S55.4** The assistant's `boards_read`, `boards_add` and `boards_update` (7.15.0).

## E56 — Whiteboards, refined (7.16.0)

- [x] **S56.1** The view moved by the middle button or the hand follows the pointer
      without jumps (7.16.0).
- [x] **S56.2** Alignment guides: edges and middles snap to the boxes around while
      moving, resizing and drawing; `Ctrl` places freely (7.16.0).
- [x] **S56.3** Arrows: drawn straight between nearly aligned sides, spread when they
      share a side's middle, tied to other arrows, a bend added by double-click, a label
      button, the label placed at the start, middle or end (7.16.0).
- [x] **S56.4** Text placed across and down in boxes; several chosen outlined one by
      one, what a chosen frame carries outlined faintly, a count in the toolbar (7.16.0).
- [x] **S56.5** A whiteboard exported as a PNG from its menu in the tree (7.16.0).

## E57 — Fixes (7.16.1)

- [x] **S57.1** A reply to an HTML-only message quotes it with its lines, lists and
      earlier quotes (`iris_mime::html_to_text`) instead of one flattened line (7.16.1).
- [x] **S57.2** The assistant's bridge answers within the clients' 30 s; tool calls run
      concurrently and a body download times out at 25 s (7.16.1).
- [x] **S57.3** The whiteboard ignores wheel steps while the middle button holds the
      view, so it no longer slides sideways by itself (7.16.1).

## E58 — The note's editor, polished (7.17.0)

- [x] **S58.1** A picture resized as its edge is carried, the note under it following;
      pictures resampled to the screen's pixels they cover, a screenshot at its own
      size (7.17.0).
- [x] **S58.2** Tables: a space typed at a cell's end shows at once; rows and columns
      inserted or deleted from the right-click menu (`edit::table_change`); borders
      drawn, hidden or shown for every table; words below never joined to a row
      (7.17.0).
- [x] **S58.3** Emojis by name: `:name` opens a list, `:name:` becomes the emoji; colour
      glyphs drawn as pictures by swash, since the software renderer paints one colour
      (7.17.0).
- [x] **S58.4** Ctrl+Left and Ctrl+Right word by word; Ctrl+Shift+V and the menu paste
      as plain text; the tab follows the title as it is typed (7.17.0).

## E59 — Sound (7.18.0)

- [x] **S59.1** `iris-sound`: a generative engine without dependencies — fourteen sounds,
      a pad on two axes, theme profiles, breathing, a 16 Hz boost on the 200 Hz–1 kHz
      band, bells; ASMR rendered near the head (spherical head, near-field levels,
      proximity lift) with families on lanes (7.18.0).
- [x] **S59.2** The output: a `cpal` stream on its own thread, opened on play and closed
      on pause; the session clock (fades, a break's bell, deep work's reminder, sleep
      darkening, time of day); settings per device (7.18.0).
- [x] **S59.3** The Sound card: seven goals, sounds or ASMR families, the pad (double
      click to centre), volume, each goal's options; the light round the pad on a change;
      the wave in the headphones while it plays; the palette's *Sound* (7.18.0).
- [x] **S59.4** Windows's media controls and the keyboard's media key play and pause it;
      the assistant's `sound_status`, `sound_play`, `sound_stop` (7.18.0).

## E60 — One size of each, and fixes (7.19.0)

- [x] **S60.1** Ctrl+F in a note: a bar over the page finds the words (case aside),
      every place marked, Enter / Shift+Enter (F3) from one to the next, the count
      beside them (7.19.0).
- [x] **S60.2** Three sizes of icon button, in `Layout`: a toolbar's (30/18), the side
      column's head and foot and a tab bar's new tab (28/16), a row's or a tab's own
      (22/13); text sizes snapped to whole pixels of one scale, icons to 12/14/16/18/22
      (7.19.0).
- [x] **S60.3** Fixes: attachments whose message left the cache downloaded again; Rename
      from a note's menu typing at once; Shift+Backspace; the red heart (the colour emoji
      font for `U+FE0F` sequences); Up and Down in the emoji list, made one line per
      emoji; a table's cell found by its width (clicks and Up/Down); the status bar's
      memory and CPU as Task Manager counts them; Space plays Sound, its light easier to
      see (7.19.0).
- [x] **S60.4** "Send all to Done" on a large mailbox no longer freezes Iris: the undo
      stack counted itself again for each thread of the batch, quadratic in the
      mailbox's size; one batch's entries now add in constant time (7.19.1).
- [x] **S60.5** The installer closes every `iris.exe` before copying (the bridge, the
      tray, a second launch kept it locked and the silent update failed) (7.19.1).
- [x] **S60.6** The unread count for the badge and the tray counted on a thread of its
      own, only after the base was written, instead of on the window's thread five
      times a second (7.19.1).
- [x] **S60.7** A scroll area whose content gets shorter brings its position back within
      reach (`controls/scroll.slint`): To do after a long Done showed its top row half
      cut, and nothing scrolled (7.19.2).
- [x] **S60.8** `iris mcp` puts `SystemRoot` back before its first socket: started
      without it (the desktop app's trimmed environment), Winsock failed every connect
      and the bridge answered "Iris did not answer" with no reason. The reason is now
      given, `iris_status` tries again, and a dot in the status bar shows the server
      (green connected, orange waiting, red failed) (7.20.0).
- [x] **S60.9** A downloaded body that could not be read showed as its preview and was
      cached so until a restart (`corps_prepare`); the preview is never cached, the
      conversation is drawn again, and the reason is logged (7.20.0).
- [x] **S60.10** Reply's quote written into the body, editable; cut at its opening line
      when sent, signed above it (`separer_citation`). Plain paragraphs in a row are
      one block, selected in one sweep. Copy conversation, Unsubscribe beside the
      date, menu headers held to the menu's width (7.20.0).
- [x] **S60.11** The MCP endpoint also in the credential store, read first by the
      bridge: a bridge started by the Claude app (MSIX) read the package's copy of
      `cache/mcp-endpoint.json`, left by an Iris that bridge had started inside the
      package and that was gone, and knocked at a dead port. Inside a package the bridge
      no longer starts Iris, whose writes would stay in the package's copy (7.20.1).
