"""List interface names from public SDK headers and the eslogger catalog. No event subscription."""
from pathlib import Path
import re
import subprocess

def read(*args):
    return subprocess.check_output(args, text=True).strip()

def main():
    sdk = Path(read("xcrun", "--show-sdk-path")) / "System/Library/Frameworks"
    ax = (sdk / "ApplicationServices.framework/Frameworks/HIServices.framework/Headers/AXNotificationConstants.h").read_text()
    ws = (sdk / "AppKit.framework/Headers/NSWorkspace.h").read_text()
    es = read("/usr/bin/eslogger", "--list-events").splitlines()
    groups = [
        ("Endpoint Security", es, "Names that the installed eslogger tool accepts. These are notification types, not a log of observed events."),
        ("Workspace", re.findall(r"^APPKIT_EXTERN.*?\b(NSWorkspace\w+Notification)\b", ws, re.M),
         "NSWorkspace.h declarations, including any deprecated names. Some overlap other sources."),
        ("Accessibility", re.findall(r"^#define\s+(kAX\w+Notification)\b", ax, re.M),
         "AXNotificationConstants.h declarations. Individual apps and controls support different subsets."),
    ]
    print("# Mac event names\n")
    print("macOS", read("sw_vers","-productVersion"), "with SDK", read("xcrun","--show-sdk-version"))
    print("\nThis list covers three interfaces. It excludes app-specific events and other frameworks. No listener was started.\n")
    for title, names, note in groups:
        assert names and len(set(names)) == len(names)
        print("##", title, "("+str(len(names))+")\n")
        print(note, end="\n\n")
        for name in sorted(names):
            print("- `"+name+"`")
        print()

if __name__ == "__main__":
    main()
