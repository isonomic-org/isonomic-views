// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Formats, plurals and date-times by the reader's locale and zone.

use std::collections::BTreeMap;

use views_expr::{CLOCK, LOCALE, Limits, Locale, Plural, Value, clock_value_in, eval_str};

/// 2026-11-14 23:30:00 UTC.
const T: f64 = 1_794_699_000.0;

fn at(src: &str, locale: &str, offset: i32, zone: Option<&str>) -> String {
    let mut scope = BTreeMap::new();
    scope.insert(LOCALE.to_string(), Value::str(locale));
    scope.insert(CLOCK.to_string(), clock_value_in(T, offset, zone));
    eval_str(src, &scope, Limits::default())
        .unwrap_or_else(|e| panic!("{src}: {e}"))
        .to_text()
}

fn in_(locale: &str, src: &str) -> String {
    at(src, locale, 0, None)
}

#[test]
fn numbers_follow_the_readers_locale() {
    assert_eq!(in_("en-US", "number(1234567.891, 2)"), "1,234,567.89");
    assert_eq!(in_("de-DE", "number(1234567.891, 2)"), "1.234.567,89");
    assert_eq!(in_("de-CH", "number(1234567.891, 2)"), "1’234’567.89");
    assert_eq!(in_("fr-FR", "number(-1234.5, 1)"), "-1\u{202f}234,5");
    assert_eq!(in_("en-IN", "number(12345678)"), "1,23,45,678");
    assert_eq!(in_("pl", "number(1234)"), "1234");
    assert_eq!(in_("pl", "number(12345)"), "12\u{a0}345");
    assert_eq!(in_("de", "percent(0.256, 1)"), "25,6\u{a0}%");
    assert_eq!(in_("tr", "percent(0.25)"), "%25");
    assert_eq!(in_("de", "compact(2500000)"), "2,5\u{a0}Mio.");
    // German keeps thousands whole in the short form and spells them out in the long one.
    assert_eq!(in_("de", "compact(1234)"), "1234");
    assert_eq!(in_("de", "compact(1234, 'long')"), "1,2 Tausend");
    assert_eq!(in_("hi", "compact(1000000000)"), "1\u{a0}अ॰");
    assert_eq!(in_("hi", "compact(100000000000)"), "1\u{a0}ख॰");
    assert_eq!(in_("hi", "compact(1000000000, 'long')"), "1 अरब");
    assert_eq!(in_("ja", "compact(123456789)"), "1.2億");
    assert_eq!(in_("en", "compact(1234, 'long')"), "1.2 thousand");
    assert_eq!(in_("fr", "compact(3000000, 'long')"), "3 millions");
    // A locale with no data is written in English.
    assert_eq!(in_("tlh", "number(1234.5, 1)"), "1,234.5");
    assert_eq!(in_("", "currency(5)"), "$5.00");
}

#[test]
fn money_takes_its_currencys_decimals_and_the_readers_marks() {
    assert_eq!(in_("en", "currency(1234.5, 'JPY')"), "¥1,235");
    assert_eq!(in_("en", "currency(1234.5, 'KWD')"), "KWD 1,234.500");
    assert_eq!(in_("en", "currency(-1234.5, 'BHD')"), "-BHD 1,234.500");
    assert_eq!(in_("en", "currency(1234.5, 'CLF')"), "CLF 1,234.5000");
    assert_eq!(in_("en", "currency(-5, 'EUR')"), "-€5.00");
    assert_eq!(in_("de", "currency(-1234.5, 'EUR')"), "-1.234,50\u{a0}€");
    assert_eq!(
        in_("fr", "currency(1234.5, 'EUR')"),
        "1\u{202f}234,50\u{a0}€"
    );
    assert_eq!(in_("nl", "currency(-5.5, 'EUR')"), "€\u{a0}-5,50");
    assert_eq!(in_("pt-BR", "currency(1234.5, 'BRL')"), "R$\u{a0}1.234,50");
    assert_eq!(in_("ja", "currency(1234, 'JPY')"), "￥1,234");
    assert_eq!(in_("de", "currency(5, 'USD', 0)"), "5\u{a0}$");
    assert_eq!(in_("de", "currency(pow(10, 400), 'EUR')"), "∞\u{a0}€");
    assert_eq!(in_("de", "currency(null)"), "\u{2014}");
    assert_eq!(in_("de", "number(sqrt(-1))"), "\u{2014}");
    // Very small and very large magnitudes.
    assert_eq!(in_("en", "currency(0.0000001, 'USD')"), "$0.00");
    assert_eq!(
        in_("de", "number(pow(10, 21))"),
        "1.000.000.000.000.000.000.000"
    );
}

#[test]
fn plurals_follow_the_readers_rules() {
    let pl = "plural(n, {one: '# plik', few: '# pliki', many: '# plików', other: '# pliku'})";
    for (n, want) in [
        ("1", "1 plik"),
        ("3", "3 pliki"),
        ("5", "5 plików"),
        ("22", "22 pliki"),
        ("1.5", "1,5 pliku"),
    ] {
        assert_eq!(in_("pl", &pl.replace("n,", &format!("{n},"))), want, "{n}");
    }
    let ru = "plural(21, {one: 'файл', few: 'файла', many: 'файлов'})";
    assert_eq!(in_("ru", ru), "21 файл");
    // A category the record lacks falls back to other, and an exact key wins.
    let en = "plural(n, {'=0': 'no seats', one: '# seat', other: '# seats'})";
    assert_eq!(in_("en", &en.replace("n,", "0,")), "no seats");
    assert_eq!(in_("en", &en.replace("n,", "1,")), "1 seat");
    assert_eq!(in_("en", &en.replace("n,", "1234,")), "1,234 seats");
    assert_eq!(in_("en", "plural(3, {one: 'a'})"), "3");
    // The three-argument form keeps working: one for the category one, else the other.
    assert_eq!(in_("en", "plural(1, 'seat', 'seats')"), "1 seat");
    assert_eq!(in_("fr", "plural(0, 'siège', 'sièges')"), "0 siège");
    assert_eq!(in_("de", "plural(2.5, 'Platz', 'Plätze')"), "2,5 Plätze");
    // Markup characters stay text.
    assert_eq!(in_("en", "plural(2, {other: '# <b>'})"), "2 <b>");
    let l = Locale::of("ru");
    assert_eq!(l.plural(3.0), Plural::Few);
    assert_eq!(l.plural_categories().last(), Some(&Plural::Other));
    // A language without number and date data still has its own plural rule.
    let ar = "plural(n, {zero: 'z', one: 'o', two: 't', few: 'f', many: 'm', other: 'x'})";
    let ar_of = |n: i32| in_("ar", &ar.replace("plural(n", &format!("plural({n}")));
    assert_eq!(
        [0, 1, 2, 3, 10, 11, 99, 100, 103].map(ar_of),
        [
            "0 z", "1 o", "2 t", "3 f", "10 f", "11 m", "99 m", "100 x", "103 f"
        ]
    );
    assert_eq!(Locale::of("ar-EG").tag(), "en");
    // French, Spanish, Italian and Portuguese take `many` for whole millions.
    let fr = "plural(1000000, {one: '# fichier', many: '# de fichiers', other: '# fichiers'})";
    assert_eq!(in_("fr", fr), "1\u{202f}000\u{202f}000 de fichiers");
    assert_eq!(
        in_(
            "it",
            "plural(2, {one: 'file', many: 'di file', other: 'file'})"
        ),
        "2 file"
    );
}

#[test]
fn dates_take_the_readers_names_and_order() {
    let d = "date(2027, 3, 14)";
    assert_eq!(in_("en", &format!("formatDate({d})")), "Mar 14, 2027");
    assert_eq!(in_("en-GB", &format!("formatDate({d})")), "14 Mar 2027");
    assert_eq!(
        in_("de", &format!("formatDate({d}, 'long')")),
        "14. März 2027"
    );
    assert_eq!(in_("de", &format!("formatDate({d})")), "14.03.2027");
    assert_eq!(
        in_("es", &format!("formatDate({d}, 'full')")),
        "domingo, 14 de marzo de 2027"
    );
    assert_eq!(
        in_("ru", &format!("formatDate({d}, 'long')")),
        "14 марта 2027 г."
    );
    assert_eq!(in_("ru", &format!("formatDate({d}, 'MMMM')")), "март");
    // A short month next to a day takes the form a date writes, alone the standalone one.
    assert_eq!(
        in_("ru", &format!("formatDate({d}, 'medium')")),
        "14 мар. 2027 г."
    );
    assert_eq!(
        in_("ru", "formatDate(date(2027, 5, 14), 'medium')"),
        "14 мая 2027 г."
    );
    assert_eq!(
        in_("ru", "formatDate(date(2027, 5, 14), 'd MMM')"),
        "14 мая"
    );
    assert_eq!(in_("ru", "formatDate(date(2027, 5, 14), 'MMM')"), "май");
    assert_eq!(
        in_("ja", &format!("formatDate({d}, 'long')")),
        "2027年3月14日"
    );
    assert_eq!(
        in_("fr", &format!("formatDate({d}, 'EEEE d MMMM')")),
        "dimanche 14 mars"
    );
    assert_eq!(in_("en", &format!("formatDate({d}, 'short')")), "3/14/27");
    assert_eq!(in_("ko", "formatTime(13 * 3600, 'short')"), "오후 1:00");
    assert_eq!(in_("en", "formatTime(13 * 3600, 'short')"), "1:00 PM");
    assert_eq!(in_("de", "formatTime(13 * 3600, 'medium')"), "13:00:00");
}

#[test]
fn date_times_are_shown_in_the_readers_zone() {
    // 23:30 UTC is 00:30 the next day in Paris in winter.
    let paris = |src: &str| at(src, "fr", 60, Some("Europe/Paris"));
    assert_eq!(paris("formatDateTime(now())"), "15 nov. 2026 00:30");
    assert_eq!(
        paris("formatDateTime(now(), 'full')"),
        "dimanche 15 novembre 2026 00:30 Europe/Paris"
    );
    assert_eq!(
        paris("formatDateTime(now(), 'long')"),
        "15 novembre 2026 00:30 GMT+1"
    );
    // Written in another zone: moved into the reader's, which is named.
    assert_eq!(
        paris("formatDateTime('2027-03-14T09:30Z')"),
        "14 mars 2027 10:30 GMT+1"
    );
    // Written in the reader's own zone, or in none: shown as written, without a zone.
    assert_eq!(
        paris("formatDateTime('2027-03-14T09:30+01:00')"),
        "14 mars 2027 09:30"
    );
    assert_eq!(
        paris("formatDateTime('2027-03-14T09:30')"),
        "14 mars 2027 09:30"
    );
    let ny = |src: &str| at(src, "en-US", -300, Some("America/New_York"));
    assert_eq!(ny("formatDateTime(now())"), "Nov 14, 2026, 6:30 PM");
    assert_eq!(
        ny("formatDateTime(now(), 'yyyy-MM-dd HH:mm xxx zzzz')"),
        "2026-11-14 18:30 -05:00 America/New_York"
    );
    assert_eq!(ny("formatDateTime(null)"), "\u{2014}");
    assert_eq!(
        ny("formatDateTime(date(2027, 1, 2), 'short')"),
        "1/2/27, 12:00 AM"
    );
    // The zone changes while the view is open: the next evaluation sees the new one.
    assert_eq!(
        at("formatDateTime(now(), 'HH:mm z')", "en", 120, None),
        "01:30 GMT+2"
    );
}

#[test]
fn relative_time_follows_the_host_clock() {
    let en = |src: &str| in_("en", src);
    assert_eq!(en("relativeTime(now() - 180)"), "3 minutes ago");
    assert_eq!(en("relativeTime(now() + 7200)"), "in 2 hours");
    assert_eq!(en("relativeTime(now())"), "now");
    assert_eq!(en("relativeTime('2026-11-14T23:00Z')"), "30 minutes ago");
    assert_eq!(en("relativeTime(today())"), "today");
    assert_eq!(en("relativeTime(addDays(today(), -3))"), "3 days ago");
    assert_eq!(en("relativeTime('2026-12-14')"), "in 1 month");
    assert_eq!(in_("de", "relativeTime(now() - 86400 * 2)"), "vor 2 Tagen");
    assert_eq!(in_("ru", "relativeTime(now() - 120)"), "2 минуты назад");
    assert_eq!(en("relativeTime(null)"), "\u{2014}");
    // Without a clock there is no now to count from.
    let none: BTreeMap<String, Value> = BTreeMap::new();
    assert_eq!(
        eval_str("relativeTime(5)", &none, Limits::default()),
        Ok(Value::Null)
    );
}
