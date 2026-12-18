"""Read Finder's bundled public scripting definition without opening Finder or sending events."""
from pathlib import Path
from xml.etree import ElementTree

def main():
    sdef = Path("/System/Library/CoreServices/Finder.app/Contents/Resources/Finder.sdef")
    doc = ElementTree.parse(sdef)
    commands = doc.findall(".//command")
    classes = doc.findall(".//class")
    print("# Finder scripting dictionary\n")
    print(f"The bundled dictionary declares {len(commands)} commands and {len(classes)} classes, including legacy declarations.")
    print("These are interface declarations. They do not imply that a notification exists for each action. No command was executed.\n")
    print("[Apple guide to scripting dictionaries](https://support.apple.com/guide/script-editor/scpedt1126/mac)\n")
    print("## Command signatures\n")
    print("A question mark marks an optional argument. A dash means that no result type is declared.\n")
    print("| Command | Arguments | Return type |\n|---|---|---|")
    for command in commands:
        args = []
        for param in command:
            if param.tag not in ("direct-parameter", "parameter"):
                continue
            arg = param.get("name", "object")
            if param.get("optional") == "yes":
                arg += "?"
            args.append(arg+" ("+param.get("type","unspecified")+")")
        result = command.find("result")
        output = result.get("type","unspecified") if result is not None else "—"
        print("|", command.get("name"), "|", ", ".join(args) or "—", "|", output, "|")
    print("\n## Object classes\n")
    print("| Class | Parent | Directly declared properties |\n|---|---|---|")
    for cls in classes:
        props = [p.get("name") for p in cls.findall("property")]
        print("|", cls.get("name"), "|", cls.get("inherits","—"), "|", ", ".join(props) or "—", "|")

if __name__ == "__main__":
    main()
