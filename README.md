<img src="app/assets/icon-1024.png" alt="" width="96">

# flighthook

[![CI](https://github.com/divotmaker/flighthook/actions/workflows/ci.yml/badge.svg)](https://github.com/divotmaker/flighthook/actions/workflows/ci.yml)

Acts as a bridge between golf launch monitors and simulation software.
Connects to launch monitors, decodes shot data, and forwards it to integrations like GSPro.
Speaks the [Flight Relay Protocol](https://github.com/flightrelay/spec) (FRP) on its own WebSocket,
so other programs can feed it shots or follow along, and provides a REST API for the rest.

![Shots](./screens/shots.png "Shots")

<table>
<tr>
<td width="50%"><a href="./screens/cameras.png"><img src="./screens/cameras.png" alt="Cameras"></a></td>
<td width="50%"><a href="./screens/devices.png"><img src="./screens/devices.png" alt="Devices"></a></td>
</tr>
<tr>
<td>The Cameras tab: swing replay with body tracking (<a href="#swing-replay">more</a>)</td>
<td>Settings: launch monitors, cameras and software (<a href="#settings">more</a>)</td>
</tr>
</table>

*Swing footage: Wikimedia Commons, CC0 1.0. Shown with flighthook's overlays:
pose skeleton and swing data.*

## Supported Integrations

### Launch Monitors

Each device links to its setup notes, quirks, and config reference. Every
card in Settings has its guide in the [docs index](docs/README.md).

| Device                                               | Protocol                | Driver                                          | Status           |
| ---------------------------------------------------- | ----------------------- | ----------------------------------------------- | ---------------- |
| [FlightScope Mevo+](docs/devices/flightscope.md)     | TCP (binary, port 5100) | [ironsight](https://crates.io/crates/ironsight) | Supported        |
| [FlightScope Mevo Gen2](docs/devices/flightscope.md) | TCP (binary, port 5100) | [ironsight](https://crates.io/crates/ironsight) | Supported        |
| [FlightScope Xi](docs/devices/flightscope.md)        | TCP (binary, port 5100) | [ironsight](https://crates.io/crates/ironsight) | Supported        |
| [FlightScope X2](docs/devices/flightscope.md#flightscope-x2-alpha-untested) | TCP (binary, port 5100) | [ironsight](https://crates.io/crates/ironsight) | Alpha (untested) |
| [Square Golf Omni](docs/devices/square-golf.md)      | BLE (GATT)              | [allsquare](https://crates.io/crates/allsquare) | Supported        |
| [Garmin R10](docs/devices/garmin-r10.md)             | BLE / GFDI / Protobuf   | [tenover](https://crates.io/crates/tenover)     | Supported        |
| ExPutt RG                                            | WiFi                    | [threeputt](https://crates.io/crates/threeputt) | Alpha            |
| [Trackball](docs/devices/trackball.md)               | Linux evdev (any mouse) | [thumbswing](https://crates.io/crates/thumbswing) | Alpha (Linux)  |
| [Pureplay Accessory](docs/devices/pureplay.md)       | WebSocket (JSON, port 9770) | built-in (Pureplay Accessory API)           | Beta             |
| [Other launch monitor software (Open Connect)](docs/devices/open-connect.md) | TCP (JSON, port 921) | built-in (Open Connect server) | Alpha |

The Trackball turns a trackball or mouse into a launch monitor for testing and
practice: pull the ball back, push it forward, and the swing becomes a full
shot. Every value is synthesized from the swing, so it is a virtual launch
monitor: Pureplay Connect does not send its shots during a Pureplay tournament
round. Add it from the Launch monitors (+) menu
(Linux only).

The Pureplay Accessory card (beta) follows a round in Pureplay through
Pureplay's Accessory API (early access). Pureplay's players show up as golfers
in flighthook, and the golfer up, their club and their hand become
flighthook's, so the launch monitors arm for the club picked in Pureplay.
Pureplay is also a launch monitor for flighthook: a shot of a player at the
Pureplay computer, from whatever launch monitor Pureplay reads, becomes a
flighthook shot (Shots tab, camera clips, exports), and Pureplay's result for
each shot, its stroke and score, is kept on it. Its shots are virtual and never
go to an output. Add it from the Software (+) menu: **Pureplay Accessory**,
and approve flighthook in Pureplay once: choose **Aim and Club** to let
flighthook's header pick the club in Pureplay, or **Read Only** to only follow
Pureplay. One Pureplay Accessory card is meant to run at a time. See
[Pureplay](docs/devices/pureplay.md).

#### Launch monitors on other computers (beta)

Any program that speaks FRP and is a launch monitor can connect to flighthook
at `ws://<host>:5880/frp`, from the same computer or another one. It appears
as a read-only card under Settings, Devices with its connection and
telemetry, its battery in the header's energy menu, and its shots in the
Shots tab and the exports; it can be picked in an output's routing like a
card flighthook runs itself. The card goes after about six seconds without
its heartbeat. The program connects to flighthook; flighthook does not dial
out to it. During a Pureplay tournament round, Pureplay Connect sends a remote
launch monitor's shots only when it says its shots are measured.

Other launch monitor software reaches flighthook through the **Open Connect
Server** card, which accepts shots from any software that sends GSPro Open
Connect: point that software at flighthook's address. Add it from the Launch
monitors (+) menu: **Open Connect Server**. It listens on port 921, so to run
GSPro on the same computer, move GSPro to port 922 (see
[Open Connect Server](docs/devices/open-connect.md)).

### Cameras

| Device                                    | Protocol                          | Driver                                                | Status |
| ----------------------------------------- | --------------------------------- | ----------------------------------------------------- | ------ |
| [USB cameras](docs/devices/cameras.md)    | UVC, MJPEG (Windows, Linux)       | [stance](https://github.com/divotmaker/stance) | Beta   |

Cameras record a clip of every shot for replay on the Shots tab, from a few
seconds before the swing to just after the launch monitor reports it, and
show live in the Cameras tab, with the golfer's skeleton and swing numbers
under each clip (body tracking, alpha). Add one from the Cameras (+) menu in
Settings, Cameras. Not available on macOS yet.

### Simulation Software

| Software                             | Protocol                | Driver                         | Status           |
| ------------------------------------ | ----------------------- | ------------------------------ | ---------------- |
| GSPro                                | TCP (JSON, port 921)    | built-in (Open Connect client) | Supported        |
| [Pureplay](docs/outputs/pureplay.md) | TCP (JSON, port 921)    | built-in (Open Connect client) | Beta             |
| Muni Golf                            | TCP (JSON, port 9210)   | built-in (Open Connect client) | Alpha (untested) |

Simulators are reached through the **Open Connect client** output, which sends
shots to any simulator that accepts GSPro Open Connect. The Open Connect client
and server are the two halves of the same protocol. Add one from the Software
(+) menu: **GSPro (Open Connect)** and **Pureplay (Open Connect)** add the
same card, named Open Connect, at `127.0.0.1:921`; it works with whichever
simulator listens on that port, GSPro or Pureplay. **Muni Golf (Open
Connect)** adds one at `127.0.0.1:9210`. For any other simulator, change a
card's address. Only one card per address can be on: a menu entry always
adds its card, but a card added at an address another card of its type is
using starts off (Disabled), and its switch stays locked until you change its
address to a free one, so you can set it up for a different port.

GSPro's Open Connect window accepts one connection per launch. After
flighthook disconnects from it (Reconnect, turning the card off and on,
closing flighthook), restart GSPro's Open Connect window; details in
[Open Connect](docs/outputs/open-connect.md#gspro-takes-one-connection-per-launch).

### Custom Integrations

flighthook serves the [Flight Relay Protocol](https://github.com/flightrelay/spec)
(FRP) at `ws://<host>:5880/frp` and a REST API under `/api`, so other software
can send it shots, follow the shots, golfers and sets it holds, or read and
change its settings. See [docs/API.md](docs/API.md).

#### Flight Relay Protocol

FRP is an open, vendor-neutral protocol for launch monitor shot data and the
programs around it. flighthook speaks FRP `0.3.0` on `/frp`: one WebSocket
where every connected program, flighthook included, is an actor that
publishes and receives messages. The messages cover the shot lifecycle
(`shot.trigger`, `shot.launch`, `shot.flight`, `shot.club`, `shot.impact`,
`shot.finished`), the session (`golfer.select`, `golfer.turn`, `golfer.profile`,
practice sets), games (`game.round`, `game.stroke`) and each actor's identity,
state and heartbeat (`bus.actor`).

Whatever the monitor is, a Mevo+ over its binary TCP protocol, an R10 over
BLE, other launch monitor software over Open Connect, it is normalized into the
same FRP shots, so a consumer is written once rather than per device. A
launch monitor sends only what it measured; flighthook's Simulation actor adds
a simulated flight, labeled as such, for a shot whose monitor sent none.

The types come from the [`flightrelay`](https://crates.io/crates/flightrelay)
crate. The spec is CC0 and the Rust SDK is Apache-2.0/MIT, so consumers need
not depend on flighthook itself.

## Status

**Beta (0.3.x)** — The API, configuration format, and WebSocket protocol are usable but may still change. Breaking changes will be noted in release notes.

## Install

Download the binary for your platform from the
[latest release](https://github.com/divotmaker/flighthook/releases/latest):
`flighthook-linux-x86_64`, `flighthook-windows-x86_64.exe`, or
`flighthook-macos-aarch64` (Apple Silicon).

### macOS

The macOS binary is not signed, so a copy downloaded with a browser is
quarantined and Gatekeeper refuses to open it. Download it with `curl`
instead, which does not quarantine it:

```sh
curl -LO https://github.com/divotmaker/flighthook/releases/latest/download/flighthook-macos-aarch64
chmod +x flighthook-macos-aarch64
./flighthook-macos-aarch64
```

If you already downloaded it with a browser, remove the quarantine flag first:

```sh
xattr -d com.apple.quarantine flighthook-macos-aarch64
chmod +x flighthook-macos-aarch64
```

The first time flighthook connects to a Bluetooth device (e.g. Square Golf),
macOS asks for Bluetooth permission for the app that launched it, such as
Terminal. Allow it.

## Features

- Multi-device support
- The shot type (full / chipping / putting, **Shot Type** in the header) is
  set by the simulator software: an Open Connect client card sets it from the
  simulator's club, using the chipping and putting club lists on its own card
  (GW, SW and LW chip and the putter putts by default), and the Pureplay cards
  set it from the club and the distance to the hole. You can also pick it in
  the header when a launch monitor takes it as a hint
- Club selection is forwarded to devices that use it — the Square Golf Omni has no
  separate putting mode, so selecting a putter in the sim puts it in putting mode
- The header's **Club** comes from the simulator, or from the dashboard when no
  simulator is connected. A pick you make while a simulator is connected is set
  back to the simulator's. The golfer's hand comes from the connected
  simulator (for example GSPro or Pureplay), else the hand set on the golfer
  up's page in Settings, Golfers, else right-handed. The Square Golf Omni and the ExPutt follow the hand, and
  monitors connected to the Open Connect server are told the hand and club
- Golfers (beta): save golfers with a name, hand, bag, sex and height, pick
  the one up from the header, and keep each golfer's shots, sets, grades
  and exports apart — see [Golfers](#golfers-beta)
- A header with custom icons (beta): Shots, Cameras, Settings and Log on the
  left; on the right the batteries, Follow turns, Auto-Chip, Shot
  Type, Club and Golfer — see [The header](#the-header-beta)
- Pureplay tournament rounds: while a Pureplay game is in one, Pureplay Connect
  sends only measured shots and its card on the Settings page shows the round
  as `strict_mode`
- Battery icons in the header's energy menu for connected devices that report a charge
  (Mevo+, Square Golf Omni, and remote launch monitors that send one): yellow
  under 20 %, red under 10 %
- Simulated carry, apex, descent, offline, roll and total for launch monitors that
  measure launch only — see [Simulated values](#simulated-values)
- Shot metrics computed from the measured values: total spin and spin axis,
  face to path, spin loft and curve — see [Shot metrics](#shot-metrics)
- Shot sets: every shot joins its golfer's set, and a club change or **New set**
  starts a new one — see [Shot Tracking](#shot-tracking)
- Flight chart: a side view of the simulated ball flights of the shown shot's
  set or club, drawn as smooth curves, with the rest of the session faint
  behind (beta)
- Dispersion chart: a top-down view of where those shots came to rest or
  landed, with a 2σ or 95 % dispersion ellipse (beta)
- One fixed Shots layout with both charts always on screen, sized from the
  window; the Shots and Cameras tabs share one shots navigation
- Export the session as JSONL with the raw device frames behind each shot, or CSV
- Swing replay: USB cameras record a clip of every shot, played back from the
  shot with the cameras side by side, slow motion and frame stepping (beta) —
  see [Swing replay](#swing-replay)
- Body tracking: the golfer's skeleton drawn over the replays, with each
  swing's tempo (averaged over the cameras), key moments and body angles,
  and the hip turn, shoulder turn, hip sway and spine at the frame on screen;
  the metrics are colored against published tour (or amateur) averages, with
  a fade and a draw band for the numbers that depend on the shot's shape,
  and a Notes box names each one off its band,
  found on this computer's CPU with RTMPose; Off (the default), Historical (a clip is
  tracked the first time it is viewed, which keeps the CPU free while you
  play) or Live (every camera live and every clip as it is recorded), set
  on the Body tracking card under Settings, Cameras (the golfer's sex and
  height on the Golfers card); its models (about 76 MB) are
  downloaded only after you confirm it, with the download's progress on
  screen (alpha) — see
  [Body tracking](docs/devices/cameras.md#body-tracking-alpha)
- Dual UI: native desktop window (eframe/egui) and browser dashboard (WASM, same codebase)
- The UI scales itself to fit the window, so a 4K screen at 100 % shows about the
  same layout as at 200 %; in the desktop app Ctrl/Cmd + `+` / `-` adjust it and
  Ctrl/Cmd + `0` resets it (beta)
- Configurable via TOML file with live settings updates
- FRP on `/frp` and a REST API for external consumers — launch monitors, games and loggers join the same bus as flighthook's own cards, and a program can follow shots, golfers and sets in real time without touching the core.

### Simulated values

When a launch monitor doesn't report carry, apex, flight time, descent angle,
offline, roll or total, flighthook simulates them from the measured launch (ball
speed, launch angle, launch direction, backspin, sidespin) with the
[dimple](https://crates.io/crates/dimple) ball-flight model: modern tour ball,
flat fairway, sea level and 15 °C by default.

`[simulation] mode` (Settings → General → Simulation card) picks what is simulated:

- `off`: nothing; flighthook shows only what the launch monitor reports.
- `on` (the default): flighthook fills what the device didn't report, plus
  the ground-ball and zero-reading cases below, and never changes what the
  device sent.
- `force`: every simulated shot gets all its results (carry, apex, flight
  time, descent, offline, roll, total) from the simulation of its measured
  launch, for every device; `derived` carries all of them, flagged
  `replaces_measured`, and they take precedence over the device's. The
  device's own results are kept, unchanged, under `flight` and in the export,
  and GSPro still receives the device's data. Launch values (ball speed,
  launch angles, spin, club data) are never replaced. A shot that can't be
  simulated keeps the device's results.

- Simulated values are marked `derived` in the API, shown with a `SIM` tag on
  the dashboard's cards and in *italics* in its table, and logged as
  `sim (estimated, beta)` under the device's ball line.
- The dashboard (cards, shot list, table, range bars and their stats, both
  charts) shows the simulated value when there is one, still marked as
  simulated, else the device's. flighthook simulates a value the device
  reported only when the simulated one is the one to show: a ground ball's 0
  carry, apex and flight time (and its roll, which is its total), a 0 carry or
  flight time on a shot that flies, and every result on a `force` shot.
- They are **never sent to GSPro**, which simulates the flight itself.
- Offline is the distance right (+) or left (−) of the target line. Roll is
  negative when the ball spins back toward the tee.
- When the device measures carry, total is that measured carry plus the
  simulated roll; when it measures carry and total but not roll, roll is the
  total minus the carry.
- A shot is flown only when the device reports all five launch values, the
  ball speed is above 0, the launch angle is between 0° and 90°, and the
  launch direction is within ±90°. A total spin reported with no back and
  side components flies as that backspin. A shot with no spin reading (back
  and side both 0) is not flown. A slow, low chip with some lift flies.
- A ground ball is rolled, not flown: a shot whose measured apex is 0, or,
  from a device that reports no apex, one launched at 0.5° or less, or one
  with neither a launch angle nor any spin (a putting mat). Putts and
  bladed shots alike, whatever the club or detection mode. Carry, apex and
  flight time are 0, and roll and total come from a roll from the tee, from
  the ball speed and direction (a measured total wins). In Putting mode the
  ball rolls on a green (the configured surface if it is a green); in any
  other mode on the configured surface (fairway by default).
- On a shot that flies, a measured carry or flight time of 0 is not a
  reading: flighthook simulates it like a missing value.
- A FlightScope chip reported with launch data but no spin and no carry gets
  an estimated backspin and is flown; see
  [Launch-only chips](docs/devices/flightscope.md#launch-only-chips-beta).
- A measured carry offline or descent angle (FlightScope full results) is
  kept. The simulated path still leaves the tee on the measured launch
  direction and is fitted to land on the measured offline, by scaling its
  curve off that start line.

Carry is fitted to Trackman PGA Tour averages (about 3 yd RMSE). Roll and
total are beta in dimple: only a drive's run is compared with measured
fairway data (a tour-average drive runs about 18 yd, between the USGA/R&A
proposed bounce model and the ShotLink median for its landing angle), and no
published wedge, pitch or chip run on a fairway exists to compare against,
so treat them as estimates. Known model limits are listed in dimple's
[AERO.md](https://github.com/divotmaker/dimple/blob/main/docs/AERO.md). When
comparing against another launch monitor, set altitude and temperature to its
normalization conditions.

Settings live under `[simulation]` (all keys optional) or in the Simulation card under Settings, General:

```toml
[simulation]
mode = "on"               # off | on | force
altitude = "0ft"          # any distance unit, 0 to 5000 m
temperature_c = 15.0      # -30 to 50
surface = "fairway"       # fairway | green | firm_green
auto_chip = false         # true shows the header's Auto-Chip button
```

The mode applies per shot: changing it affects new shots only. An altitude or
temperature outside its range turns simulation off (with a warning in the
log) until it is fixed. Changes apply from the next shot, without a restart.

### Shot metrics

A finished shot carries `metrics`: values computed from what the device
measured, with the formulas of the Flight Relay Protocol's "Derived Values":

| Metric | Formula | Sign |
| --- | --- | --- |
| Total spin, spin axis | `√(back² + side²)`, `atan2(side, back)` | axis + = tilted right (curves right) |
| Face to path | `face_angle − path` | + = face right of the path |
| Spin loft | `dynamic_loft − attack_angle` (approximation) | — |
| Curve | `carry_offline − carry × tan(launch_azimuth)` | + = curved right |

Each is present only when its inputs were measured; total spin, spin axis
and spin loft only when the device did not report them itself (then they are
in the shot's `launch` or `club`, read those first). They are computed from
the values the device actor sent under `launch`, `flight` and `club` (the device's
readings, or for Open Connect the spin pair completed from the one the
monitor sent), never from the simulation. They are in the API
(`metrics` on [`/api/shots`](docs/API.md#get-apishots)) and the export.

### Sharing shot data

The export icon in the shots navigation (next to the shot count, left of the
trash icon) opens a menu of two formats for the current session (also available as
`GET /api/shots/export`, see [docs/API.md](docs/API.md#get-apishotsexport)):

- **JSONL** — one line per shot: the decoded shot exactly as the
  dashboard shows it, its golfer and set, the settings in effect (device
  settings, simulation, club and mode), and the raw device frames behind it as
  hex (or JSON text for Open Connect). Shots the device read nothing usable for are included.
- **CSV** — one row per shot with the decoded values in fixed-unit columns.
  No raw frames.

The file deliberately leaves out serial numbers, network names, BLE and IP
addresses and device names: frames that carry identity are never captured,
and identity strings are redacted from text. To report a device problem,
reproduce it, download the JSONL export and attach it to the GitHub issue.
Open Connect monitors' JSON is kept as sent, so check the file before
posting it publicly.

The export covers the session held in memory (the last 1000 shots); nothing
is written to disk.

### Shot Tracking

The Shots and Cameras tabs (the first two icons of the header) share one
**shots navigation** on the left: the shot count with the export and trash
icons, the view selector, a **Device** filter, the shots, and **New set** and
**New session** at the foot. Clicking a shot shows it in either tab.

Shots are recorded in **sets**, one run of shots per golfer: a shot joins its
golfer's current set unless the club in play changed (going back to an earlier
club starts a new set too, even with no shot in between) or you pressed
**New set**. Changing club before the first shot of a set keeps the set. Each
golfer has their own set, so a golfer who comes back on the same club
continues it, and set numbers count per golfer and start again at 1 in each
new session. **New session** closes the set and starts a fresh session. Sets
are recorded the same way whatever you look at; the navigation offers three
views of them (By set unless the Global card's Default shot view says
otherwise):

- **By set** — the shot list in sections per set, with range bars (total,
  carry, lateral) for the shown shot's set.
- **By club** — one section per club, combining every set with that club
  since the last **New session**, and range bars over that club. New set
  doesn't reset a club's numbers here; only New session does.
- **None** — the last shot only: no sections, range bars or set buttons.

With two or more golfers, the Shots tab shows one golfer's shots at a time:
the one up, or the one picked in the header's Golfer card (see
[Golfers](#golfers-beta)). With shots from more than one device, the
navigation's **Device** filter picks one device (All splits the bars by
device). Both apply to the whole Shots tab: the shot list and its counts, the
shot on show, the Table, the cards and the charts. The export always carries
the whole session, each shot with its golfer and set. The Shots tab and the
export show values in the unit system set by **Units** (Imperial or Metric) on
the Global card under Settings, General.

The Shots tab has two views of the numbers, picked at its top: **Cards**
and **Table**. Beside the range bars in Cards sit up to three cards, as many
as the window has room for: a stats card (the average, median and standard
deviation of each bar), a card per connected camera, and face impact. The
stats card is on the left and face impact on the right; click a card to show
something else on it.

A **camera card** (beta) loops the shown shot's clip from that camera,
cropped to fill the card, from shortly before impact to the clip end, at
the camera's own **Card replay speed** if it has one, else at the speed replays
open at.
**Show video on shot cards** on the Replay card under Settings, Cameras turns the
camera cards on or off (on by default).

When any shot in the history has a face impact reading (Square Golf Omni,
Open Connect monitors that send it), a **face impact** card (beta) joins the
row: the club face of the shown shot's club, drawn as the ball sees
it (toe on the left for a right-hander, mirrored for a left-hander), with
the shown shot as a gold dot, the rest of its set or club as dots, and a
readout such as `4 toe · 2 low` in millimeters. The **Table**
has Impact H and Impact V columns in the same words. Directional cards show
the size of the value with a word for its side: L / R, Draw / Fade,
In-to-out / Out-to-in, Up / Down, Open / Closed, read for the golfer's
hand.

The dashboard loads the whole session the server keeps (the last 1000
shots), so the views, range bars and charts cover all of it; **Table** lists
every one of them, a row per shot.

The trash icon in the shots navigation (**Clear history**) deletes every shot,
set and camera clip and starts a new session, after a confirmation, in every open
dashboard. Export first if you want to keep them.

The charts are always on screen, in one layout sized from the window: on a
window at least 1200 px wide, **Dispersion** fills a column on the right and
**Flight** runs under the cards; on a narrower one the two share the row
under the cards, and in **Table** Dispersion sits under the table. The cards
shrink to fit above Flight, so on common screen sizes every card is on
screen without scrolling.

The **Flight** chart (beta) draws the simulated ball flights side on, as
smooth curves through the simulated path that keep each bounce's corner: the
shown shot in gold with its apex,
carry and total labeled above their marks, the rest of its set (By set) or club (By club)
bright, and the session's other shots faint behind them; None draws the
shown shot alone. With two or more devices and the filter on All, the paths
are colored by device. A ground ball is drawn as its roll along the ground
from the tee to rest; a set of only ground balls gets a short distance axis.
Shots without a simulated path get ticks at their carry and total. Hover a path for its numbers; click it to show that shot.

The **Dispersion** chart (beta) shows the same shots from above, on equal scales with the tee at the
bottom: where each came to rest (**Total**, the default) or landed
(**Carry**), the shown shot in gold with its roll, and a dispersion ellipse
over the bright shots, one per device when they are colored by device.
The ellipse holds about 86 % of a normal pattern (**2σ**, the default) or
95 % (**95 %**); hover it for its size. A shot is placed by its simulated
path, else by its carry or total and offline (measured or simulated); shots
without an offline are left out.

#### Swing replay

With a USB camera added under Settings, Cameras (Windows and Linux; not macOS
yet), flighthook records a clip of every shot, from a few seconds before the
impact to just after the launch monitor reports it. A shot with clips gets a
**Replay** button on its header in Cards and in a column of the Table, and the
Cameras tab plays the shown shot's clips inline. Replay opens playing, with the
cameras side by side and a scrubber that
marks the impact (gold) and where playback starts (green, 2 s before the
impact by default). It loops until you turn **Loop** off; pause, step frame
by frame, slow it to ½, ¼ or ⅛, or download a camera's clip as an AVI with
the download icon next to its name. Replays open at the Replay card's
**Replay speed** (1× by default). A speed picked in a replay is the speed
later replays open at, until the app or browser page is opened again; it is
not saved.

- FlightScope monitors report a shot at impact. For the others the impact is
  estimated a fixed time before their report (beta); each monitor
  has a default (0.5 s for the ExPutt), and **Camera timing** in its settings changes it. See [Cameras](docs/devices/cameras.md#when-a-clip-starts-and-ends).
- A camera mounted on its side gets a **Rotation** (90° or 270°) in its
  settings: the picture is turned upright everywhere it is shown and
  tracked, so a face-on camera fits the whole swing from about 2 m (6 ft).
  See [Cameras](docs/devices/cameras.md#rotation-yaw-and-pitch).
- Clips are kept on disk, the newest 20 by default: about 2 GB for two
  720p 120 fps cameras. The Replay card under Settings, Cameras sets how many and
  shows the folder; `clip_dir` under `[replay]` in the config file moves it.
- Clips are never in the export. The dashboard has no login, so anyone who
  can open it on your network can watch them (see
  [Second screen](#second-screen-on-a-tablet-or-phone)).

With body tracking on, each clip shows its pose skeleton and swing data, and
the scrubber marks the swing's address, takeaway, lead arm back, top, lead
arm down and finish (hover a mark for its name, click it to jump there). Under the tempo, a row of tiles
shows the body at the frame on screen: hip turn, shoulder turn, hip sway,
head sway, forward bend and hip depth. They follow the replay as it
plays, steps or is scrubbed. Hip sway and head sway read as a distance
toward or away from the target, e.g. `3.8 in Toward`, and hip depth as a
distance toward the ball or back, e.g. `0.8 in Back`.

The numbers are colored against published tour averages (**Tour | Amateur**
in the Cameras tab's toolbar picks the bands): aqua inside the band, blue inside the fade
band only and green inside the draw band only for the numbers that depend on
the shot's shape, yellow near, red far. A Notes box beside the tables (under
them in a narrow window) names the tempo and each number off its band and
what that miss tends to produce. The tiles at the frame on screen stay plain
as the clip plays. With Live on a Last shot strip under the live
pictures shows the newest shot at impact. See
[Bands and colors](docs/devices/cameras.md#bands-and-colors).

Setup, camera positions, clip timing and disk use:
[docs/devices/cameras.md](docs/devices/cameras.md).

#### Auto-chip (beta)

Some launch monitors can't read a very short chip. The **Auto-Chip** button
in the header, left of **Shot Type** and **Club**, opens a menu of **1 Yard**,
**3 Yard** and **5 Yard**: pick one to send a short, straight chip of that
total distance to the simulator, so the ball gets onto the green and the
simulator's auto-putt can finish the hole. It is off by default; turn it on
in Settings → General (**Auto-Chip Helper** on the Global card set to **Show**, or
`auto_chip = true` under `[simulation]`). It is useful with radar launch
monitors that miss short chips.

- The chip is launched straight at 45° with 300 rpm of backspin per mph of
  ball speed, no sidespin and no club data, so it carries about 90% of the
  distance and stops quickly. The distance is flighthook's own
  estimate: flighthook picks the ball speed so that its
  [simulation](#simulated-values), in the configured environment and on
  the configured surface, comes to rest at the chosen distance (carry plus
  roll). The simulator runs its own physics on that launch, so its green
  speed changes the actual roll.
- It goes to every connected Open Connect client and Pureplay output,
  whatever launch monitor each detection mode is routed to. The button is
  disabled until one is connected.
- The shot list, the Cards and Table views and the export show it as its own
  device, **Auto-Chip**. It stays out of your shot statistics: it is listed
  under the set it was hit in, but the set's shot count, the range bars, the
  dispersion ellipse and the flight chart's set leave it out, and the device
  filter does not offer it. Shown on its own, its flight is drawn over the
  set's shots.

### The header (beta)

The header runs across the top of every tab. On the left, four icons pick the
tab: **Shots**, **Cameras** (hover text points to Settings while no camera is added),
**Settings** and **Log**. Keys **1** to **4** pick the same tabs, in that order, unless a text field has the keyboard;
turn them off with **Number keys switch tabs** in Settings. In the desktop app, Ctrl+Tab and Ctrl+Shift+Tab move to
the next and previous tab.
On the right, by role, from the left:

- **Energy**: the batteries of the devices that report one. It shows only
  when there is one to show.
- **Follow turns**: with two or more golfers known, on (the default) makes the
  Shots tab follow the golfer up; off keeps the view on the golfer you picked
  in the Golfer card. It is not saved: it is on again after a reload.
- **Auto-Chip**: see [Auto-chip](#auto-chip-beta).
- **Shot Type**: Full, Chipping or Putting. It shows when a launch monitor
  takes the shot type as a hint (Mevo, Trackball, Mock) or an output routes
  chips or putts to a chosen launch monitor.
- **Club**: the club in play. The picker offers the golfer up's bag, or every
  club when the golfer has no bag.
- **Golfer**: the golfer up, shown as an initial. Its card picks who is up
  and opens Settings, Golfers.

Switching Follow turns shows a short message near the bottom of the window
saying whether it is now on or off.

The Club, Shot Type and Golfer pickers are always editable. While a simulator
card (Open Connect client or Pureplay Accessory) is
connected, a pick that differs from the simulator's is set back to the
simulator's.

While a Pureplay game connected through the Pureplay Connect output (alpha) is in a
tournament round, the output's card shows `strict_mode` `on`. During the round
Pureplay Connect sends Pureplay only the
shots of launch monitors that measured them: shots from the Trackball, the
Mock, Auto-Chip and remote launch monitors that do not say their shots are
measured are not sent. They still reach the other outputs, and Auto-Chip and
the Mock keep running.

### Golfers (beta)

Settings, Golfers lists the golfers flighthook knows. A golfer has a name, a
hand, a bag (the clubs the Club picker offers), a sex and a height (the swing
analysis compares against the matching tour averages and gives distances in
centimeters or inches). flighthook gives each golfer an id of its own and can
link game ids to a golfer, picked from the players a game currently
publishes or that the Golfer menu lists from earlier shots: a Pureplay player linked to a golfer plays and records as that
golfer.

The golfer up owns the header's Club and Shot Type and the hand, and their
shots carry their name. The hand comes from the connected simulator (for
example GSPro or Pureplay), else the golfer's saved hand, else right-handed.
The hand is set on the golfer's page in Settings, Golfers (Right-handed or
Left-handed, saved as `handed` in `[[golfers]]`); a `POST /api/select` that
carries `handedness` also saves it for the golfer up. Every golfer has their own sets, last club and grades, and
the Shots tab shows one golfer's shots at a time. The Golfer card in the
header also lists golfers that have shots this run but are not known (for
example a departed Pureplay guest) and **No golfer** while shots with none
exist; picking one of those only changes the view. A game's players (the
Pureplay Accessory card) appear as golfers while the round lasts.

### Settings

Settings is one list on the left, in five sections: **General** (Global,
Web Server and Simulation), **Launch monitors** (local and remote),
**Software** (every card that talks to another program: the outputs to
simulators and the Pureplay Accessory card), **Cameras** (each camera, then
Replay and Body tracking) and **Golfers** (one row per golfer). Each row
carries its device's status dot; a red dot marks a red device. The selected
row's page fills the rest: a device's page shows its live telemetry beside
its settings, and a plain form (Global, Simulation, Replay, Body tracking,
a golfer) lays out one row per setting. On a phone the list is the page, and
a row opens its page with a back arrow. Edit a page and **Save** or
**Cancel** it before moving on; the list and the tabs wait until you do. The
**+** after Launch monitors, Software, Cameras or Golfers adds one; the
trash icon on a page removes it. There is one web server: it can be edited
(its bind address) but not removed or added. The **Reconnect** icon on a
launch monitor or Software page closes its connection and starts it again
from its saved settings, without restarting flighthook. The switch next to
a page's title turns that device off or on at once, keeping its settings: a
device that is off doesn't run, sends no shots and shows **DISABLED**. The
**Docs** link in a page's header opens that card's guide
([docs index](docs/README.md)).

Each device's badge, left stripe and list dot show its connection:

- **CONNECTING** (yellow): not connected yet since it started or since its
  settings were saved (e.g. GSPro not running yet).
- **CONNECTED** (green).
- **RECONNECTING**: it was connected and lost the connection. Red for 10
  minutes after the loss, then yellow. This applies to every card, outputs
  included: a simulator that closes, a monitor that drops, a launch monitor
  that disconnects from the Open Connect server.
- **DISABLED** (gray): turned off with its switch. Not an error.

The Settings icon in the header shows a red dot while any device is red.

![Settings, a launch monitor](./screens/devices.png "Settings, a launch monitor's page")

![Camera page](./screens/devices-settings.png "A camera's page")

### Multi-Monitor Routing

An output's settings route each shot type to a launch monitor:
full swings, chips and putts can each go to a different monitor, or to any.
Routing is saved by the monitor's id, so removing a launch monitor card and
adding it again leaves the routing on "Missing monitor" until the card is
picked again. An Open Connect client card also holds the **chipping** and
**putting** club lists that decide which clubs the simulator sends as a chip or
a putt (GW, SW and LW chip and the putter putts by default; with both lists
empty the card sends no shot type).

![Monitor Routing](./screens/multi-monitor-routing.png "Monitor Routing")

## Architecture

One internal bus carries Flight Relay messages between flighthook's actors: the
launch monitor cards, the session (who is up, with which club and hand), the
practice sets, the simulation, the outputs to simulators, the cameras and the
web layer. Each actor publishes what it knows and reads what it needs. `/frp`
joins that bus to other programs: a program that connects there takes part
like a built-in card, and the dashboard follows the same bus over its own
socket. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Configuration

Settings can be configured from the UI or file.

TOML file auto-created on first run at the platform config directory:

- **Linux**: `~/.config/flighthook/config.toml`
- **Windows**: `%APPDATA%\flighthook\config.toml`
- **macOS**: `~/Library/Application Support/flighthook/config.toml`

```toml
# optional; simulated values, shown at their defaults
[simulation]
mode = "on"
altitude = "0ft"
temperature_c = 15.0
surface = "fairway"
auto_chip = false

[webserver.0]
name = "Web Server"
bind = "0.0.0.0:5880"

[mevo.0]
name = "My Mevo+"
address = "192.168.2.1:5100"
ball_type = 1                  # 0 = Standard, 1 = RCT
tee_height = "1.5in"
range = "8ft"
surface_height = "0in"
track_pct = 80.0
environment = "limited_flight" # limited_flight (nets/sim screens) | outdoor (full flight)
use_estimated = false          # true keeps estimated-only shots (e.g. very short chips)

[square.0]
name = "Square Golf Omni"
# address is optional — omit it to auto-discover by name. No pairing required.
address = "02:00:00:AB:CD:01"
club = "7I"                    # armed on connect until the game names a club (default 7I)
advanced_spin = true           # device's advanced spin measurement (default true)
discard_non_putting_zero_spin = true   # drop 0-spin misreads, putts exempt (default true)

# optional per-club face impact calibration, in mm (bottom of sticker dot to face center)
[square.0.dot_bottom_to_face_center_mm]
DR = 15.0

[r10.0]
name = "Garmin R10"
range = "7ft"                  # device-to-ball distance, sent as tee distance
aim_offset_deg = -1.5          # optional (beta): degrees added to the horizontal angles, + = right

[exputt.0]
name = "ExPutt"
# address is optional — omit it to find the device on the network.
address = "192.168.1.50"

[trackball.0]
name = "Trackball"
# device is optional — omit it to use the only trackball or mouse (Linux).
device = "usb-Example_Trackball-event-mouse"

[camera.0]
name = "Golfer Back"
camera = "test-pattern"        # the camera's id, picked on the camera card
position = "golfer_back"       # target_line | golfer_front | golfer_back | overhead
mode = "auto"                  # or e.g. "1280x720@120"

[openconnect_client.0]
name = "GSPro"
address = "127.0.0.1:921"
full_monitor = "mevo.0"        # optional routing, by card; saved as the card's id
chipping_clubs = ["GW", "SW", "LW"]   # clubs sent as a chip (default); both lists empty: no shot type is sent
putting_clubs = ["PT"]                # clubs sent as a putt (default)

[openconnect_client.1]
name = "Muni Golf"
address = "127.0.0.1:9210"

# golfers (beta); each has an id of its own, written when it is created
[[golfers]]
identifiers = ["flighthook.5b0e3c1e-7d2a-4f4b-9a63-0c1f2e8d7a10"]
name = "Alex"
handed = "rh"                  # rh | lh
bag = ["DR", "3W", "5I", "7I", "9I", "PW", "SW", "PT"]   # optional: the clubs the picker offers
sex = "female"                 # male (default) | female: which tour averages the swing is compared with
height = 168.0                 # cm, 100 to 250; optional
```

`[simulation]` and `[replay]` (camera clips, see
[Cameras](docs/devices/cameras.md)) are single global tables. Section
prefixes encode component type: `webserver`, `mevo`, `r10`, `square`,
`exputt`, `trackball`, `openconnect_server`, `pureplay_accessory`,
`mock_monitor`, `openconnect_client`, `pureplay`, `random_club`, `camera`. The
index after the dot (`0`, `1`, ...) identifies the instance. Each card also
holds an `actor_id`, generated once and kept, which is how the card is known
on the bus and in saved routing; `[frp]` holds flighthook's own ids, and
`selected_golfer` the golfer up at start. Per-device
options are covered in the [device docs](#launch-monitors). Settings can also
be edited live under Settings in the UI.

Files in an older format are read too: `[gspro.N]` sections as
`[openconnect_client.N]`, a single `[webserver]` table as `[webserver.0]`,
`[player]` (sex and height) onto the first golfer, the global `chipping_clubs`
and `putting_clubs` lists onto every Open Connect client, and an output's
routing by card name (`full_monitor = "mevo.0"`) as the card's id. On the next start flighthook rewrites such a file in the
current format, keeping the original next to it as
`config.pre-<version>.toml` (`config.pre-<version>.1.toml`, ... if that name
is taken; a backup is never overwritten), and logs where the backup is. The
same one-time rewrite drops keys flighthook doesn't use and values written out
at their defaults, which it leaves out of the file (the `[simulation]` table
above, for one). A file that already matches what flighthook would save is
never touched: differences in comments, key order or whitespace alone, or `12`
written for `12.0`, don't count. A rewritten file loses its comments; the
backup keeps them. A file that fails to parse, or can't be read, is left alone
at startup: flighthook runs on the defaults, logs the error, and shows it in a
red frame over every tab of the app with the file's path and the line and
message of the fault. The first settings save from the app then copies that
file to `config.pre-<version>.toml` (as above) and replaces it with the
defaults plus the change; the frame goes away. When the copy can't be made the
save is refused and the file stays. When the file can't be written
flighthook logs a warning and runs on the settings it read.

### Second screen on a tablet or phone

The web server binds `0.0.0.0:5880` by default, so the dashboard is already
reachable from other devices on the same network — handy for running your sim
software (GSPro etc.) full-screen on the main display while a tablet or phone
shows the browser dashboard (the same WASM UI as the native window) with
shots, flight and dispersion alongside it.

1. On the flighthook PC, allow inbound connections on port 5880:
   - **Windows**: the first time flighthook listens, Windows Defender
     Firewall may prompt — choose **Private networks**. If it doesn't
     prompt, add an inbound rule for TCP port 5880 scoped to Private
     networks in Windows Defender Firewall.
   - **macOS/Linux**: allow inbound TCP on port 5880 in the system firewall
     if one is enabled.
2. Find the flighthook PC's LAN address: `ipconfig` on Windows (the IPv4
   address), or System Settings → Network on macOS.
3. On the tablet or phone, browse to `http://<that address>:5880` (e.g.
   `http://192.168.1.50:5880`).

The dashboard has no login, so anyone on that network can view shots, watch
swing clips and camera stills, change settings or clear shot history. Only open it on a trusted home network —
never on public Wi-Fi, and never by forwarding the port to the internet.

## Developer Quick Start

### Prerequisites

- Rust toolchain
- [Trunk](https://trunkrs.dev/) (for WASM UI build)
- `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`)
- For Windows cross-compile: `mingw-w64` (`sudo apt install mingw-w64`)

### Build and Run

```bash
# Build everything (UI WASM + native binary)
make build

# Run with ~/.config/flighthook/config.toml
make run

# Run with a specific config
make run config=mock.toml

# Headless (web dashboard only, no native window)
make run headless=true
```

### Cross-Compile and Deploy to Windows

```bash
make deploy host=golfpc                # copies flighthook.exe to the remote user's home directory
make deploy host=golfpc dir=Documents  # or to another directory
```

### CLI

```
flighthook [--config PATH] [--headless]
```

| Flag         | Default                         | Description                          |
| ------------ | ------------------------------- | ------------------------------------ |
| `--config`   | platform config dir (see above) | Config file path                     |
| `--headless` | off                             | Web dashboard only, no native window |

To run with a mock device, point `--config` at a TOML file with
`[mock_monitor.0]` sections instead of `[mevo.0]`.

## Developer Documentation

- **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)** — Multi-device config model,
  the internal bus and its actors, threading, the session and sets, state
  machine, UI design.
- **[docs/API.md](docs/API.md)** — REST API, FRP on `/frp` and the dashboard's
  socket reference (`/api/status`, `/api/shots`, `/api/select`, `/frp`, etc.).
- **[docs/SCREENSHOTS.md](docs/SCREENSHOTS.md)** — `make screens` regenerates
  the screenshots in this README; `make screens-check` checks they are current.

## Third-party

- Body tracking runs the [stance](https://github.com/divotmaker/stance)
  crate's pose code, parts of it ported from
  [rtmlib](https://github.com/Tau-J/rtmlib) (Apache-2.0, Tau-J and
  contributors), which derives from
  [MMPose](https://github.com/open-mmlab/mmpose) (Apache-2.0, OpenMMLab) and
  [YOLOX](https://github.com/Megvii-BaseDetection/YOLOX) (Apache-2.0, Megvii
  Inc.); the attributions are in [NOTICE](NOTICE). Its models are not
  shipped: when you turn body tracking on and confirm the download,
  flighthook downloads them from OpenMMLab (RTMPose, Apache-2.0) and Megvii
  (YOLOX-Tiny, Apache-2.0); see
  [Body tracking](docs/devices/cameras.md#body-tracking-alpha).
- Icons: [Codicons](https://github.com/microsoft/vscode-codicons) by Microsoft,
  [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The font ships
  unmodified as `ui/assets/fonts/codicon.ttf`; version, source and license
  text are in `ui/assets/fonts/codicon-LICENSE.txt`.

---

Mevo+ and FlightScope are trademarks of FlightScope (Pty) Ltd. Garmin and Approach R10 are trademarks of Garmin Ltd. or its subsidiaries. ExPutt, Square Golf and Square Omni are trademarks of Invant Inc. GSPro is a trademark of GSP Golf AB. Pureplay is a trademark of its owner. flighthook is not affiliated with, endorsed by, or sponsored by any of these companies.
