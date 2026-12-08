# iCal import (RFC 5545)

`grit-rs ical import FILE|DIR|-` imports VTODO/VEVENT entries from iCalendar files (Google Calendar, Apple, Thunderbird…) as grit tasks:

- tasks are attached under their `DUE`/`DTSTART` date node (created if needed),
- `STATUS:COMPLETED` marks the task as checked,
- upsert by `UID`: existing tasks are updated, never deleted,
- a directory is scanned recursively (`.ics` files only), `-` reads stdin,
- a summary is printed: created / updated / unchanged / skipped, plus warnings.

Example: `test-2026-12-06.ics` at the repository root.
