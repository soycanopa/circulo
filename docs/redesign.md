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

- **Where:** a pill in the middle of the sidebar's foot, with Settings on its left and New workspace on its right. Settings loses its label there; a tooltip and `⌘,` keep it findable.
- **Look:** a dot, or a filled icon the user picks. The current one is bright, the rest faint. A coral mark means a chat in there needs you. The current name shows beside "Projects".
- **Switch:** click, Control and a number, or a sideways swipe over the sidebar. macOS can use Control and a number for its own desktops, so the keys must be changeable.
- **Create:** the plus opens a small form over the foot: name, icon, and which projects move in. Only the name is needed.
- **Move:** right click a project, or drag it onto a workspace. A project is in exactly one, and its chats follow it. Running chats keep running.
- **Edit and delete:** right click a workspace. Deleting asks where its projects go. The last one stays.
- **Scope:** switching changes the projects, chats, recent work and what New task offers. Search looks everywhere, current workspace first. Notifications come from all of them. Chats without a project belong to the workspace they started in.
- **Bots are shared**, and "All chats" means every workspace. The bot form also offers "This workspace", so a work bot does not read personal chats.
- With a single workspace there is no pill and no name.

Needs: a workspace table (name, icon, order), its id on each project and on chats without one, a first workspace created by the migration, and requests to create, edit, reorder, delete and move.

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
| Circulo | General, Appearance, Notifications, Shortcuts |
| Agents | Providers, Orchestration, Bots, Skills, MCP servers, Permissions |
| This Mac | Projects, About |

- **Providers** replaces "Agents and models": the agents installed, then who serves their models. The agent keeps the keys; Circulo only shows whether it is signed in.
- **Notifications** name the chat, not what it says, unless you turn that on.
- **Bots** has one switch that pauses them all, and daily limits on automatic runs and spend.
- **MCP tools** are closed to bots by default, since bots only read. Whether a tool only reads is the server's own claim, so it is a hint and not a guarantee.

Pages inside the sections are in `design/screens/settings-details.elyx`: one provider, a new role, a new skill, a new MCP server, one project, and the shortcuts.

- **A server is tested before it is added.** Its variables go to the macOS Keychain, not to SQLite.
- **A project** sets what a worktree needs before an agent works in it: a command to run and the ignored files to copy. Try it makes one, runs the command and deletes it.
- **Plan use** shows only when the agent reports it.

To settle before building: whether Skills and MCP servers are stored by Circulo or edited in each agent's own configuration, and which of them each provider lets a client list, sign in or switch off. Check the provider's docs first; hide what it does not offer.

## Bots (future)

A bot is a role with a master prompt. It reads chats, running or finished, and answers you. Nothing else: it cannot edit files, run commands or send to a session. When it wants to tell an agent something it proposes a message, and you send, edit or dismiss it.

- **Chief comes with the app.** The core creates it on first launch, so the section is never empty. It reads every chat and knows the other bots, opens the day with what needs you, and suggests a new bot when it sees a job repeat. You can edit its prompt, model and access, or pause it, but not delete it.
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
- **System** (`design/screens/system.elyx`): the app icon, what each notification says, the Dock count and the menu bar. Shortcuts are written the macOS way, ⇧⌘D.

## Risks

- **Blur.** `docs/ui.md` records that `WindowBackgroundAppearance::Blurred` tints nothing on macOS 27. Prototype it first; `design/screens/solid.elyx` is the fallback.
- **Assets.** Icons are Iconoir (MIT). Provider marks come from Simple Icons (CC0); the marks belong to their owners.

## Open decisions

Settle these when the development session is planned:

- Skills and MCP servers: kept by Circulo, or edited in each agent's own configuration (recommended).
- Chief can be paused but not deleted.
