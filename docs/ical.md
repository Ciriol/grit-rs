# iCal import (RFC 5545)

`grit-rs ical import FILE|DIR|-` imports VTODO/VEVENT entries from iCalendar files (Google Calendar, Apple, Thunderbird…) as grit tasks:

- tasks are attached under their `DUE`/`DTSTART` date node (created if needed),
- `STATUS:COMPLETED` marks the task as checked,
- upsert by `UID`: existing tasks are updated, never deleted,
- a directory is scanned recursively (`.ics` files only), `-` reads stdin,
- a summary is printed: created / updated / unchanged / skipped, plus warnings.

Example:

```ics
BEGIN:VCALENDAR
VERSION:2.0
BEGIN:VTODO
UID:buy-milk@example.com
SUMMARY:Buy milk
DUE;VALUE=DATE:20261220
END:VTODO
END:VCALENDAR
```

```console
$ grit-rs ical import example.ics
created: 1, updated: 0, unchanged: 0, skipped: 0
```
