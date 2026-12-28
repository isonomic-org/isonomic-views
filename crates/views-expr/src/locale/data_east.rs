// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Conventions of the languages of eastern Europe and Asia, from the Unicode CLDR.

use super::{Data, data_west::EN, plural::Rule, relative::Words};

const NB: &str = "\u{a0}";

pub(crate) const PL: Data = Data {
    tag: "pl",
    decimal: ",",
    group: NB,
    min_group: 2,
    percent: "#%",
    currency: "-#\u{a0}¤",
    space: NB,
    symbols: &[("PLN", "zł")],
    compact: &[
        (3, "\u{a0}tys."),
        (6, "\u{a0}mln"),
        (9, "\u{a0}mld"),
        (12, "\u{a0}bln"),
    ],
    compact_long: &[
        (3, " tysiąc| tysiące| tysięcy| tysiąca"),
        (6, " milion| miliony| milionów| miliona"),
        (9, " miliard| miliardy| miliardów| miliarda"),
        (12, " bilion| biliony| bilionów| biliona"),
    ],
    plural: Rule::Polish,
    months: "styczeń|luty|marzec|kwiecień|maj|czerwiec|lipiec|sierpień|wrzesień|październik|listopad|grudzień",
    months_short: "sty|lut|mar|kwi|maj|cze|lip|sie|wrz|paź|lis|gru",
    months_of: Some(
        "stycznia|lutego|marca|kwietnia|maja|czerwca|lipca|sierpnia|września|października|listopada|grudnia",
    ),
    days: "poniedziałek|wtorek|środa|czwartek|piątek|sobota|niedziela",
    days_short: "pon.|wt.|śr.|czw.|pt.|sob.|niedz.",
    dates: [
        "dd.MM.yyyy",
        "d MMM yyyy",
        "d MMMM yyyy",
        "EEEE, d MMMM yyyy",
    ],
    month_day: "d MMM",
    times: ["HH:mm", "HH:mm:ss"],
    relative: Words {
        past: "{} temu",
        future: "za {}",
        now: "teraz",
        today: "dzisiaj",
        units: [
            "sekundę|sekundy|sekund|sekundy",
            "minutę|minuty|minut|minuty",
            "godzinę|godziny|godzin|godziny",
            "dzień|dni|dni|dnia",
            "tydzień|tygodnie|tygodni|tygodnia",
            "miesiąc|miesiące|miesięcy|miesiąca",
            "rok|lata|lat|roku",
        ],
    },
    ..EN
};

pub(crate) const RU: Data = Data {
    tag: "ru",
    decimal: ",",
    group: NB,
    percent: "#\u{a0}%",
    currency: "-#\u{a0}¤",
    space: NB,
    symbols: &[("RUB", "₽")],
    compact: &[
        (3, "\u{a0}тыс."),
        (6, "\u{a0}млн"),
        (9, "\u{a0}млрд"),
        (12, "\u{a0}трлн"),
    ],
    compact_long: &[
        (3, " тысяча| тысячи| тысяч| тысячи"),
        (6, " миллион| миллиона| миллионов| миллиона"),
        (9, " миллиард| миллиарда| миллиардов| миллиарда"),
        (12, " триллион| триллиона| триллионов| триллиона"),
    ],
    plural: Rule::EastSlavic,
    months: "январь|февраль|март|апрель|май|июнь|июль|август|сентябрь|октябрь|ноябрь|декабрь",
    months_short: "янв.|февр.|март|апр.|май|июнь|июль|авг.|сент.|окт.|нояб.|дек.",
    months_of: Some(
        "января|февраля|марта|апреля|мая|июня|июля|августа|сентября|октября|ноября|декабря",
    ),
    months_short_of: Some("янв.|февр.|мар.|апр.|мая|июн.|июл.|авг.|сент.|окт.|нояб.|дек."),
    days: "понедельник|вторник|среда|четверг|пятница|суббота|воскресенье",
    days_short: "пн|вт|ср|чт|пт|сб|вс",
    dates: [
        "dd.MM.yyyy",
        "d MMM yyyy 'г'.",
        "d MMMM yyyy 'г'.",
        "EEEE, d MMMM yyyy 'г'.",
    ],
    month_day: "d MMM",
    year_month: "MMMM yyyy 'г'.",
    times: ["HH:mm", "HH:mm:ss"],
    relative: Words {
        past: "{} назад",
        future: "через {}",
        now: "сейчас",
        today: "сегодня",
        units: [
            "секунду|секунды|секунд|секунды",
            "минуту|минуты|минут|минуты",
            "час|часа|часов|часа",
            "день|дня|дней|дня",
            "неделю|недели|недель|недели",
            "месяц|месяца|месяцев|месяца",
            "год|года|лет|года",
        ],
    },
    ..EN
};

pub(crate) const TR: Data = Data {
    tag: "tr",
    decimal: ",",
    group: ".",
    percent: "%#",
    currency: "-¤#",
    space: NB,
    symbols: &[("TRY", "₺")],
    compact: &[
        (3, "\u{a0}B"),
        (6, "\u{a0}Mn"),
        (9, "\u{a0}Mr"),
        (12, "\u{a0}Tn"),
    ],
    compact_long: &[
        (3, " bin"),
        (6, " milyon"),
        (9, " milyar"),
        (12, " trilyon"),
    ],
    plural: Rule::OneExact,
    months: "Ocak|Şubat|Mart|Nisan|Mayıs|Haziran|Temmuz|Ağustos|Eylül|Ekim|Kasım|Aralık",
    months_short: "Oca|Şub|Mar|Nis|May|Haz|Tem|Ağu|Eyl|Eki|Kas|Ara",
    days: "Pazartesi|Salı|Çarşamba|Perşembe|Cuma|Cumartesi|Pazar",
    days_short: "Pzt|Sal|Çar|Per|Cum|Cmt|Paz",
    am: "ÖÖ",
    pm: "ÖS",
    dates: ["d.MM.yyyy", "d MMM yyyy", "d MMMM yyyy", "d MMMM yyyy EEEE"],
    month_day: "d MMM",
    times: ["HH:mm", "HH:mm:ss"],
    at: " ",
    relative: Words {
        past: "{} önce",
        future: "{} sonra",
        now: "şimdi",
        today: "bugün",
        units: ["saniye", "dakika", "saat", "gün", "hafta", "ay", "yıl"],
    },
    ..EN
};

pub(crate) const JA: Data = Data {
    tag: "ja",
    symbols: &[("JPY", "￥")],
    compact: &[(4, "万"), (8, "億"), (12, "兆")],
    compact_long: &[(4, "万"), (8, "億"), (12, "兆")],
    plural: Rule::None,
    months: "1月|2月|3月|4月|5月|6月|7月|8月|9月|10月|11月|12月",
    months_short: "1月|2月|3月|4月|5月|6月|7月|8月|9月|10月|11月|12月",
    days: "月曜日|火曜日|水曜日|木曜日|金曜日|土曜日|日曜日",
    days_short: "月|火|水|木|金|土|日",
    am: "午前",
    pm: "午後",
    dates: [
        "yyyy/MM/dd",
        "yyyy/MM/dd",
        "yyyy年M月d日",
        "yyyy年M月d日EEEE",
    ],
    month_day: "M月d日",
    year_month: "yyyy年M月",
    times: ["H:mm", "H:mm:ss"],
    at: " ",
    relative: Words {
        past: "{}前",
        future: "{}後",
        now: "今",
        today: "今日",
        units: ["秒", "分", "時間", "日", "週間", "か月", "年"],
    },
    ..EN
};

pub(crate) const ZH: Data = Data {
    tag: "zh",
    symbols: &[("CNY", "¥")],
    compact: &[(4, "万"), (8, "亿"), (12, "万亿")],
    compact_long: &[(4, "万"), (8, "亿"), (12, "万亿")],
    plural: Rule::None,
    months: "1月|2月|3月|4月|5月|6月|7月|8月|9月|10月|11月|12月",
    months_short: "1月|2月|3月|4月|5月|6月|7月|8月|9月|10月|11月|12月",
    days: "星期一|星期二|星期三|星期四|星期五|星期六|星期日",
    days_short: "周一|周二|周三|周四|周五|周六|周日",
    am: "上午",
    pm: "下午",
    dates: [
        "yyyy/M/d",
        "yyyy年M月d日",
        "yyyy年M月d日",
        "yyyy年M月d日EEEE",
    ],
    month_day: "M月d日",
    year_month: "yyyy年M月",
    times: ["HH:mm", "HH:mm:ss"],
    at: " ",
    relative: Words {
        past: "{}前",
        future: "{}后",
        now: "现在",
        today: "今天",
        units: ["秒钟", "分钟", "小时", "天", "周", "个月", "年"],
    },
    ..EN
};

pub(crate) const KO: Data = Data {
    tag: "ko",
    compact: &[(3, "천"), (4, "만"), (8, "억"), (12, "조")],
    compact_long: &[(3, "천"), (4, "만"), (8, "억"), (12, "조")],
    plural: Rule::None,
    months: "1월|2월|3월|4월|5월|6월|7월|8월|9월|10월|11월|12월",
    months_short: "1월|2월|3월|4월|5월|6월|7월|8월|9월|10월|11월|12월",
    days: "월요일|화요일|수요일|목요일|금요일|토요일|일요일",
    days_short: "월|화|수|목|금|토|일",
    am: "오전",
    pm: "오후",
    dates: [
        "yy. M. d.",
        "yyyy. M. d.",
        "yyyy년 M월 d일",
        "yyyy년 M월 d일 EEEE",
    ],
    month_day: "MMM d일",
    year_month: "yyyy년 M월",
    times: ["a h:mm", "a h:mm:ss"],
    at: " ",
    relative: Words {
        past: "{} 전",
        future: "{} 후",
        now: "지금",
        today: "오늘",
        units: ["초", "분", "시간", "일", "주", "개월", "년"],
    },
    ..EN
};

pub(crate) const HI: Data = Data {
    tag: "hi",
    indian: true,
    compact: &[
        (3, "\u{a0}हज़ार"),
        (5, "\u{a0}लाख"),
        (7, "\u{a0}क॰"),
        (9, "\u{a0}अ॰"),
        (11, "\u{a0}ख॰"),
    ],
    compact_long: &[
        (3, " हज़ार"),
        (5, " लाख"),
        (7, " करोड़"),
        (9, " अरब"),
        (11, " खरब"),
    ],
    plural: Rule::Hindi,
    months: "जनवरी|फ़रवरी|मार्च|अप्रैल|मई|जून|जुलाई|अगस्त|सितंबर|अक्तूबर|नवंबर|दिसंबर",
    months_short: "जन॰|फ़र॰|मार्च|अप्रैल|मई|जून|जुल॰|अग॰|सित॰|अक्तू॰|नव॰|दिस॰",
    days: "सोमवार|मंगलवार|बुधवार|गुरुवार|शुक्रवार|शनिवार|रविवार",
    days_short: "सोम|मंगल|बुध|गुरु|शुक्र|शनि|रवि",
    am: "am",
    pm: "pm",
    dates: ["d/M/yy", "d MMM yyyy", "d MMMM yyyy", "EEEE, d MMMM yyyy"],
    month_day: "d MMM",
    relative: Words {
        past: "{} पहले",
        future: "{} में",
        now: "अब",
        today: "आज",
        units: ["सेकंड", "मिनट", "घंटा|घंटे", "दिन", "सप्ताह", "महीना|महीने", "वर्ष"],
    },
    ..EN
};
