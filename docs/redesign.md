# Circulo — Redesign

- **Status:** Approved design (2026-12-25), not built yet. It replaces the previous Elyx design. No Rust has changed: `docs/ui.md` still describes the app as it runs, and this file says where it goes.
- **Design source:** `design/screens/overview.elyx`, and the files it links.

## Direction

1. **Graphite, with colour only for state.** Amber works, coral needs you, violet is queued, green is done, red failed. Diffs borrow green and red. Links, selection and buttons stay neutral.
2. **The ring is the signature.** Every session and turn carries the same small ring. Its shape changes with its colour, so neither is needed alone.
3. **Translucent window, opaque work.** The sidebar is the window's material; the conversation and the side panel are opaque panels inset 8 in it.
4. **The answer leads.** A turn's reasoning and tools fold into one line and open into a timeline.

## What changes from the current UI

| Area | Change |
|---|---|
| Window | Default 1280 × 800, sidebar 264, reading column 720 |
| Sidebar | Sessions grouped by project instead of by date; one line per session |
| Transcript | Activity line and timeline, a changed-files card, Copy and Rewind under the turn |
| Composer | One floating piece; project and branch move to the header; the offline notice is a tray behind it; the queue and the agent's tasks are pills over it |
| Model menu | One tab per provider, starred models in the first; search covers them all. Effort is a slider with four stops (replaces the floating editor) |
| Terminal | A panel under the conversation, with one tab per shell; it keeps the conversation's width when the side panel is open |
| Context | A ring in the composer that fills with the context used. Hovering or focusing it opens the numbers: used, input, output, cached and cost. Neutral until 80%, then coral. Hidden while the provider reports no context size |
| Access label | Removed until an agent reports an access mode |

## Motion of the effort slider

- The knob snaps to the four stops: click a stop or its name, drag, or use the arrow keys.
- Between stops it stretches and leaves a drop behind that catches up, about 250 ms. The fill follows the knob and brightens a step at a time.
- The knob counts the level: one, two, three dots, and Circulo's ring at Max.
- With reduced motion it jumps to the stop with a short fade.
- An agent may offer fewer or more levels, so the stops come from its own list.

## What needs work below the UI

- State of sessions that are not open: the client only draws the open one today.
- Files and line counts per turn and per session (`crates/git` computes no diffs yet).
- Durations per step and per turn.
- Side panel (changes, files), terminal panel with several shells per project, command palette, settings, first launch, retry after a failure.

## Connecting an agent

`design/screens/connect.elyx`. Shown only while no agent is ready; then the first launch goes on to choosing a project.

- Circulo looks for the agents and lists what it found first: installed but signed out, then not installed.
- Installing runs the maker's own command, shown whole before it runs. The commands change, so keep them in one place and check them against each maker's docs at release: OpenCode already has a second address for v2.
- Signing in is the agent's own flow in the browser. Circulo starts it, waits and asks for the state; it never handles a password, key or token.

## Managing chats

`design/screens/chats.elyx`.

- **Menu:** rename, pin, archive, delete. By right click or the dots on hover. A working chat offers Stop, and has to stop before it is archived or deleted.
- **Pinned** chats sit over the projects and leave their project's list. Drag to reorder.
- **Archive** never asks; a notice offers Undo. Archived shows at the end of the list once it holds something. Writing in an archived chat brings it back.
- **Delete** asks, and says what goes: the conversation and its checkpoint refs. Project files stay.

Needs: name, pinned, order and archived on a session, requests for each, and removing the session's checkpoint refs on delete.

## Limits and failures

`design/screens/limits.elyx`. A notice behind the composer says what happened and offers at most two ways out. Coral when it needs the user, grey when it only takes time, red only for a failure.

| What | Offers |
|---|---|
| Subscription used up | Continue at the time it opens again, or another model. Waiting is violet, like the queue |
| Signed out | Sign in, or another model. The message is kept |
| Context almost full (from 90%) | Compact, or a new chat that starts from a summary |
| No internet | Nothing to press: messages wait in the queue. Local work goes on |
| Project folder missing | Find it, or remove the project. Its chats can be read |

Needs: each driver has to tell these apart from a plain error, and say when a limit ends. Check per agent what it reports; where it reports only text, show that text with Try again. "Continue at" needs a timer in the core and the Mac awake. Moving a project's folder means changing its path in the store and starting its agents there.

## Attachments

`design/screens/attachments.elyx`. It adds what `docs/attachments.md` leaves out: drag and drop, paste, thumbnails and a viewer. Its limits stay: images and text files, 8 files, 10 MiB each and 20 MiB per message.

- **Drop** anywhere over the conversation. **Paste** takes an image from the clipboard, and a long text becomes a file chip.
- A file that can't go is named and left out; the rest stay attached. Today one refused file stops the whole message, so the check has to run when it is added.
- A model that can't see images says so before sending.
- A click opens an image over the window. Files open in the side panel.

Needs: thumbnails made outside the UI thread, and the client reading a blob's bytes. Dropping and pasting images must be checked against the GPUI version in use. A pasted image has no path, so the daemon has to accept bytes, which remote access needs too (`docs/remote.md`).

## Reading a long chat

`design/screens/reading.elyx`.

- **Find (⌘F)** looks in this chat, folded steps included, and opens the step it lands in. ⌘K looks in all chats.
- **Marks** at the right edge, one per message of the user, from the fourth on. Hovering lists them. With the side panel open they stay at the conversation's edge.
- **Reasoning** opens in place under its step, in quieter text. While it is written it stays folded and shows its latest line.

Needs: the transcript is virtualized, so find runs over the stored text and scrolls to the turn, not over what is drawn.

## Slash and at

`design/screens/commands.elyx`. Slash calls something that acts; at points to something to read.

- **`/`** lists skills, MCP servers, bots and the agent's own commands. A bot answers the user, not the agent, and the menu says so. Bots used to answer to `@`.
- **`@`** lists files and folders of the project, then chats. A chat goes in as a summary with a way to read more, not in full.
- A pick stays in the text as a chip that deletes whole.

Needs: ACP agents announce their commands in `available_commands_update`; the OpenCode driver ignores it today. Skills and MCP servers come from the same source Settings uses. Naming an MCP server is a hint in the prompt: no protocol here forces an agent to use one. Files need an index in the core that respects `.gitignore`.

## Orchestration

An agent can hand jobs to other agents, each in its own session and with its own model (`design/screens/agents.elyx`, and Orchestration in `design/screens/settings-all.elyx`). Sub-agents work; bots only read and suggest.

- **Pill:** a third one beside tasks and queue. It lists each job with its role, model, state and time. One that needs you goes first and turns the pill and the sidebar row coral.
- **Start:** the first time in a chat the agent asks, showing each job and its model. The model can be changed there.
- **Chat of a sub-agent:** a normal chat with a link back to its caller. The first message is marked as coming from that agent. It is not listed in the sidebar; its caller's row speaks for it.
- **Roles:** the agent asks for a role (Explore, Build, Review, or one the user adds) and Settings say which model does it. So the agent never picks an expensive model by itself.

How it would work:

- The core runs one MCP server and hands it to each session. ACP takes `mcpServers` in `session/new` and `session/load`, where the OpenCode driver sends an empty list today. How to add one for a session in Codex and Claude Code has to be checked in their docs.
- Draft of its tools, ours to define: list roles, start a job, read its state, wait for it, send it a message, stop it.
- The server knows which session is calling from a token of its own per session, so an agent can only see and stop its own children.
- **Roles are enforced in the core**, not by the prompt: Explore gets no edits, Build gets its own worktree. The orchestrator proposes the join, below.
- **Limits** in the core too: how many at once, spend, and no grandchildren by default. Stopping a turn stops its children, and quitting leaves none running.
- **A sub-agent never has more permission than its caller**, and its requests reach the user.
- Agents have sub-agents of their own. ACP can report those as child sessions; show them in the same pill, without the role's model.

### Joining the work

Every sub-agent that edits works in its own worktree. The orchestrator, the agent that called them, reviews and proposes; the user decides (`design/screens/join.elyx`).

1. **Review.** It reads each result and sends back what falls short, to the same agent in the same worktree.
2. **Try together.** The core joins the accepted work in a separate trial worktree and the orchestrator runs the checks there. The user's folder is untouched.
3. **Propose.** A card lists each agent's work with the orchestrator's reasons. The user can review it by agent, leave one out, or write what to fix. Leaving one out changes what was tried, so the core tries again before it joins.
4. **Bring in.** The core takes a checkpoint, then applies the result to the project folder as uncommitted changes, like any other turn. Rewind undoes it. It never commits.
5. **Clean up.** The worktrees of the work brought in go, and the chats stay. "Not now" keeps the worktrees, and the pill keeps saying that work waits.

- **Overlaps:** the orchestrator settles them. It asks only when the choice is the user's, says which it would keep, and offers to send it back.
- **This step always asks.** No setting and no "Allow for this chat" skips it. The orchestrator has a tool to propose a join and none to apply one; only the user's answer makes the core apply it.
- **The start of a worktree** is a snapshot of the folder as it is, uncommitted changes included. A checkpoint already captures that (`docs/git.md`). If the folder changed meanwhile, the core tries again on top of it and never overwrites.
- **Claims come from the core where they can:** line counts, overlaps and whether a command passed. The reasons are the orchestrator's words.
- **Outside Git** there are no worktrees, so only roles that do not edit can be called.

To solve: a new worktree has no ignored files, such as `node_modules`, `target` or `.env`, so each project can set a command to run and files to copy (Settings, Projects). Each copy uses disk; show how much and clear the ones left over.

### When it goes wrong

`design/screens/followups.elyx`.

- **A sub-agent fails:** the orchestrator tries once more or hands the job to the model of "Anything else", and says so. If that fails too, it asks.
- **After "Not now":** a violet pill keeps the count of work to bring in. The sidebar does not turn coral, since the user already answered.
- **Bots at their daily limit** stop until midnight, faded, with a way to raise it. Writing to one still works.

### Subscriptions

Circulo starts each official CLI, unmodified, where the user signed in. It never asks for, stores or reuses a login. Anthropic's rules say third parties may not offer Claude.ai login or route requests through plan credentials on behalf of users, but do not stop a user from signing in to the unmodified Claude Code ([legal and compliance](https://code.claude.com/docs/en/legal-and-compliance)). They also say plan limits assume ordinary individual use, so many agents at once is a risk. Read those terms, and OpenAI's and Google's, before building this.

### Order

One sub-agent that only reads, then several at once, then one that edits in a worktree with its join, then several with overlaps, then custom roles.

## Workspaces

A workspace is a named set of projects, such as Work and Personal (`design/screens/workspaces.elyx`). It only sorts them: nothing on disk changes.

- **Where:** its own section over Bots, two folders to a row. The section folds like the others, and folded its title says the current name. The foot holds the user on the left and Settings on the right (see Profile).
- **Look:** a small folder of dark glass with papers inside and the workspace's icon on the front. One paper for one chat, up to three; an empty workspace has none. Folders stay graphite: the front paper turns amber when a chat works and coral when one needs you.
- **Says one thing:** who needs you, then how many work, then how many chats. Hovering gives projects and chats, and the shortcut.
- **Switch:** click, Control and a number, or a sideways swipe over the sidebar. macOS can use Control and a number for its own desktops, so the keys must be changeable.
- **Create:** the plus on the title opens a small form: name, one of 24 icons with the folder as a preview, and which projects move in. Only the name is needed.
- **Move:** right click a project, or drag it onto a folder. A project is in exactly one, and its chats follow it. Running chats keep running.
- **Edit and delete:** right click a workspace. Deleting asks where its projects go. The last one stays.
- **Scope:** switching changes the projects, chats, recent work and what New task offers. Search looks everywhere, current workspace first. Notifications come from all of them. Chats without a project belong to the workspace they started in.
- **Bots are shared**, and "All chats" means every workspace. The bot form also offers "This workspace", so a work bot does not read personal chats.
- With a single workspace, a dashed place beside it offers a second.
- **More than four** (`design/screens/many-workspaces.elyx`): the first four stay, in the order the user drags them, and one line says how many more. It opens them all in place, and choosing one closes it.
- **The current one is always in sight.** If it was hidden, it takes the fourth place while you are in it, and the order does not change.
- **The line speaks for the hidden ones:** coral when one needs you, amber when one works, grey otherwise.
- In a short window, under 700 high, two stay instead of four. There is no limit; from the tenth on there is no number key, and search finds them by name.

Needs: a workspace table (name, icon, order), its id on each project and on chats without one, a first workspace created by the migration, and requests to create, edit, reorder, delete and move.

## Profile

`design/screens/profile.elyx`. Who the user is and how they work with agents. It opens from the photo and username at the foot of the sidebar; Settings is the gear beside it, and `⌘,`.

- **Photo, full name and username.** The name starts as the Mac account's, and without a photo the initials show. It is not an account: nothing leaves this Mac.
- **The year:** one square for each day, by tokens, turns or files changed. The scale is grey, since colour means state. Hovering a day gives its numbers; a click shows its chats.
- **Totals:** tokens, chats and turns, active days, days in a row.
- **Projects** by most work or most recent, and **models**, each with its part of the whole.
- **Copy as image** gives the photo, the year and the totals, without project names, so sharing it reveals no work.
- **Agents and bots** know the name only if the user allows it, because it goes to their model's provider.

Needs:

- **Usage has to be stored.** `crates/persistence` keeps no tokens today, so nothing before that can be counted. Save it per turn: session, project, provider, model, input, output, cached and time. The sooner this lands, the more history there is, so do it before the page.
- Totals per day kept apart, so the page does not read every turn, and so deleting a chat keeps its count without its text.
- An agent that reports no usage counts turns, not tokens, and the page says so. Cached tokens are counted apart. Sub-agents and bots add to the total.
- Days follow the Mac's time zone at the moment of the turn.
- The photo is cropped, saved small in `~/.circulo`, and never sent.

## Menu bar

`design/screens/menubar.elyx`. Circulo from any app, on or off in Settings.

- **The list:** what needs the user first, then each workspace with its chats, the plan use, New task and Open Circulo. Settings choose the workspaces, how many chats each shows and whether a permission can be answered there.
- **Answering** is offered only when the whole command fits, so nobody allows what they can't read. Otherwise it opens the chat.
- **One state at a time,** in this order: needs you, failed, working, finished, quiet. Away replaces them all when there is no internet or the daemon stopped.

| State | Shape | Motion |
|---|---|---|
| Quiet | Circulo's mark | None |
| Working | The dot goes round the ring | One turn in 2 seconds, however many chats work |
| Needs you | The dot in the centre, with a number | Beats twice, then still |
| Finished | Closed ring and a check | Draws once, back to quiet after 4 seconds |
| Failed | Closed ring and a cross | One shake; stays until the list opens |
| Away | Broken ring | None |

- **Colour:** macOS tints menu bar icons, so shape carries the state. Coral for "needs you" is an option, off by default.
- **Reduce Motion** or the setting keeps the shapes and drops the movement.
- **Closing the window** leaves Circulo there, and quitting from its menu ends the agents too.

Needs: GPUI 0.2.2 showed no menu bar item in what we found, so check its docs first. The way around is AppKit's `NSStatusItem` through `objc2`, or the `tray-icon` crate, whose templated setter has to be used on every frame or the icon loses its tint. Draw few frames, stop the timer when nothing moves, and measure what it costs. The list can be a GPUI window placed under the icon. It is one more client of the daemon and needs the state of every session, not just the open one.

## Queue, steer and tasks

Three pills can sit over the composer: tasks, called agents (see Orchestration) and the queue, and each is there only when it has something to say. One opens at a time, above itself (`design/screens/queue.elyx`, `design/screens/tasks.elyx`).

- **While a turn runs**, a draft shows both ways to send. Queue (Return) waits for the turn to end; Steer (⌘Return) reaches the agent now. A setting swaps the keys. Stop stays beside them.
- **Queue pill.** Opens to the waiting messages in order. Drag to reorder, edit in place, steer one now, or drop it. A message being edited holds its place and is not sent.
- **Steered message.** Joins the running turn at the point the agent read it, marked "Steered".
- **Tasks pill.** The agent writes and ticks this list; you only read it. The pill names the current task and its number. All done, it turns green and goes with your next message.

Needs below the UI:

- `Steer` today puts the text first in the queue and **aborts** the running turn. Joining the turn needs driver support: Codex has `turn/steer`. For an agent without it, keep the abort and say so on the button, "Stop and send".
- Requests to edit, reorder and steer a queued message by id, and a hold while one is edited. The protocol only has `RemoveQueued`.
- A tasks event in the protocol, replaced whole on each update. ACP sends it as a `plan` session update (`content`, `priority`, `status`). Codex reports `turn/plan/updated`; its driver ignores plans today. Whether OpenCode sends plans over ACP by default has to be checked with the installed version: reports say its v2 made todos opt-in.

## Settings

Settings take the sidebar's place in the same window (`design/screens/settings.elyx` is General, `design/screens/settings-all.elyx` the rest).

| Group | Sections |
|---|---|
| Circulo | General, Appearance, Notifications, Menu bar, Shortcuts |
| Agents | Providers, Orchestration, Bots, Skills, MCP servers, Plugins, Permissions |
| This Mac | Projects, About |

- **Providers** replaces "Agents and models": the agents installed, then who serves their models. The agent keeps the keys; Circulo only shows whether it is signed in.
- **Notifications** name the chat, not what it says, unless you turn that on.
- **Bots** has one switch that pauses them all, and daily limits on automatic runs and spend.
- **MCP tools** are closed to bots by default, since bots only read. Whether a tool only reads is the server's own claim, so it is a hint and not a guarantee.

Pages inside the sections are in `design/screens/settings-details.elyx`: one provider, a new role, a new skill, a new MCP server, one project, and the shortcuts.

- **A server is tested before it is added.** Its variables go to the macOS Keychain, not to SQLite.
- **A project** sets what a worktree needs before an agent works in it: a command to run and the ignored files to copy. Try it makes one, runs the command and deletes it.
- **Plan use** shows only when the agent reports it.

## Skills, MCP servers and plugins

`design/screens/extensions.elyx`. One idea for the three: Circulo finds what each agent already has, says who sees it, and installs new ones for everywhere or for one project.

**Skills**

- **Found, not registered.** The folder is the truth and SQLite keeps no copy. Watch the folders and read again when they change.
- **Where agents look** (from their docs and guides, to confirm per version): Claude Code reads `~/.claude/skills` and `.claude/skills`. Codex reads `~/.agents/skills` and `.agents/skills`. OpenCode reads its own `~/.config/opencode/skills` and `.opencode/skills`, and both of the others.
- **Tabs** for everywhere and for each project. A project shows its own and how many it gets from everywhere.
- **Marks** say which agents see each skill. Sharing one links it into the folder the other agent reads instead of copying it, so there is one text.
- **Find** searches skills.sh or takes a GitHub address. Its search is documented for the `skills` command, not as an API: use the command, or ask them, before building on an endpoint.
- **Before installing** it lists every file and marks the scripts. Installs count popularity, not safety.

**MCP servers**

- **Circulo's own** go to every agent. The other tabs show each agent's, for every project and for one, read from its settings. "Give to every agent" copies the definition, never the login.
- Known places, to confirm: Claude Code uses `~/.claude.json` and a project's `.mcp.json`; Codex uses `~/.codex/config.toml` and a trusted project's `.codex/config.toml`.
- **One door.** The core connects to the servers and each agent sees them through Circulo's local MCP server, the same one Orchestration hands to each session. So one login serves all agents and no agent holds the token.
- **OAuth** follows the MCP authorization spec: find the authorization server from the server's metadata, PKCE, sign in in the browser, return to a loopback address. Register the client by metadata document, then by dynamic registration, then with an id the user types. Tokens live in the Keychain, tied to the server's address, and are renewed by the core. Use a maintained Rust library if one fits.
- **Find** searches the official MCP registry, which has a public API still in preview. Listed does not mean checked.
- A server that comes with a repository runs only after the user reads and approves its command.

**Plugins**

- **Claude Code's format, reused:** `.claude-plugin/plugin.json` and marketplaces with `marketplace.json` ([manifest](https://code.claude.com/docs/en/plugins/manifest-reference), [marketplaces](https://code.claude.com/docs/en/plugins/create-marketplace)). Any marketplace can be added: a repository, an address or a folder.
- **What travels:** skills, MCP servers and commands work with every agent. Agents become Orchestration roles, once the user picks their model. Paths such as `${CLAUDE_PLUGIN_ROOT}` are resolved by the core.
- **What stays in Claude Code:** hooks, language servers, output styles, themes and monitors. The page says so instead of pretending.
- **Installing in Claude Code** goes through its own `claude plugin` command, so both apps agree on what is installed.
- Hooks run by themselves and without asking, so they are named apart and can be read first. Each plugin keeps its own licence.

## Bots (future)

A bot is a role with a master prompt. It reads chats, running or finished, and answers you. Nothing else: it cannot edit files, run commands or send to a session. When it wants to tell an agent something it proposes a message, and you send, edit or dismiss it.

- **Chief comes with the app.** The core creates it on first launch, so the section is never empty. It reads every chat and knows the other bots, opens the day with what needs you, and suggests a new bot when it sees a job repeat. You can edit its prompt, model and access, pause it or delete it.
- **Deleting a bot** stops it at once and moves it to Deleted, in Settings, with its role, prompt and conversation. It can be brought back for 30 days. Chief has no deadline: its first role ships with the app.
- **Shapes:** each bot is a shape with one eye, chosen from eight. The plain circle is Chief's. Shapes stay neutral; the eye turns amber while it reads and coral when it has something for you to approve. The idea of a shape per bot comes from Grok Bot; the shapes and the single eye are ours.
- **In the sidebar** the bots stand side by side under their title, Chief first, each a shape with its name small below, five to a row. The title is a section name like Projects, not a row, so it never takes the selected fill; the open bot's tile does. An arrow on it folds them away; folded, the title still says when one needs you. A tooltip gives the full name and state.
- **Reads:** all chats by default; you can limit it to projects or to chosen chats. A chat's header shows which bots can read it.
- **Works when:** you write to it, you call it with `/` in a chat, something happens in a chat (a turn finishes or fails, an agent needs you), or on a schedule.
- **Answers in a chat** are for you. The agent never receives them.

Needs, before any UI:

- A read-only view of any session for the core to hand to a bot, live parts included, enforced in the core and not by the prompt.
- Its own stored entity (role, prompt, access, triggers, model) and its own conversation. `docs/trd.md` has no such type today.
- A cap on automatic runs. A bot that wakes after every turn spends tokens each time, and two bots must not wake each other.
- A clear rule on privacy: what a bot reads goes to the provider of its model, which may not be the one the chat uses. The form says so.
- Chats hold text the bot did not write. Treat it as untrusted: a chat can try to instruct the bot, which is why sending stays with the user.

## States, sizes and system

- **Controls** (`design/components/states.elyx`): rest, hover, pressed, keyboard, off. The keyboard ring is neutral, 2 wide and outside. Off is faint, never hidden, and says why on hover.
- **Loading** shows after a third of a second, with grey shapes where the content goes. No shimmer with Reduce Motion.
- **Empty** lists say what to do.
- **Window** (`design/screens/edges.elyx`): 760 × 640 at least. Under 960 the sidebar hides and opens over the conversation, and the side panel takes the conversation's place.
- **Long names** end in three dots, with the full one on hover.
- **Contrast:** every text colour is at least 4.5:1 on the solid surfaces it is used on, in both themes. The translucent sidebar depends on the desktop behind it, so check it there.
- **Brand** (`design/blocks/brand.elyx`): Circulo's symbol is a ring of light, built from native layers. It is for the app icon, the site and posts. The app icon crops its top, as in the owner's Icon Composer file. `design/assets/brand/` holds the same art as SVG for export (`symbol.svg`, and `icon-art.svg` cropped); the canvas doesn't paint those as image fills, so designs use the layers. The simplified mark, one colour, stays in the menu bar and everywhere inside the app.
- **System** (`design/screens/system.elyx`): the app icon, what each notification says, the Dock count and the menu bar. Shortcuts are written the macOS way, ⇧⌘D.

## Risks

- **Blur.** `docs/ui.md` records that `WindowBackgroundAppearance::Blurred` tints nothing on macOS 27. Prototype it first; `design/screens/solid.elyx` is the fallback.
- **Assets.** Icons are Iconoir (MIT). Provider marks come from Simple Icons (CC0); the marks belong to their owners.
