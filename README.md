# Pickup Feed

Shows what you pick up, what you catch and the game's messages (a friend coming online, an invitation, something to use right
away) in Aniimo where you can read them while a map lies over the game's own.
An [aLogs](https://github.com/AniiLogs/aLogs) plug-in.

When you pick something up, the game says so in small rows at the bottom left ("Voxel Coin x4"). When you catch an
Aniimo, a card for it comes up in the same corner; after a catch with a Tumbler, a panel with everything you caught. The
same corner has the game's other messages: a friend who comes online, an invitation (to a team, a friend's world or a
battle), a card with a Use button for something new in your bag, research progress, an Aniimo that can evolve or suits
better here, a gift from a friend, something new for your home collection, a screenshot you just took. A map can sit right
on top of all that. Pickup Feed finds these messages in aLogs' picture of the game and, while a window of aLogs or its
plug-ins covers them, shows them again in places and sizes you choose, one for the rows, one for the catches and one for
the other messages. While nothing covers them, the game's own are enough and nothing is repeated, unless you tick
**Show them when nothing covers them, too** on its page.

> Unofficial fan tool, not affiliated with or endorsed by Pawprint Studio.

**Install:** aLogs › General Settings › Plug-ins › Approved plug-ins › Pickup Feed › Install. Its switch is in aLogs'
sidebar. Its page there has a tick box, a **Move it** button and a size slider for each of the three. With **Move it** a
sample appears over the game: you drag it to where you want it, right up to the edges of the picture, pull one of its corners
to make it larger or smaller (50 to 200 percent of the game's own size; scrolling on it does the same), and right-click it
when done. Until you move them, they
stand to the right of the map that covers the game's own, along its top: beside Idyll Helper's map as that starts, that is
the same place in the game's own measures on every screen.

**How it comes, stays and goes** is one choice for all three. They slide in from the nearest edge, the left, the right, the
top or the bottom, fade in or pop up at once, and go in any of these ways as well. A slide begins and ends just outside
the game's picture, or, where that is farther, about as far away as the message is wide; it fades on the way. The animation takes 0.1 to 1.5 seconds. They stay as long as the game shows its own, or
1 to 15 seconds, whether the game's is still there or not. **Show me** plays it with samples. Left alone, they come up in
place and go as the game's own do.

**On Windows 10**, aLogs sees the game by copying the screen, so what the game says under a map or another window can't
be read, unless that window stays out of screen captures. Idyll Helper's map, which starts out right over that corner,
does so by itself from its version 0.5.20 on while Pickup Feed runs. With anything else there, keep the corner free or
turn on **Capture only the game window** (aLogs › General Settings › General): Windows then draws a yellow border around
the game all the while you play. On Windows 11 aLogs captures the game's window alone, and nothing can be in the way.

## What it reads, writes and sends

- **Reads:** the bottom left part of the picture of the game that aLogs already takes (its shared capture): a narrow
  strip at the left edge five times a second, and the messages themselves eight to twenty times a second, only while
  there are some. And which windows of aLogs and its plug-ins lie over the game: whether one covers a message (at least
  a fifth of it), and to stand clear of them. Never the game's memory, its network traffic or its files, and it never
  presses anything.
- **Writes:** its own data folder (`%LOCALAPPDATA%\aLogs\plugin-data\pickup-feed`): your choices and where
  it found the game's list (`settings.json`), what
  its page shows (`hosted\status.json`) and a short log of what it saw and cost (`log.txt`, with nothing of what a
  message says). Pictures of the game only if you switch that on (below). Nothing else, anywhere.
- **Sends:** nothing. It has no network code.

## How it works

What it shows is the game's own, lifted out of the picture, not text it reads or makes up:

1. **Finding a row.** Each row begins with a small upright bar in the colour of the item's quality, always at the same
   place for a given size of the game's window. The reader looks for that bar by its shape, at every place the row
   passes while it slides in.
2. **Lifting it.** A row is a dark see-through strip with the bar, the item's picture and white words. The strip and the
   bar are drawn again from their known shapes; the words and the picture are cut out of the game's picture, each pixel
   with how much it covers, so the world that was behind them stays behind.
3. **Showing it.** The rows are drawn into a window of their own that clicks go through, and come, move up and go as the
   game's rows do. That window is there only while something covers the game's own, or for as long as you chose: a map
   that is taken off for a moment (Idyll Helper's is, while the game plays a catch) takes the copy with it, and brings it
   back.

The notices of a catch and the other messages come up in the same corner, and only the card with the Use button together with
rows, which then stand under it. They are found in the same narrow strip and shown again in the same way, in places of
their own. Their button hints come along: your keys, or your controller's buttons with the ring that fills while you hold
one. (A message is found by the outline of its plate, which is the same whatever it says: `src/notices.rs`.)

It only repeats what it can see: nothing under another window where aLogs copies the screen (above), and nothing of a
game window larger than 3840 x 2160 as long as aLogs takes no picture of one (0.1.46 does not).

What it does not repeat: an event of the day or a character that calls you, in the same corner, and what the game shows
elsewhere (rewards on a full-screen panel, a line of text at the top). Its files also hold a row for Research Points with another
look, which the reader does not find: by its scripts nothing brings that row up in the game as it is now (24 December
2026).

A new row is shown once two looks have found it standing in its place, about half a second after it begins to appear in
the game: so a blade of grass that passes for a coloured bar is not taken for one. A gold or rainbow row takes about
half a second more, because the game's flash lies over it first.

## How it was checked

- **Recorded pictures of the game in play:** 1,696 of them, at the size of a 1080p picture, about 200 with rows: 263
  rows in all. Every one was found, and nothing else. The same pictures made anew at 22 other sizes (16:9 from 1280 x 720
  to 5120 x 2880, 16:10, 5:4, 4:3, the wide 21:9 and 32:9 ones, and a small game picture stretched over a larger
  window): again every row, but one at 1024 x 768 (and two too many there) and one in a 720p picture stretched to 1080p.
- **Drawn rows:** one for each of the game's 3,610 pairs of an item's picture and a quality that could be drawn, over
  pictures of the game: at 1080p all of them were found over calm ground and all but five over the busiest; at 720p and
  at 4K, 600 of 600.
- **In play** (Windows 10, 4K), looking along for 37 minutes with nothing shown: two rows came, a blue one and a gold
  one, and both were read and made again as they were.
- **Used in play** (the same PC, 36 minutes), with Idyll Helper's map lying over the game's own rows: 32 rows, up to
  four at once, and the card of one single catch were read, nearly all of them from under the map, and shown in places
  the player chose. It took 0.3% of one processor core. The game writes down nowhere what it showed, so whether a row was
  missed can only be seen by eye.
- **An evening's play** (the same PC, 18 minutes, 25 December 2026): 43 rows, one single catch and six catches with a
  Tumbler were read. It also showed what came of it: copies stood beside messages that nothing covered, because the map is
  taken off while the game plays a catch. Since then a copy is shown only while something covers the message.
- **Notices of a catch:** two real pictures of the panel after a catch with a Tumbler (4K, a controller in hand) were
  read right, all ten Aniimo of each. Drawn as the game's own files have them, with keys and with the buttons of Xbox,
  PlayStation and Switch controllers, all of 284 pictures with notices were read right, and none was found in 1,248 real
  pictures of the game without one.
- **The game's other messages:** none of them was seen in the game so far. Drawn as its own files have them over 48 real
  pictures of the game each, at 720p, 1080p and 4K, all were found and none was taken for another; and none was found in
  3,064 real pictures without one.
- **In all 13 languages of the game** (long names on two lines among them), drawn: rows and notices are read about as
  well as in English.
- **Played through:** thousands of made-up scenes, pickups and catches at random over moving worlds at nine sizes (from
  1280 x 720 to 5120 x 2880), each compared with what the game would show at every moment.
- **The game's settings:** none of its options moves, sizes or fades these messages, and its brightness, contrast and
  saturation change nothing for the reader. A filter laid over the whole game (NVIDIA's game filter, ReShade) can: light
  changes are fine, strong ones cost catches first.

Not seen in the game so far, and as the game's own files have it or a guess: messages on a screen that is not 16:9,
Windows 11, a rainbow row, and the ring that fills while a button is held. On other shapes it looks everywhere the list
may be, first at the window's own left edge. That is where public screenshots at 3440 x 1440 show the rest of the game's
interface in that corner; for wider screens (32:9) nothing shows it yet.

## After a game update

New items and new Aniimo need nothing: no item and no Aniimo is named anywhere in the code, what the game draws is
copied. What can need a new version is another way of drawing these messages (a row of another height, a card in another
corner). The measures all stand as constants at the top of `src/rows.rs`, `src/cards.rs` and `src/hints.rs`, in the
units of the game's interface (and `src/notices.rs` for the messages').

## Screenshots on Windows 10

On Windows 10 its window is left out of screenshots and recordings (unless aLogs' **Capture only the game window** is on):
in aLogs' copy of the screen it would be read back as the game's own, and be in the way of everything else that reads that
picture.

## For other plug-ins that draw over the game

On Windows 10 a window lying over the game's messages is in aLogs' picture instead of them, unless it stays out of
screen copies (`SetWindowDisplayAffinity(window, WDA_EXCLUDEFROMCAPTURE)`), which also takes it out of the player's
own screenshots and recordings. So that a map need only do that while someone reads under it, Pickup Feed holds a
named Windows event for as long as it runs:

```
Local\AniiLogs.PickupFeed.Running
```

A plug-in that finds it (`OpenEventW` with `SYNCHRONIZE`, looked for now and then) while aLogs copies the screen
should keep its window out of screen copies, and may stay in them the rest of the time. The event is never signalled:
that it exists is all it says, and Windows takes it away when Pickup Feed ends, however it ends.

Windows 10 refuses to keep a window drawn with `UpdateLayeredWindow` out of screen copies (error 8), so look at the
call's answer. It takes a window drawn with DirectComposition, as this plug-in's is, or one with a colour key.

## When something is not repeated

The program keeps a short log, `log.txt`, in its data folder: where it found the game's list, what came, bars it saw
that never became a row, and once a minute what it cost. With **Keep pictures of what it could not read** ticked on its
page (`"keep_misses": true` in `settings.json`), it also keeps the part of the picture in which such a bar was seen, a
row's dark strip with no bar at it, or what looked like a notice of a catch and could not be read: `misses\*.bmp`, the
last twenty, up to about 3 MB each at 4K. They stay on your PC until you delete them. On Windows 10 they show whatever
lay over that corner of the screen, other programs' windows too: look at them before you give them to anyone.

## What stays longer than the game's own

- Up to five rows, three catches and three messages stand at once. When a newer one needs the room, the oldest goes, in
  the way that was chosen but within a quarter of a second, and the others move up evenly.
- One that went before the game's own does not come back while that still stands, also when a menu or a bright effect
  hides that for a moment. Where the game counts a row up in place ("x4", then "x5"), the copy shows the new count and its
  time begins again.
- What you have not moved stands beside the map. When the map is somewhere else, or larger, at the next pickup, all that
  stands there goes over to it.
- Button hints go as soon as the game no longer takes the button; the rest stays its time.
- When the map is moved away while the game's own still stands, that one is not repeated any more. What the game no longer
  shows stays to the end of its time.
- All of it goes when the game is not in front any more.

## What it costs

It is built to be cheap, because it runs while you play:

- While nothing is there it looks five times a second at a narrow strip where it would begin (about 110 by 600 pixels at
  4K once it knows where the game's list is on your screen; until then, and for a moment every five seconds, the box
  around every place the list could be), and does nothing else. There is no window on the screen then.
- While rows are there it looks twenty times a second, eight while they all stand, but only a row that is new, moving
  or fading is lifted again; one that stands still is only checked. Twenty times a second it also asks Windows whether a
  window lies over them. Its own window is drawn again only when something on it changes, and not at all while nothing
  covers the game's message.
- With ways in and out of your own it also draws while something is on its way, and only then: what stands is not drawn
  again. For a slide its window's picture is large enough for the whole way; once everything stands it is only as large as
  what is there.
- It does not look at all while the game is not the window in front, or, where aLogs copies the screen, while it has to
  copy the game's window for a result or menu screen.
- Its one busy thread always runs at Windows' normal priority, whatever aLogs' setting **Priority when your PC is busy**
  (General Settings › Performance) says. At the lower one, which is that setting's default, it got no turn for up to 1.7
  seconds while the game had every processor core busy, and rows stayed that long.
- Its page says what it used of one processor core in the last minute, and its log keeps a line for every minute.
  Measured with 4K pictures on the PC it was made on: less than half a percent of one core while nothing is there, one
  to two percent while rows or a catch stand there, eight percent at worst, with rows coming one after another without a
  pause; about 70 MB of memory in play, and hardly anything of the graphics card. That is with the standard setting, in
  play with 0.1.0. For ways in and out of your own there are numbers from made-up plays at 4K, twelve pickups in nine
  seconds: each takes 35 to 45 thousandths of a second of one core at the standard, with a fade or with a slide of 0.4
  seconds, about 70 with a slide of 1.5 seconds, and about 80 when it stays for 15 seconds as well. The graphics card's
  memory is 9 to 14 MB while something stands there, and up to 72 MB during a slide across all of the picture. What it
  costs the game in frames has not been measured yet.

## Building

```
cargo build --release
cargo test --release
```

To try the program on its own: `cargo run -- --data data` (it writes into `.\data` and runs until a `quit` command or
Ctrl+C; there is a picture only while aLogs runs with the game). To try it in aLogs: put `plugin.json`, `page\`,
`CHANGELOG.md` and `pickup-feed.exe` into `%LOCALAPPDATA%\aLogs\plugins-dev\pickup-feed\` and start aLogs with
`--dev-plugins` ([docs/plugin-makers.md](https://github.com/AniiLogs/aLogs/blob/main/docs/plugin-makers.md)).

| File | What it is |
| --- | --- |
| `plugin.json` | The plug-in's description for aLogs. |
| `src/main.rs` | The program: settings, the page's commands, status, quitting with aLogs. |
| `src/capture.rs` | Its reader of aLogs' shared picture of the game. |
| `src/rows.rs` | Finding the game's rows in a picture and making them again. |
| `src/cards.rs` | The same for the game's notices of a catch. |
| `src/hints.rs` | The same for the button hints under a notice, with the ring of a held button. |
| `src/feed.rs` | The feed at work: when it looks, what it shows, moving it. |
| `src/stage.rs` | How what is shown comes, stays and goes, once the player has chosen that. |
| `src/play.rs`, `src/play_catch.rs`, `src/motion.rs` | Tests: whole pickups and catches played through, with a made-up game and a made-up aLogs. |
| `src/window.rs` | The see-through window, drawn by the graphics card. |
| `src/words.rs` | The words on the samples. |
| `page/` | Its page in aLogs. |

Tests marked `#[ignore]` are run by hand: they need the game running, a real screen, or recorded pictures of the game
(which are never committed: pictures of a player's game are private).

Every release needs its patch notes in `CHANGELOG.md`; merging a new `version` in `plugin.json` to `main` publishes it
to every aLogs player.
