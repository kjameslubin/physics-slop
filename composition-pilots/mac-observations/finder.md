# Finder scripting dictionary

The bundled dictionary declares 25 commands and 32 classes, including legacy declarations.
These are interface declarations. They do not imply that a notification exists for each action. No command was executed.

[Apple guide to scripting dictionaries](https://support.apple.com/guide/script-editor/scpedt1126/mac)

## Command signatures

A question mark marks an optional argument. A dash means that no result type is declared.

| Command | Arguments | Return type |
|---|---|---|
| open | object (specifier), using? (specifier), with properties? (record) | — |
| print | object (specifier), with properties? (record) | — |
| quit | — | — |
| activate | object? (specifier) | — |
| close | object (specifier) | — |
| count | object (specifier), each (type) | integer |
| data size | object (specifier), as? (type) | integer |
| delete | object (specifier) | specifier |
| duplicate | object (specifier), to? (location specifier), replacing? (boolean), routing suppressed? (boolean), exact copy? (boolean) | specifier |
| exists | object (specifier) | boolean |
| make | new (type), at (location specifier), to? (specifier), with properties? (record) | specifier |
| move | object (specifier), to (location specifier), replacing? (boolean), positioned at? (list), routing suppressed? (boolean) | specifier |
| select | object (specifier) | — |
| openVirtualLocation | object (text) | — |
| copy | — | — |
| sort | object (specifier), by (property) | specifier |
| clean up | object (specifier), by? (property) | — |
| eject | object? (specifier) | — |
| empty | object? (specifier), security? (boolean) | — |
| erase | object (specifier) | — |
| reveal | object (specifier) | — |
| update | object (specifier), necessity? (boolean), registering applications? (boolean) | — |
| restart | — | — |
| shut down | — | — |
| sleep | — | — |

## Object classes

| Class | Parent | Directly declared properties |
|---|---|---|
| application | — | clipboard, name, visible, frontmost, selection, insertion location, product version, version, startup disk, desktop, trash, home, computer container, Finder preferences |
| item | — | name, displayed name, name extension, extension hidden, index, container, disk, position, desktop position, bounds, label index, locked, kind, description, comment, size, physical size, creation date, modification date, icon, URL, owner, group, owner privileges, group privileges, everyones privileges, information window, properties, class |
| container | item | entire contents, expandable, expanded, completely expanded, container window |
| computer-object | item | — |
| disk | container | id, capacity, free space, ejectable, local volume, startup, format, journaling enabled, ignore privileges |
| folder | container | — |
| desktop-object | container | — |
| trash-object | container | warns before emptying |
| file | item | file type, creator type, stationery, product version, version |
| alias file | file | original item |
| application file | file | id, suggested size, minimum size, preferred size, accepts high level events, has scripting terminology, opens in Classic |
| document file | file | — |
| internet location file | file | location |
| clipping | file | clipping window |
| package | item | — |
| window | — | id, position, bounds, titled, name, index, closeable, floating, modal, resizable, zoomable, zoomed, visible, collapsed, properties |
| Finder window | window | target, current view, icon view options, list view options, column view options, toolbar visible, statusbar visible, pathbar visible, sidebar width |
| desktop window | Finder window | — |
| information window | window | item, current panel |
| preferences window | window | current panel |
| clipping window | window | — |
| process | — | name, visible, frontmost, file, file type, creator type, accepts high level events, accepts remote events, has scripting terminology, total partition size, partition space used |
| application process | process | application file |
| desk accessory process | process | desk accessory file |
| preferences | — | window, icon view options, list view options, column view options, folders spring open, delay before springing, desktop shows hard disks, desktop shows external hard disks, desktop shows removable media, desktop shows connected servers, new window target, folders open in new windows, folders open in new tabs, new windows open in column view, all name extensions showing |
| label | — | name, index, color |
| icon family | — | large monochrome icon and mask, large 8 bit mask, large 32 bit icon, large 8 bit icon, large 4 bit icon, small monochrome icon and mask, small 8 bit mask, small 32 bit icon, small 8 bit icon, small 4 bit icon |
| icon view options | — | arrangement, icon size, shows item info, shows icon preview, text size, label position, background picture, background color |
| column view options | — | text size, shows icon, shows icon preview, shows preview column, discloses preview pane |
| list view options | — | calculates folder sizes, shows icon preview, icon size, text size, sort column, uses relative dates |
| column | — | index, name, sort direction, width, minimum width, maximum width, visible |
| alias list | — | — |
