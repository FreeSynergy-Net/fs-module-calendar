//! The written form of a system date: reads back what `Display` writes, refuses everything else.

use fs_kernel_types::coded::Coded;
use fs_kernel_types::{BasicValue, Date};
use fs_module_calendar_systems::{CalendarCode, CalendarSystem, SystemDate};

fn system(name: &str) -> CalendarSystem {
    CalendarSystem::parse(name).expect("registered")
}

fn code<T: std::fmt::Debug>(r: Result<T, Coded<CalendarCode>>) -> CalendarCode {
    r.expect_err("must be refused").code()
}

#[test]
fn written_form_reads_back_to_the_same_day() {
    for name in [
        "gregory",
        "hebrew",
        "chinese",
        "islamic-umalqura",
        "coptic",
        "japanese",
    ] {
        for gregorian in [(1999, 12, 31), (2024, 2, 29), (2026, 12, 25)] {
            let day = SystemDate::from_gregorian(
                system(name),
                Date::parse(&format!(
                    "{:04}-{:02}-{:02}",
                    gregorian.0, gregorian.1, gregorian.2
                ))
                .expect("date"),
            )
            .expect("counted");
            let back: SystemDate = day.to_string().parse().expect("reads back");
            assert_eq!(back, day, "{day}");
        }
    }
}

#[test]
fn written_form_refuses_what_is_not_that_shape() {
    for text in [
        "",
        " ",
        "gregory",
        "2026-12-25",
        "2026-12-25 ",
        "2026-12-25  gregory",
        " 2026-12-25 gregory",
        "2026-12 gregory",
        "2026-12-25-01 gregory",
        "+2026-12-25 gregory",
        "2026-1x-25 gregory",
        "2026-12-2５ gregory",
        "2026--12-25 gregory",
        "2026-L12-25 gregory",
        "2026-12LL-25 gregory",
        "1234567-12-25 gregory",
        "2026-12-25 gregory ",
        "2026-1-25 gregory",
        "2026-012-025 gregory",
        "02026-12-25 gregory",
        "-0000-12-25 gregory",
        "5787-4-5 hebrew",
        "2026-12-25\tgregory",
    ] {
        assert_eq!(
            code(text.parse::<SystemDate>()),
            CalendarCode::DateText,
            "{text:?}"
        );
    }
}

#[test]
fn written_form_keeps_the_other_refusals_of_construction() {
    assert_eq!(
        code("2026-12-25 nosuchcalendar".parse::<SystemDate>()),
        CalendarCode::UnknownSystem
    );
    assert_eq!(
        code("2026-14-01 gregory".parse::<SystemDate>()),
        CalendarCode::MonthNumber
    );
    assert_eq!(
        code("2026-12-32 gregory".parse::<SystemDate>()),
        CalendarCode::NoSuchDate
    );
    assert_eq!(
        code("2026-02-30 gregory".parse::<SystemDate>()),
        CalendarCode::NoSuchDate
    );
    assert_eq!(
        code("2026-03L-01 gregory".parse::<SystemDate>()),
        CalendarCode::NoSuchDate
    );
}
