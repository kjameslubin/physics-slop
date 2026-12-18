# What a learner can observe on macOS

[Event names from three interfaces](events.md) · [Finder command signatures and classes](finder.md) · [Isolated shell experiment](probe.py)

A command, a notification and an outcome answer different questions. A learner that sees only the changes can miss failed actions. A dictionary of commands can help it design tests, even when the app emits no event for an action.

## Which sources answer which questions?

| Source | Observable information | Limits |
|---|---|---|
| [Unified logging](https://developer.apple.com/documentation/os/viewing-log-messages) | Diagnostic messages from apps and the OS | Only what components log and the reader can access |
| [Endpoint Security](https://developer.apple.com/documentation/endpointsecurity/event-types) | Process and file operations such as exec, exit, open, readdir, chdir and rename | A directory read event identifies the directory. It does not contain the listing. Live [eslogger](https://developer.apple.com/videos/play/wwdc2022/110345/) needs superuser access and Full Disk Access. |
| [FSEvents](https://developer.apple.com/library/archive/documentation/Darwin/Conceptual/FSEvents_ProgGuide/UsingtheFSEventsFramework/UsingtheFSEventsFramework.html) | Changes to a directory tree | Events can be combined. Recheck the relevant paths. |
| [Workspace](https://developer.apple.com/documentation/appkit/nsworkspace) | App launches, activation, termination, mounted volumes, sleep, wake and active Space changes | Coarse lifecycle information |
| [Accessibility](https://developer.apple.com/documentation/applicationservices/carbon_accessibility/notifications) | Window creation, focus, menus, selection, title, value and layout changes | App and control support vary. Cross-app access requires permission. |
| [AppleScript](https://support.apple.com/guide/script-editor/record-actions-scpedt1009/mac) | Scriptable commands and properties. Some apps can record actions. | Recording is app specific. |
| [Distributed notifications](https://developer.apple.com/documentation/foundation/distributednotificationcenter) | Messages apps explicitly post for other processes | There is no universal dictionary of app messages. |
| [zsh hooks](https://zsh.sourceforge.io/Doc/Release/Functions.html) | Interactive command boundaries and directory changes in a participating shell | A directory change hook alone misses failures. |
| [Disk Arbitration](https://developer.apple.com/library/archive/documentation/DriversKernelHardware/Conceptual/DiskArbitrationProgGuide/ArbitrationBasics/ArbitrationBasics.html) and [IOKit](https://developer.apple.com/documentation/iokit/1514362-ioserviceaddmatchingnotification) | Disks appearing or disappearing and matching device changes | Hardware and driver dependent |
| [Network framework](https://developer.apple.com/documentation/network/nwpathmonitor) | Network path availability and changes | No description of what the user is doing online |
| [AppKit input events](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/EventOverview/MonitoringEvents/MonitoringEvents.html) and [ScreenCaptureKit](https://developer.apple.com/documentation/screencapturekit/capturing-screen-content-in-macos) | Input events or a stream of visible changes, subject to permissions | Can include sensitive information. Neither is needed for the shell trial. |

## Test in a temporary directory

The experiment starts in directory a. The script supplies each action. The exit status and the directory change hook are separate observations. The last two columns allow the experimenter to verify the shell state.

| Command | Exit status | chpwd calls | Current | Previous |
|---|---:|---:|---|---|
| `cd ../b` | 0 | 1 | b | a |
| `cd missing` | 1 | 0 | b | a |
| `cd -` | 0 | 1 | a | b |

To test partial observation, give the learner only the requested actions, exit codes and change notifications. Hide the last two columns. Allow a current-directory query at a cost. Compare predictions with and without the exit codes and with and without memory of prior commands. Score exact state after each step and count queries.

## Reproduce locally

Run these from this folder on macOS with the command line developer tools and Python 3. The scripts list public interface names, parse the bundled Finder dictionary and run a disposable child shell. They install no background listener and do not read any personal activity.

```sh
python3 -B inventory.py
python3 -B dictionary.py
python3 -B probe.py
```
