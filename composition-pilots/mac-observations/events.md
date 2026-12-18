# Mac event names

macOS 15.5 with SDK 15.5

This list covers three interfaces. It excludes app-specific events and other frameworks. No listener was started.

## Endpoint Security (104)

Names that the installed eslogger tool accepts. These are notification types, not a log of observed events.

- `access`
- `authentication`
- `authorization_judgement`
- `authorization_petition`
- `btm_launch_item_add`
- `btm_launch_item_remove`
- `chdir`
- `chroot`
- `clone`
- `close`
- `copyfile`
- `create`
- `cs_invalidated`
- `deleteextattr`
- `dup`
- `exchangedata`
- `exec`
- `exit`
- `fcntl`
- `file_provider_materialize`
- `file_provider_update`
- `fork`
- `fsgetpath`
- `gatekeeper_user_override`
- `get_task`
- `get_task_inspect`
- `get_task_name`
- `get_task_read`
- `getattrlist`
- `getextattr`
- `iokit_open`
- `kextload`
- `kextunload`
- `link`
- `listextattr`
- `login_login`
- `login_logout`
- `lookup`
- `lw_session_lock`
- `lw_session_login`
- `lw_session_logout`
- `lw_session_unlock`
- `mmap`
- `mount`
- `mprotect`
- `od_attribute_set`
- `od_attribute_value_add`
- `od_attribute_value_remove`
- `od_create_group`
- `od_create_user`
- `od_delete_group`
- `od_delete_user`
- `od_disable_user`
- `od_enable_user`
- `od_group_add`
- `od_group_remove`
- `od_group_set`
- `od_modify_password`
- `open`
- `openssh_login`
- `openssh_logout`
- `proc_check`
- `proc_suspend_resume`
- `profile_add`
- `profile_remove`
- `pty_close`
- `pty_grant`
- `readdir`
- `readlink`
- `remote_thread_create`
- `remount`
- `rename`
- `screensharing_attach`
- `screensharing_detach`
- `searchfs`
- `setacl`
- `setattrlist`
- `setegid`
- `seteuid`
- `setextattr`
- `setflags`
- `setgid`
- `setmode`
- `setowner`
- `setregid`
- `setreuid`
- `settime`
- `setuid`
- `signal`
- `stat`
- `su`
- `sudo`
- `tcc_modify`
- `trace`
- `truncate`
- `uipc_bind`
- `uipc_connect`
- `unlink`
- `unmount`
- `utimes`
- `write`
- `xp_malware_detected`
- `xp_malware_remediated`
- `xpc_connect`

## Workspace (21)

NSWorkspace.h declarations, including any deprecated names. Some overlap other sources.

- `NSWorkspaceActiveSpaceDidChangeNotification`
- `NSWorkspaceDidActivateApplicationNotification`
- `NSWorkspaceDidChangeFileLabelsNotification`
- `NSWorkspaceDidDeactivateApplicationNotification`
- `NSWorkspaceDidHideApplicationNotification`
- `NSWorkspaceDidLaunchApplicationNotification`
- `NSWorkspaceDidMountNotification`
- `NSWorkspaceDidPerformFileOperationNotification`
- `NSWorkspaceDidRenameVolumeNotification`
- `NSWorkspaceDidTerminateApplicationNotification`
- `NSWorkspaceDidUnhideApplicationNotification`
- `NSWorkspaceDidUnmountNotification`
- `NSWorkspaceDidWakeNotification`
- `NSWorkspaceScreensDidSleepNotification`
- `NSWorkspaceScreensDidWakeNotification`
- `NSWorkspaceSessionDidBecomeActiveNotification`
- `NSWorkspaceSessionDidResignActiveNotification`
- `NSWorkspaceWillLaunchApplicationNotification`
- `NSWorkspaceWillPowerOffNotification`
- `NSWorkspaceWillSleepNotification`
- `NSWorkspaceWillUnmountNotification`

## Accessibility (37)

AXNotificationConstants.h declarations. Individual apps and controls support different subsets.

- `kAXAnnouncementRequestedNotification`
- `kAXApplicationActivatedNotification`
- `kAXApplicationDeactivatedNotification`
- `kAXApplicationHiddenNotification`
- `kAXApplicationShownNotification`
- `kAXCreatedNotification`
- `kAXDrawerCreatedNotification`
- `kAXElementBusyChangedNotification`
- `kAXFocusedUIElementChangedNotification`
- `kAXFocusedWindowChangedNotification`
- `kAXHelpTagCreatedNotification`
- `kAXLayoutChangedNotification`
- `kAXMainWindowChangedNotification`
- `kAXMenuClosedNotification`
- `kAXMenuItemSelectedNotification`
- `kAXMenuOpenedNotification`
- `kAXMovedNotification`
- `kAXResizedNotification`
- `kAXRowCollapsedNotification`
- `kAXRowCountChangedNotification`
- `kAXRowExpandedNotification`
- `kAXSelectedCellsChangedNotification`
- `kAXSelectedChildrenChangedNotification`
- `kAXSelectedChildrenMovedNotification`
- `kAXSelectedColumnsChangedNotification`
- `kAXSelectedRowsChangedNotification`
- `kAXSelectedTextChangedNotification`
- `kAXSheetCreatedNotification`
- `kAXTitleChangedNotification`
- `kAXUIElementDestroyedNotification`
- `kAXUnitsChangedNotification`
- `kAXValueChangedNotification`
- `kAXWindowCreatedNotification`
- `kAXWindowDeminiaturizedNotification`
- `kAXWindowMiniaturizedNotification`
- `kAXWindowMovedNotification`
- `kAXWindowResizedNotification`

