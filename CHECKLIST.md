# Checklist: fs-module-calendar

Idea: the calendar module: the calendar systems (Hebrew, Islamic, Julian, Chinese and more), the week and the shape of a month, and the Easter dates, as libraries first; later the module that answers "which numbers does this day have in that system" for every program. Appointments are the event module's, not this one's.

These are the open items for this repo.

- [ ] First landing of this repo: root commit on an unreviewed branch with a green check, then main at that sha; the default branch is set by the user. No tag, no release caller until the module has content.
- [ ] The crate `fs-module-calendar-systems` moved here from the observance module (where it was `fs-module-observance-calendar-systems`, before that `fs-lib-calendar-systems`); the observance repo drops its copy in its own head after this has landed.
- [ ] Week object: the week stays in the natives of this module first and becomes the crate `fs-object-week` when a second module uses it; never in `fs-kernel-types`.
- [ ] Module commands from the calendar cut (`calendar.system.list`, `calendar.month.shape`, `calendar.day.convert`, reads only) once the module pair exists; the calendar-grid columns and day-number override as data are the components lane's head.
- [ ] A person's first day of the week and weekend are a setting (person, then region from the locale, then the system); the day names come from ONE DateNames source, text objects seeded once from CLDR/ICU with source and version named.
- [ ] Every shipped system has offset 0 (index 0 = Monday) for now; each registry row must carry its own day 0 (the Hebrew and Islamic weeks count from Sunday) before day names bind to indices.
- [ ] `Week::weekday_of` ignores `WeekRule`; once a month-bound row can exist it must follow the rule or refuse it.
- [ ] After this crate is renamed in the family naming of the calendar module (module repo name decided), re-check the semver caller.
- [ ] OB-1 (LC-1: built 15.12.2026 in fs-lib-calendar-systems, moved here as `fs-module-calendar-systems`; open: review and a green CI on Windows at this repo): adapter over `icu_calendar` and a computus crate: a calendar system is a name from data mapping to an ICU4X calendar; a system date converts to and from the shared date type; Western and Orthodox Easter (Orthodox = Julian computus mapped to Gregorian); conformance kit run; no own calendar arithmetic.
- [ ] Review: the month number of a `SystemMonth` is the ICU4X month number (Hebrew Tishri = 1, leap Adar I = leap 5, Chinese leap months repeat the number they follow); decide whether programs need named months instead.
- [ ] `System` rows live in one table in `registry.rs` (shipped default); decide whether the list becomes a catalog entry (data) instead of a code table.
- [x] Rust floor: `rust-version` is 1.95 in the workspace (the project floor; `icu_calendar` 2.4.0 needs 1.88, `computus` 2.0.0 needs 1.81, so no reason above it) (done 25.12.2026).
- [ ] LC-2: helpers for anniversaries (next_after, age_on, missing-day rule as data) once OB-2 needs them.
- [ ] The cited Easter tables (Wikipedia "List of dates for Easter", after van Gent) come from the same algorithm family; add a second, independent source (church calendars) when one is at hand.
- [ ] N1: the Easter tables in `tests/data` come from one non-independent source (Wikipedia / van Gent); add a second source before release.
- [ ] Cited values for the minor systems (tabular Hijri, Persian, Coptic, Ethiopic, Indian, ROC, Buddhist, Japanese): months and days are only covered by round trips and the kit.
- [ ] 21.12. Add a second Easter source before release · Easter tables come from one source that is not independent
- [ ] 21.12. Calendar systems library · Split: calendar-systems library and sun library; exact pins with deny list first; the project's minimum Rust version rises in one step; one registry for calendar names from the standard keyword list
- [ ] 21.12. Calendar systems library after the rename round · ICU4X adapter, computus and a test kit for the calendar systems library; starts after rename round R-2
- [ ] 21.12. Catalog entry for the calendar registry rows · The 15 system rows sit in one table in the code; a card asks whether they become a catalog entry
- [ ] 21.12. Decide on named months · Month number of a SystemMonth is the ICU4X number; decide whether programs need named months (decision needed)
- [ ] 21.12. LC-2: anniversary helpers · next_after, age_on and the missing-day rule as data, once the observance module needs them
- [ ] 21.12. Rule shape for the data package importer · Per country: names, dayoff, zones, langs, days or states; examples fixed date, Easter offset, nth weekday, relative weekday; DE, AT, CH and US first

Prepared with the help of an AI assistant (Claude).
