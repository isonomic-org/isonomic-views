// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Conventions of English and the languages of western Europe, from the Unicode CLDR.

use super::{Data, plural::Rule, relative::Words};

const NB: &str = "\u{a0}";

pub(crate) const EN: Data = Data {
    tag: "en",
    decimal: ".",
    group: ",",
    minus: "-",
    min_group: 1,
    indian: false,
    percent: "#%",
    currency: "-¤#",
    space: " ",
    symbols: &[],
    compact: &[(3, "K"), (6, "M"), (9, "B"), (12, "T")],
    compact_long: &[
        (3, " thousand"),
        (6, " million"),
        (9, " billion"),
        (12, " trillion"),
    ],
    plural: Rule::OneInteger,
    months: "January|February|March|April|May|June|July|August|September|October|November|December",
    months_short: "Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec",
    months_of: None,
    months_short_of: None,
    days: "Monday|Tuesday|Wednesday|Thursday|Friday|Saturday|Sunday",
    days_short: "Mon|Tue|Wed|Thu|Fri|Sat|Sun",
    am: "AM",
    pm: "PM",
    dates: [
        "M/d/yy",
        "MMM d, yyyy",
        "MMMM d, yyyy",
        "EEEE, MMMM d, yyyy",
    ],
    month_day: "MMM d",
    year_month: "MMMM yyyy",
    times: ["h:mm a", "h:mm:ss a"],
    at: ", ",
    relative: Words {
        past: "{} ago",
        future: "in {}",
        now: "now",
        today: "today",
        units: [
            "second|seconds",
            "minute|minutes",
            "hour|hours",
            "day|days",
            "week|weeks",
            "month|months",
            "year|years",
        ],
    },
};

pub(crate) const EN_GB: Data = Data {
    tag: "en-gb",
    am: "am",
    pm: "pm",
    dates: [
        "dd/MM/yyyy",
        "d MMM yyyy",
        "d MMMM yyyy",
        "EEEE d MMMM yyyy",
    ],
    month_day: "d MMM",
    times: ["HH:mm", "HH:mm:ss"],
    ..EN
};

pub(crate) const EN_IN: Data = Data {
    tag: "en-in",
    indian: true,
    compact: &[(3, "K"), (5, "L"), (7, "Cr")],
    compact_long: &[(3, " thousand"), (5, " lakh"), (7, " crore")],
    am: "am",
    pm: "pm",
    dates: ["dd/MM/yy", "d MMM yyyy", "d MMMM yyyy", "EEEE, d MMMM yyyy"],
    month_day: "d MMM",
    ..EN
};

pub(crate) const EN_CA: Data = Data {
    tag: "en-ca",
    symbols: &[("CAD", "$"), ("USD", "US$")],
    dates: [
        "yyyy-MM-dd",
        "MMM d, yyyy",
        "MMMM d, yyyy",
        "EEEE, MMMM d, yyyy",
    ],
    ..EN
};

pub(crate) const EN_AU: Data = Data {
    tag: "en-au",
    symbols: &[("AUD", "$"), ("USD", "US$")],
    am: "am",
    pm: "pm",
    dates: ["d/M/yy", "d MMM yyyy", "d MMMM yyyy", "EEEE d MMMM yyyy"],
    month_day: "d MMM",
    ..EN
};

pub(crate) const DE: Data = Data {
    tag: "de",
    decimal: ",",
    group: ".",
    percent: "#\u{a0}%",
    currency: "-#\u{a0}¤",
    space: NB,
    compact: &[(6, "\u{a0}Mio."), (9, "\u{a0}Mrd."), (12, "\u{a0}Bio.")],
    compact_long: &[
        (3, " Tausend"),
        (6, " Million| Millionen"),
        (9, " Milliarde| Milliarden"),
        (12, " Billion| Billionen"),
    ],
    months: "Januar|Februar|März|April|Mai|Juni|Juli|August|September|Oktober|November|Dezember",
    months_short: "Jan.|Feb.|März|Apr.|Mai|Juni|Juli|Aug.|Sept.|Okt.|Nov.|Dez.",
    days: "Montag|Dienstag|Mittwoch|Donnerstag|Freitag|Samstag|Sonntag",
    days_short: "Mo.|Di.|Mi.|Do.|Fr.|Sa.|So.",
    dates: [
        "dd.MM.yy",
        "dd.MM.yyyy",
        "d. MMMM yyyy",
        "EEEE, d. MMMM yyyy",
    ],
    month_day: "d. MMM",
    times: ["HH:mm", "HH:mm:ss"],
    relative: Words {
        past: "vor {}",
        future: "in {}",
        now: "jetzt",
        today: "heute",
        units: [
            "Sekunde|Sekunden",
            "Minute|Minuten",
            "Stunde|Stunden",
            "Tag|Tagen",
            "Woche|Wochen",
            "Monat|Monaten",
            "Jahr|Jahren",
        ],
    },
    ..EN
};

pub(crate) const DE_CH: Data = Data {
    tag: "de-ch",
    decimal: ".",
    group: "’",
    percent: "#%",
    currency: "¤\u{a0}#;¤-#",
    ..DE
};

pub(crate) const DE_AT: Data = Data {
    tag: "de-at",
    group: NB,
    currency: "-¤\u{a0}#",
    months: "Jänner|Februar|März|April|Mai|Juni|Juli|August|September|Oktober|November|Dezember",
    months_short: "Jän.|Feb.|März|Apr.|Mai|Juni|Juli|Aug.|Sep.|Okt.|Nov.|Dez.",
    ..DE
};

pub(crate) const FR: Data = Data {
    tag: "fr",
    decimal: ",",
    group: "\u{202f}",
    percent: "#\u{202f}%",
    currency: "-#\u{a0}¤",
    space: NB,
    compact: &[
        (3, "\u{a0}k"),
        (6, "\u{a0}M"),
        (9, "\u{a0}Md"),
        (12, "\u{a0}Bn"),
    ],
    compact_long: &[
        (3, " mille"),
        (6, " million| millions"),
        (9, " milliard| milliards"),
        (12, " billion| billions"),
    ],
    plural: Rule::French,
    months: "janvier|février|mars|avril|mai|juin|juillet|août|septembre|octobre|novembre|décembre",
    months_short: "janv.|févr.|mars|avr.|mai|juin|juil.|août|sept.|oct.|nov.|déc.",
    days: "lundi|mardi|mercredi|jeudi|vendredi|samedi|dimanche",
    days_short: "lun.|mar.|mer.|jeu.|ven.|sam.|dim.",
    dates: [
        "dd/MM/yyyy",
        "d MMM yyyy",
        "d MMMM yyyy",
        "EEEE d MMMM yyyy",
    ],
    month_day: "d MMM",
    times: ["HH:mm", "HH:mm:ss"],
    at: " ",
    relative: Words {
        past: "il y a {}",
        future: "dans {}",
        now: "maintenant",
        today: "aujourd’hui",
        units: [
            "seconde|secondes",
            "minute|minutes",
            "heure|heures",
            "jour|jours",
            "semaine|semaines",
            "mois",
            "an|ans",
        ],
    },
    ..EN
};

pub(crate) const FR_CA: Data = Data {
    tag: "fr-ca",
    group: NB,
    percent: "#\u{a0}%",
    symbols: &[("CAD", "$"), ("USD", "$\u{a0}US")],
    dates: [
        "yyyy-MM-dd",
        "d MMM yyyy",
        "d MMMM yyyy",
        "EEEE d MMMM yyyy",
    ],
    times: ["HH 'h' mm", "HH 'h' mm 'min' ss 's'"],
    ..FR
};

pub(crate) const FR_CH: Data = Data {
    tag: "fr-ch",
    dates: ["dd.MM.yy", "d MMM yyyy", "d MMMM yyyy", "EEEE, d MMMM yyyy"],
    ..FR
};

pub(crate) const ES: Data = Data {
    tag: "es",
    decimal: ",",
    group: ".",
    min_group: 2,
    percent: "#\u{a0}%",
    currency: "-#\u{a0}¤",
    space: NB,
    compact: &[
        (3, "\u{a0}mil"),
        (6, "\u{a0}M"),
        (9, "\u{a0}mil\u{a0}M"),
        (12, "\u{a0}B"),
    ],
    compact_long: &[
        (3, " mil"),
        (6, " millón| millones"),
        (9, " mil millones"),
        (12, " billón| billones"),
    ],
    plural: Rule::Spanish,
    months: "enero|febrero|marzo|abril|mayo|junio|julio|agosto|septiembre|octubre|noviembre|diciembre",
    months_short: "ene|feb|mar|abr|may|jun|jul|ago|sept|oct|nov|dic",
    days: "lunes|martes|miércoles|jueves|viernes|sábado|domingo",
    days_short: "lun|mar|mié|jue|vie|sáb|dom",
    am: "a.\u{a0}m.",
    pm: "p.\u{a0}m.",
    dates: [
        "d/M/yy",
        "d MMM yyyy",
        "d 'de' MMMM 'de' yyyy",
        "EEEE, d 'de' MMMM 'de' yyyy",
    ],
    month_day: "d MMM",
    year_month: "MMMM 'de' yyyy",
    times: ["H:mm", "H:mm:ss"],
    relative: Words {
        past: "hace {}",
        future: "dentro de {}",
        now: "ahora",
        today: "hoy",
        units: [
            "segundo|segundos",
            "minuto|minutos",
            "hora|horas",
            "día|días",
            "semana|semanas",
            "mes|meses",
            "año|años",
        ],
    },
    ..EN
};

pub(crate) const ES_MX: Data = Data {
    tag: "es-mx",
    decimal: ".",
    group: ",",
    min_group: 1,
    currency: "-¤#",
    symbols: &[("MXN", "$"), ("USD", "USD")],
    dates: [
        "dd/MM/yy",
        "d MMM yyyy",
        "d 'de' MMMM 'de' yyyy",
        "EEEE, d 'de' MMMM 'de' yyyy",
    ],
    ..ES
};

pub(crate) const IT: Data = Data {
    tag: "it",
    decimal: ",",
    group: ".",
    percent: "#%",
    currency: "-#\u{a0}¤",
    space: NB,
    compact: &[(6, "\u{a0}Mln"), (9, "\u{a0}Mrd"), (12, "\u{a0}Bln")],
    compact_long: &[
        (3, " mille| mila"),
        (6, " milione| milioni"),
        (9, " miliardo| miliardi"),
        (12, " mille miliardi"),
    ],
    plural: Rule::Italian,
    months: "gennaio|febbraio|marzo|aprile|maggio|giugno|luglio|agosto|settembre|ottobre|novembre|dicembre",
    months_short: "gen|feb|mar|apr|mag|giu|lug|ago|set|ott|nov|dic",
    days: "lunedì|martedì|mercoledì|giovedì|venerdì|sabato|domenica",
    days_short: "lun|mar|mer|gio|ven|sab|dom",
    dates: ["dd/MM/yy", "d MMM yyyy", "d MMMM yyyy", "EEEE d MMMM yyyy"],
    month_day: "d MMM",
    times: ["HH:mm", "HH:mm:ss"],
    relative: Words {
        past: "{} fa",
        future: "tra {}",
        now: "ora",
        today: "oggi",
        units: [
            "secondo|secondi",
            "minuto|minuti",
            "ora|ore",
            "giorno|giorni",
            "settimana|settimane",
            "mese|mesi",
            "anno|anni",
        ],
    },
    ..EN
};

pub(crate) const PT: Data = Data {
    tag: "pt",
    decimal: ",",
    group: ".",
    percent: "#%",
    currency: "-¤\u{a0}#",
    space: NB,
    compact: &[
        (3, "\u{a0}mil"),
        (6, "\u{a0}mi"),
        (9, "\u{a0}bi"),
        (12, "\u{a0}tri"),
    ],
    compact_long: &[
        (3, " mil"),
        (6, " milhão| milhões"),
        (9, " bilhão| bilhões"),
        (12, " trilhão| trilhões"),
    ],
    plural: Rule::French,
    months: "janeiro|fevereiro|março|abril|maio|junho|julho|agosto|setembro|outubro|novembro|dezembro",
    months_short: "jan.|fev.|mar.|abr.|mai.|jun.|jul.|ago.|set.|out.|nov.|dez.",
    days: "segunda-feira|terça-feira|quarta-feira|quinta-feira|sexta-feira|sábado|domingo",
    days_short: "seg.|ter.|qua.|qui.|sex.|sáb.|dom.",
    dates: [
        "dd/MM/yyyy",
        "d 'de' MMM 'de' yyyy",
        "d 'de' MMMM 'de' yyyy",
        "EEEE, d 'de' MMMM 'de' yyyy",
    ],
    month_day: "d 'de' MMM",
    year_month: "MMMM 'de' yyyy",
    times: ["HH:mm", "HH:mm:ss"],
    relative: Words {
        past: "há {}",
        future: "em {}",
        now: "agora",
        today: "hoje",
        units: [
            "segundo|segundos",
            "minuto|minutos",
            "hora|horas",
            "dia|dias",
            "semana|semanas",
            "mês|meses",
            "ano|anos",
        ],
    },
    ..EN
};

pub(crate) const PT_PT: Data = Data {
    tag: "pt-pt",
    group: NB,
    min_group: 2,
    currency: "-#\u{a0}¤",
    plural: Rule::Italian,
    dates: [
        "dd/MM/yy",
        "dd/MM/yyyy",
        "d 'de' MMMM 'de' yyyy",
        "EEEE, d 'de' MMMM 'de' yyyy",
    ],
    relative: Words {
        future: "dentro de {}",
        ..PT.relative
    },
    ..PT
};

pub(crate) const NL: Data = Data {
    tag: "nl",
    decimal: ",",
    group: ".",
    percent: "#%",
    currency: "¤\u{a0}-#",
    space: NB,
    compact: &[
        (3, "K"),
        (6, "\u{a0}mln."),
        (9, "\u{a0}mld."),
        (12, "\u{a0}bln."),
    ],
    compact_long: &[
        (3, " duizend"),
        (6, " miljoen"),
        (9, " miljard"),
        (12, " biljoen"),
    ],
    months: "januari|februari|maart|april|mei|juni|juli|augustus|september|oktober|november|december",
    months_short: "jan|feb|mrt|apr|mei|jun|jul|aug|sep|okt|nov|dec",
    days: "maandag|dinsdag|woensdag|donderdag|vrijdag|zaterdag|zondag",
    days_short: "ma|di|wo|do|vr|za|zo",
    dates: [
        "dd-MM-yyyy",
        "d MMM yyyy",
        "d MMMM yyyy",
        "EEEE d MMMM yyyy",
    ],
    month_day: "d MMM",
    times: ["HH:mm", "HH:mm:ss"],
    relative: Words {
        past: "{} geleden",
        future: "over {}",
        now: "nu",
        today: "vandaag",
        units: [
            "seconde|seconden",
            "minuut|minuten",
            "uur",
            "dag|dagen",
            "week|weken",
            "maand|maanden",
            "jaar",
        ],
    },
    ..EN
};

pub(crate) const SV: Data = Data {
    tag: "sv",
    decimal: ",",
    group: NB,
    minus: "\u{2212}",
    percent: "#\u{a0}%",
    currency: "-#\u{a0}¤",
    space: NB,
    symbols: &[("SEK", "kr")],
    compact: &[
        (3, "\u{a0}tn"),
        (6, "\u{a0}mn"),
        (9, "\u{a0}md"),
        (12, "\u{a0}bn"),
    ],
    compact_long: &[
        (3, " tusen"),
        (6, " miljon| miljoner"),
        (9, " miljard| miljarder"),
        (12, " biljon| biljoner"),
    ],
    months: "januari|februari|mars|april|maj|juni|juli|augusti|september|oktober|november|december",
    months_short: "jan.|feb.|mars|apr.|maj|juni|juli|aug.|sep.|okt.|nov.|dec.",
    days: "måndag|tisdag|onsdag|torsdag|fredag|lördag|söndag",
    days_short: "mån|tis|ons|tors|fre|lör|sön",
    dates: [
        "yyyy-MM-dd",
        "d MMM yyyy",
        "d MMMM yyyy",
        "EEEE d MMMM yyyy",
    ],
    month_day: "d MMM",
    times: ["HH:mm", "HH:mm:ss"],
    at: " ",
    relative: Words {
        past: "för {} sedan",
        future: "om {}",
        now: "nu",
        today: "i dag",
        units: [
            "sekund|sekunder",
            "minut|minuter",
            "timme|timmar",
            "dag|dagar",
            "vecka|veckor",
            "månad|månader",
            "år",
        ],
    },
    ..EN
};
