# Changelog

Version = tag.

## 0.0.1 (not released)

- Added (AI-assisted by Claude Sonnet 5.5): `SystemDate` reads its written form (`FromStr`, the inverse of `Display`: `5787-04L-05 hebrew`) and the code `date-text` for text that is not that shape; so a date input can turn what was typed into the checked object. Other refusals stay those of `SystemDate::new`.
- Workspace born (AI-written, Claude Sonnet 5.5): the library crate `fs-module-calendar-systems` moved here from the observance module, where it was `fs-module-observance-calendar-systems` (before that `fs-lib-calendar-systems`): code and tests are unchanged, only the crate name takes the family prefix of this module. It converts a day between calendar systems (`CalendarSystem`, 15 systems by BCP 47 keyword over `icu_calendar`, `SystemDate`), knows the week of a system (`Week`, `WeekRule`, `WeekPreference`), the ordered months of a year (`System::months_of`) and the shape of a month (`MonthShape`), and computes Western and Orthodox Easter (`Computus`); failures are `Coded<CalendarCode>`. Nothing was published and no consumer existed, so no other repo moves.
