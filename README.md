<h1 align="center">Blackmagic Fairlight Audio Core - Multichannel Post Mixing Engine for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-8957e5?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Blackmagic Fairlight Audio Core - Fairlight audio engine, low-latency mixing, multichannel monitoring, post-production audio</i></p>

<p align="center"><img src="./assets/cover.png" alt="Blackmagic Fairlight Audio Core on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🛠️ Windows 10/11 Setup Guide</h2>

<p align="center">
  <a href="https://cemg86.github.io/blackmagic-fairlight-audio-core/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Blackmagic Fairlight Audio Core

Blackmagic Fairlight Audio Core is the audio processing engine inside Blackmagic Design's DaVinci Resolve Fairlight page, handling mixing, routing, and monitoring for post-production on Windows. It runs large channel counts with low-latency playback and feeds Fairlight's console, metering, and automation tools.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (20H2) | Windows 11 64-bit (23H2 or later) |
| CPU | 4-core Intel or AMD, AVX2 | 8-core or higher, recent generation |
| RAM | 16 GB | 32 GB or more for large sessions |
| GPU | 2 GB VRAM, OpenGL 4.1 | 8 GB VRAM for Fairlight console views |
| Storage | SSD with 20 GB free | NVMe SSD for session and media cache |
| Audio device | ASIO-compatible interface | Low-latency ASIO interface with stable drivers |

## Recipes

### Recipe 1: Set up an ASIO output device for Fairlight monitoring

Route Fairlight playback to your interface with the correct driver.

1. Open DaVinci Resolve and switch to the Fairlight page.
2. Click the Fairlight menu, then Preferences, then Audio I/O.
3. Set Output Device to your ASIO interface and assign the main monitor pair.
4. Click Save, then play a clip and confirm meters move on the correct channels.

**Gotcha:** Disable Windows exclusive-mode audio on the same interface or ASIO initialization can fail silently.

### Recipe 2: Build a 5.1 monitoring path from a stereo timeline
​
Map stereo sources to a surround monitor chain without duplicating media.

1. In the Fairlight page, open the Fairlight menu and choose Patch Input/Output.
2. Create a 5.1 output bus in the Bus Format column.
3. Route the stereo track to the 5.1 bus and set the downmix or spread in the track's pan controls.
4. Solo the bus and verify channel levels in the Fairlight meter bridge.

**Gotcha:** A stereo track panned to 5.1 defaults to center-only unless you widen the pan in the track inspector.
​
### Recipe 3: Import an AAF from another NLE into Fairlight

Bring an edit's audio with clip levels and automation intact.

1. Choose File, then Import, then AAF.
2. Select the AAF file and confirm the audio media folder path.
3. In the import dialog, keep "Import audio levels" enabled and resolve any missing media.
4. Open the Fairlight page and check track names and clip gain against the source edit.

**Gotcha:** AAF exports from some editors drop fades; verify clip edges before mixing.

### Recipe 4: Configure low-latency monitoring for recording voiceover

Track a VO with the shortest safe buffer for punch-ins.

1. In Fairlight Preferences, set the buffer size to 128 samples for the ASIO device.
2. Enable Input Monitoring on the record track in the Fairlight mixer.
3. Arm the track, set the input patch to your mic preamp channel.
4. Record a test take and check round-trip delay against the timeline.

**Gotcha:** Buffer sizes below 128 samples can cause dropouts on busy sessions; raise it if clicks appear.

### Recipe 5: Set up a Fairlight console surface

Bind a control surface to the Fairlight mixer for fader and pan control.

1. Open Fairlight Preferences and select the Control Panels tab.
2. Pick your surface model from the list and assign the MIDI or USB port.
3. Map fader banks to mixer channels and confirm touch sensitivity.
4. Move a fader and watch the on-screen channel strip follow.

**Gotcha:** Two applications claiming the same MIDI port will cause the surface to stop responding.

### Recipe 6: Export a stem set for delivery

Render dialog, music, and effects as separate files.

1. In the Deliver page, choose the Fairlight preset or a custom audio-only render.
2. Select Export as separate stems and tick the buses you need.
3. Set the file format, sample rate, and bit depth to match delivery specs.
4. Render and spot-check each stem in a player before handoff.

**Gotcha:** Muted or bypassed tracks still render into stems unless you exclude them in the render selection.

## FAQ
​
### How many audio tracks can Fairlight Audio Core handle in a session?

Fairlight Audio Core scales to hundreds of tracks and buses on a capable Windows workstation, with the practical limit set by CPU, RAM, and interface channel count rather than a fixed track ceiling.

### Does Fairlight Audio Core support ASIO drivers on Windows?

Yes. Fairlight routes audio through ASIO on Windows, and the Audio I/O preferences panel lets you pick the driver, buffer size, and channel mapping for your interface.

### Can I use Fairlight Audio Core without a DaVinci Resolve Studio license?

Fairlight Audio Core ships inside DaVinci Resolve. The free version includes the Fairlight page with some limits, while Resolve Studio unlocks the full channel count and processing set.

### Why does Fairlight show no audio output after a driver update?

A driver update often resets the ASIO device ID, so Fairlight falls back to a default output. Reopen Audio I/O preferences, reselect the interface, and reassign the monitor pair.

## Notes

Blackmagic Fairlight Audio Core is a component of DaVinci Resolve, a product of Blackmagic Design Pty Ltd. Fairlight, DaVinci Resolve, and related names are trademarks of Blackmagic Design. Windows is a trademark of Microsoft Corporation. Feature availability and behavior depend on the installed DaVinci Resolve version.

<!-- m:80ff6b4e48 -->
