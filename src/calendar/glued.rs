//! Times in Chinese, Japanese and Korean ("明天下午3点开会"), which stand
//! without spaces and have words of their own (#417). They are put into the
//! English ones `words.rs` reads; the rest stays as it was typed.

use super::dates::Day;
use super::words::{DAY_MIN, next_date};

/// Left where a time was taken out: what stood around it had no space.
pub const GLUE: char = '\u{2060}';

/// Names and things that only look as if a time was in them.
const NOT_TIMES: [&str; 12] =
    ["明日方舟", "明日香", "今日头条", "今日頭條", "下午茶", "午後の紅茶", "后天性", "後天性", "下午饭", "下午飯", "下午休", "下午餐"];
const LEADS: [&str; 3] = ["请提醒我", "請提醒我", "提醒我"];
/// Words that belong to the time before them.
const AFTER: [&str; 12] = ["之前", "以前", "までに", "まで", "부터", "까지", "的", "에", "은", "는", ",", "、"];
/// The same in Japanese, but many words start with them ("明日はがきを出す").
const KANA_AFTER: [&str; 4] = ["から", "の", "に", "は"];
/// Where a day's name is part of other words: "说明日期", "雨后天气".
const DATE_AFTER: &str = "期程";
const NO_DAY_BEFORE: [(&str, &str); 5] = [("明天", "说說"), ("后天", "然以之今最前先背随事雨"), ("後天", "然以之今最前先背隨事雨"), ("明日", "说說説声聲表证証證"), ("本日", "基日资資根")];
/// Days that are over, with the time in them: "昨天下午3点的邮件".
const OVER: [&str; 11] = ["昨天", "昨日", "昨晚", "昨夜", "前天", "一昨日", "きのう", "어제", "그제", "昨早", "昨夕"];
const OVER_WEEKS: [&str; 14] = [
    "上个星期", "上個星期", "上星期", "上个礼拜", "上個禮拜", "上礼拜", "上禮拜", "上周", "上週", "先週の", "지난주 ", "지난 주 ", "저번주 ", "저번 주 ",
];
/// "每周三": one reminder is set, and the words still say what was meant.
const EVERY: [&str; 6] = ["每个", "每個", "每逢", "每", "毎週", "매주 "];
/// After "周三": "three times a week", not Wednesday.
const TIMES: &str = "次个個遍趟顿頓场場";
/// After "周一" and "一点" these make other words: "一起", "一点都不".
const WITH_ONE: &str = "起些直定样樣切共";
const A_BIT: &str = "都也点點儿兒不没沒";
/// "3点意见" is a number of them.
const POINTS: [&str; 12] = ["意见", "意見", "建议", "建議", "要求", "原因", "理由", "注意", "经验", "經驗", "想法", "问题"];
/// What a Korean "o'clock" can be followed by, besides a space.
const AFTER_SI: &str = "에부까반정쯤의로이";
/// The furthest day with a name, about a hundred years.
pub(super) const MOST_DAYS: i64 = 36_500;
/// "明天10点前交": before that time, unless it starts another word ("前台").
const BEFORE: char = '前';
const FRONT: &str = "端台臺往辈輩女男夫任锋鋒排门門提线線景途后後";
/// What can come after a counted thing, not after the minutes of a time.
const COUNTED: &str = "个個人位名元块塊页頁岁歲年月天日号號次条條件张張杯瓶本份台%명개";

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Part {
    Early,
    Morning,
    Noon,
    Afternoon,
    Evening,
}
use Part::*;

/// Days by name: how far ahead, and which part of them is meant.
const DAYS: [(&str, (i64, Option<Part>)); 23] = [
    ("大后天", (3, None)),
    ("大後天", (3, None)),
    ("后天", (2, None)),
    ("後天", (2, None)),
    ("明後日", (2, None)),
    ("あさって", (2, None)),
    ("모레", (2, None)),
    ("明天", (1, None)),
    ("明早", (1, Some(Morning))),
    ("明晚", (1, Some(Evening))),
    ("明日", (1, None)),
    ("あした", (1, None)),
    ("내일", (1, None)),
    ("今天", (0, None)),
    ("今早", (0, Some(Morning))),
    ("今晚", (0, Some(Evening))),
    ("今晩", (0, Some(Evening))),
    ("今夜", (0, Some(Evening))),
    ("今日", (0, None)),
    ("오늘 밤", (0, Some(Evening))),
    ("오늘밤", (0, Some(Evening))),
    ("오늘", (0, None)),
    ("本日", (0, None)),
];

/// Parts of a day, and the hour meant by the word alone. Those without one
/// are also meals or parts of other words.
const PARTS: [(&str, (Part, Option<i64>)); 26] = [
    ("凌晨", (Early, None)),
    ("새벽", (Early, None)),
    ("清晨", (Morning, Some(9))),
    ("早晨", (Morning, Some(9))),
    ("早上", (Morning, Some(9))),
    ("上午", (Morning, Some(9))),
    ("午前", (Morning, Some(9))),
    ("오전", (Morning, Some(9))),
    ("早朝", (Morning, None)),
    ("아침", (Morning, None)),
    ("朝", (Morning, None)),
    ("中午", (Noon, Some(12))),
    ("正午", (Noon, Some(12))),
    ("昼", (Noon, None)),
    ("낮", (Noon, None)),
    ("下午", (Afternoon, Some(15))),
    ("午後", (Afternoon, Some(15))),
    ("오후", (Afternoon, Some(15))),
    ("傍晚", (Evening, Some(18))),
    ("夕方", (Evening, Some(18))),
    ("晚上", (Evening, Some(20))),
    ("深夜", (Evening, None)),
    ("夜里", (Evening, None)),
    ("夜", (Evening, None)),
    ("저녁", (Evening, None)),
    ("밤", (Evening, None)),
];

/// Which week a weekday is in: this one, the next, or simply the next such day.
#[derive(Clone, Copy, PartialEq)]
enum Week {
    Any,
    This,
    Next,
}

const WEEKS: [(&str, Week); 24] = [
    ("下个星期", Week::Next),
    ("下個星期", Week::Next),
    ("下星期", Week::Next),
    ("下礼拜", Week::Next),
    ("下禮拜", Week::Next),
    ("下周", Week::Next),
    ("下週", Week::Next),
    ("来週の", Week::Next),
    ("다음 주 ", Week::Next),
    ("다음주 ", Week::Next),
    ("这个星期", Week::This),
    ("這個星期", Week::This),
    ("这周", Week::This),
    ("這週", Week::This),
    ("本周", Week::This),
    ("本週", Week::This),
    ("今週の", Week::This),
    ("이번 주 ", Week::This),
    ("이번주 ", Week::This),
    ("星期", Week::Any),
    ("礼拜", Week::Any),
    ("禮拜", Week::Any),
    ("周", Week::Any),
    ("週", Week::Any),
];
const WEEKDAYS: [&str; 3] = ["一二三四五六日", "月火水木金土日", "월화수목금토일"];

/// Hours as Korean counts them.
const KOREAN: [(&str, i64); 12] = [
    ("열두", 12),
    ("열한", 11),
    ("열", 10),
    ("아홉", 9),
    ("여덟", 8),
    ("일곱", 7),
    ("여섯", 6),
    ("다섯", 5),
    ("네", 4),
    ("세", 3),
    ("두", 2),
    ("한", 1),
];
const HOUR_MARKS: [&str; 7] = ["点钟", "點鐘", "点", "點", "时", "時", "시"];
/// After an hour mark these make another word of it ("時間", "时候").
const OTHER_WORDS: &str = "间間候期代评評";

const MINUTES: [(&str, i64); 6] = [("分钟", 1), ("分鐘", 1), ("分間", 1), ("分", 1), ("분", 1), ("분간", 1)];
const HOURS: [(&str, i64); 9] =
    [("个小时", 60), ("個小時", 60), ("小时", 60), ("小時", 60), ("个钟头", 60), ("個鐘頭", 60), ("時間", 60), ("시간", 60), ("钟头", 60)];
const DAYS_ON: [(&str, i64); 13] = [
    ("个星期", 7),
    ("個星期", 7),
    ("星期", 7),
    ("个礼拜", 7),
    ("個禮拜", 7),
    ("週間", 7),
    ("周", 7),
    ("週", 7),
    ("주", 7),
    ("天", 1),
    ("日", 1),
    ("일", 1),
    ("日間", 1),
];
const HALF_HOURS: [&str; 4] = ["半小时", "半小時", "半个小时", "半個小時"];
const LATER: [&str; 8] = ["之后", "之後", "以后", "以後", "后", "後", "뒤", "후"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Clock {
    /// From the start of its day; one after midnight is over 24 hours.
    pub minute: i64,
    /// Could be in the morning or in the evening.
    pub either: bool,
}

impl Clock {
    /// "09:00" is in the morning, "9:00" could be in the evening too.
    pub fn written(self, with_zero: bool) -> Clock {
        Clock { either: self.either && !with_zero, ..self }
    }
}

/// What was read at a place, and where the text goes on.
pub(super) type Found<T> = Option<(T, usize)>;

/// Full-width letters and digits as plain ones: "１５：００".
fn narrow(c: char) -> char {
    match c {
        '\u{3000}' => ' ',
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
        c => c,
    }
}

fn asian(c: char) -> bool {
    matches!(c, '\u{3040}'..='\u{30FF}' | '\u{3400}'..='\u{9FFF}' | '\u{AC00}'..='\u{D7A3}') || narrow(c) != c
}

/// Where the text goes on after `word`, if it is at `i`.
fn past(t: &[char], i: usize, word: &str) -> Option<usize> {
    let mut end = i;
    for c in word.chars() {
        if t.get(end) != Some(&c) {
            return None;
        }
        end += 1;
    }
    Some(end)
}

/// The longest word of `table` at `i`.
fn one_of<T: Copy>(t: &[char], i: usize, table: &[(&str, T)]) -> Found<T> {
    table.iter().filter_map(|(w, v)| past(t, i, w).map(|end| (*v, end))).max_by_key(|(_, end)| *end)
}

fn any_of(t: &[char], i: usize, words: &[&str]) -> Option<usize> {
    words.iter().filter_map(|w| past(t, i, w)).max()
}

fn hangul(c: char) -> bool {
    matches!(c, '\u{AC00}'..='\u{D7A3}')
}

fn before(t: &[char], i: usize) -> Option<char> {
    i.checked_sub(1).and_then(|b| t.get(b)).copied()
}

/// A Korean word starts at `i`, not in the middle of another ("중요한 시험").
fn starts(t: &[char], i: usize) -> bool {
    !(t.get(i).is_some_and(|c| hangul(*c)) && before(t, i).is_some_and(hangul))
}

/// "한", "두", "세": before hours only.
fn korean(t: &[char], i: usize) -> Found<(i64, bool)> {
    one_of(t, i, &KOREAN).filter(|_| starts(t, i)).map(|(n, end)| ((n, true), end))
}

fn spaces(t: &[char], i: usize) -> usize {
    i + t.iter().skip(i).take_while(|c| **c == ' ').count()
}

fn within(all: &str, c: Option<&char>) -> bool {
    c.is_some_and(|c| all.contains(*c))
}

fn digit(c: char) -> Option<i64> {
    let at = |s: &str| s.chars().position(|d| d == c).map(|p| p as i64);
    at("零一二三四五六七八九").or(match c {
        '〇' => Some(0),
        '两' | '兩' => Some(2),
        _ => None,
    })
}

fn is_number(c: char) -> bool {
    c.is_ascii_digit() || c == '十' || digit(c).is_some()
}

/// "15", "十五", "三": its value, whether in plain digits, and where it ends.
/// Not the rest of a longer one, nor one in a row ("第3").
fn number(t: &[char], i: usize) -> Found<(i64, bool)> {
    let decimal = before(t, i) == Some('.') && i > 1 && t[i - 2].is_ascii_digit();
    if decimal || before(t, i).is_some_and(|c| is_number(c) || c == '第') {
        return None;
    }
    let plain = t[i.min(t.len())..].iter().take_while(|c| c.is_ascii_digit()).count();
    if plain > 0 {
        let n: String = t[i..i + plain].iter().collect();
        return (plain <= 5).then(|| n.parse().ok()).flatten().map(|n| ((n, true), i + plain));
    }
    let one = |at: usize| t.get(at).and_then(|c| digit(*c));
    let (tens, ten) = match one(i) {
        Some(d) if t.get(i + 1) == Some(&'十') => (d, i + 1),
        None if t.get(i) == Some(&'十') => (1, i),
        Some(d) => return Some(((d, false), i + 1)),
        None => return None,
    };
    Some(match one(ten + 1) {
        Some(d) => ((tens * 10 + d, false), ten + 2),
        None => ((tens * 10, false), ten + 1),
    })
}

/// "30分", "半", "一刻", "20": the minutes after the hour mark.
fn minutes(t: &[char], i: usize) -> Found<i64> {
    if let Some(found) = one_of(t, spaces(t, i), &[("半", 30), ("반", 30), ("一刻", 15), ("三刻", 45), ("整", 0)]) {
        return Some(found);
    }
    let ((m, _), end) = number(t, spaces(t, i)).filter(|((m, _), _)| *m < 60)?;
    if let Some(on) = any_of(t, end, &["分", "분"]).filter(|on| !within("钟鐘間간", t.get(*on))) {
        return Some((m, on));
    }
    // "3点20" right after it, but not "3点20人".
    (number(t, i).is_some() && m >= 10 && !within(COUNTED, t.get(end))).then_some((m, end))
}

/// The hour as the part of the day means it.
pub(super) fn on_the_day(h: i64, m: i64, part: Option<Part>) -> Option<Clock> {
    if h > 24 || (h == 24 && m > 0) {
        return None;
    }
    let hour = match part {
        Some(Early) if h == 12 => 0,
        Some(Noon) if h < 5 => h + 12,
        Some(Afternoon) if h < 12 => h + 12,
        Some(Evening) if (5..12).contains(&h) => h + 12,
        Some(Evening) if h < 5 => h + 24,
        Some(Evening) if h == 12 => 24,
        _ => h,
    };
    Some(Clock { minute: hour * 60 + m, either: part.is_none() && (1..12).contains(&h) })
}

/// A time at `i`. `led`: right after a day or a part of one, where "三点" is
/// a time and not "three points".
fn clock(t: &[char], i: usize, part: Option<Part>, led: bool) -> Found<Clock> {
    let ((h, plain), end) = number(t, i).or_else(|| korean(t, i))?;
    let ends = |at: usize| !t.get(at).is_some_and(|c| c.is_ascii_alphanumeric());
    let pair = |at: usize| Some(t.get(at)?.to_digit(10)? * 10 + t.get(at + 1)?.to_digit(10)?).map(i64::from);
    let (m, after) = match t.get(end) {
        Some(':') if plain => (pair(end + 1).filter(|m| *m < 60)?, end + 3),
        _ => (0, end),
    };
    let half = |a: usize| {
        let letters: String = t.iter().skip(a).take(2).collect::<String>().to_ascii_lowercase();
        let late = match letters.as_str() {
            "am" => 0,
            "pm" => 12,
            _ => return None,
        };
        ((1..=12).contains(&h) && ends(a + 2)).then_some((Clock { minute: (h % 12 + late) * 60 + m, either: false }, a + 2))
    };
    if plain && let Some(found) = half(after) {
        return Some(found);
    }
    if after > end {
        return ends(after).then(|| on_the_day(h, m, part)).flatten().map(|c| (c.written(t[i] == '0'), after));
    }
    let si = past(t, spaces(t, end), "시").filter(|on| t.get(*on).is_none_or(|c| !hangul(*c) || AFTER_SI.contains(*c)));
    let mark = si.or_else(|| any_of(t, end, &HOUR_MARKS).filter(|m| t[*m - 1] != '시')).filter(|m| !within(OTHER_WORDS, t.get(*m)))?;
    let (m, on) = minutes(t, mark).unwrap_or((0, mark));
    if on == mark && ((!plain && h == 1 && within(A_BIT, t.get(mark))) || (part.is_none() && any_of(t, mark, &POINTS).is_some())) {
        return None;
    }
    // "三点开会", but not "记住三点" and not "一点" (a bit).
    let first = h != 1 && before(t, i).is_none_or(|c| !asian(c) || c == '在');
    let sure = plain || led || si.is_some() || first || on > mark || matches!(t[mark - 1], '钟' | '鐘');
    sure.then(|| on_the_day(h, m, part)).flatten().map(|c| (c, on))
}

/// "半小时后", "过10分钟", "2時間後", "30분 뒤": minutes from now.
fn soon(t: &[char], i: usize) -> Found<i64> {
    let passing = any_of(t, i, &["再过", "再過", "过", "過"]);
    let later = |at: usize| any_of(t, spaces(t, at), &LATER).or(passing.map(|_| at));
    let i = passing.unwrap_or(i);
    if let Some(end) = any_of(t, i, &HALF_HOURS).and_then(later) {
        return Some((30, end));
    }
    // "2.5小时后".
    let tenth = |end: usize| (t.get(end) == Some(&'.')).then(|| number(&t[end + 1..], 0)).flatten().filter(|(_, len)| *len == 1);
    if let Some((((n, _), end), ((d, _), _))) = number(t, i).and_then(|found| Some((found, tenth(found.1)?))) {
        let (_, on) = one_of(t, end + 2, &HOURS)?;
        return later(on).map(|on| (n * 60 + d * 6, on)).filter(|(m, _)| *m > 0);
    }
    let in_korean = korean(t, i);
    let ((n, _), end) = number(t, i).or(in_korean).filter(|((n, _), _)| *n > 0)?;
    let end = spaces(t, end);
    if let Some(on) = any_of(t, end, &["个半小时", "個半小時"]).and_then(later) {
        return Some((n * 60 + 30, on));
    }
    // "두 분" are two people.
    let (each, on) = one_of(t, end, &MINUTES).filter(|_| in_korean.is_none()).or_else(|| one_of(t, end, &HOURS))?;
    let half = (each == 60).then(|| any_of(t, spaces(t, on), &["半", "반"])).flatten();
    later(half.unwrap_or(on)).map(|end| (n * each + if half.is_some() { 30 } else { 0 }, end))
}

/// A weekday at `i`, as days from today.
fn weekday(t: &[char], i: usize, today: Day) -> Found<i64> {
    // "一周三次" is no day.
    if before(t, i).is_some_and(is_number) {
        return None;
    }
    let (week, at) = one_of(t, i, &WEEKS).unwrap_or((Week::Any, i));
    let c = *t.get(at)?;
    let place = |all: &str| all.chars().position(|d| d == c).map(|p| p as i64);
    let chinese = at > i && !matches!(t[at - 1], 'の' | ' ');
    let (day, end) = if chinese {
        let (next, then) = (t.get(at + 1), t.get(at + 2));
        let counted = within(TIMES, next) && !(within("个個", next) && then == Some(&'人'));
        let one = c == '一' && within(WITH_ONE, next) && then != Some(&'床');
        let days = next == Some(&'天') && !within("气氣", then);
        (place(WEEKDAYS[0]).or((c == '天').then_some(6)).filter(|_| !counted && !one && !days)?, at + 1)
    } else {
        let in_words = |names: &str, tail: &str| Some((place(names)?, past(t, at + 1, tail)?));
        in_words(WEEKDAYS[1], "曜日").or_else(|| in_words(WEEKDAYS[2], "요일"))?
    };
    let now = i64::from(today.weekday());
    let ahead = match week {
        Week::Next => 7 - now + day,
        Week::This => (day - now).rem_euclid(7),
        // As in English: named on the day itself, it is the next one.
        Week::Any => (day - now - 1).rem_euclid(7) + 1,
    };
    Some((ahead, end))
}

/// "12月25日", "2027年1月5号", "12월 25일", as days from today.
fn date(t: &[char], i: usize, today: Day) -> Found<i64> {
    let ((n, _), end) = number(t, i)?;
    let (year, month, end) = match any_of(t, end, &["年", "년"]) {
        Some(on) => {
            let ((m, _), end) = number(t, spaces(t, on))?;
            (Some(n), m, end)
        }
        None => (None, n, end),
    };
    let ((day, _), end) = any_of(t, end, &["月", "월"]).and_then(|on| number(t, spaces(t, on)))?;
    let end = any_of(t, end, &["日", "号", "號", "일"])?;
    let (month, day) = (u8::try_from(month).ok().filter(|m| (1..=12).contains(m))?, u8::try_from(day).ok().filter(|d| (1..=31).contains(d))?);
    let from = match year {
        Some(y) => Day { year: i32::try_from(y).ok()?, month, day: 1 },
        None => today,
    };
    let found = next_date(month, day, from)?;
    let ahead = found.number() - today.number();
    ((0..=MOST_DAYS).contains(&ahead) && year.is_none_or(|y| i64::from(found.year) == y)).then_some((ahead, end))
}

/// "25号", "25日に": the next day with this number. "3号线" and "3日間" are none.
fn day_of_month(t: &[char], i: usize, today: Day) -> Found<i64> {
    let ((n, _), end) = number(t, i).filter(|((n, plain), _)| *plain && (1..=31).contains(n))?;
    let end = match any_of(t, end, &["号", "號"]) {
        Some(on) => Some(on).filter(|on| !within("楼樓线線馆館店机機门門选選桌院库庫球员員车車厅廳仓倉井厂廠房床位码碼", t.get(*on))),
        None => past(t, end, "日").filter(|on| t.get(*on).is_none_or(|c| " にのは".contains(*c)) || time(t, *on, None, true, true).is_some()),
    }?;
    (0..=62).find(|ahead| i64::from(Day::from_number(today.number() + ahead).day) == n).map(|ahead| (ahead, end))
}

/// A day at `i`: how far ahead, and the part of it that is meant.
fn day(t: &[char], i: usize, today: Day) -> Found<(i64, Option<Part>)> {
    if let Some((found, end)) = one_of(t, i, &DAYS) {
        let other = NO_DAY_BEFORE.iter().any(|(w, no)| past(t, i, w).is_some() && before(t, i).is_some_and(|c| no.contains(c)));
        let cut = t[end - 1] == '日' && within(DATE_AFTER, t.get(end));
        return (starts(t, i) && !other && !cut).then_some((found, end));
    }
    let counted = || {
        let ((n, _), end) = number(t, i).filter(|((n, _), _)| *n > 0)?;
        let (each, end) = one_of(t, end, &DAYS_ON)?;
        any_of(t, spaces(t, end), &LATER).map(|end| (n * each, end))
    };
    let (n, end) = weekday(t, i, today).or_else(|| date(t, i, today)).or_else(counted).or_else(|| day_of_month(t, i, today))?;
    Some(((n, None), end))
}

/// "昨天下午3点", "上周三": a day that is over, up to the end of its time.
fn over(t: &[char], i: usize) -> Option<usize> {
    let week = |at: usize| {
        let name = |tail: &str| past(t, at + 1, tail);
        name("曜日").or_else(|| name("요일")).or_else(|| within("一二三四五六日天", t.get(at)).then_some(at + 1))
    };
    let end = any_of(t, i, &OVER).filter(|_| starts(t, i)).or_else(|| any_of(t, i, &OVER_WEEKS).and_then(week))?;
    Some(time(t, links(t, end), None, true, false).map_or(end, |(_, on)| on))
}

/// Past the small words that belong to a time, and spaces between.
fn links(t: &[char], i: usize) -> usize {
    let mut i = spaces(t, i);
    while let Some(on) = any_of(t, i, &AFTER).or_else(|| any_of(t, i, &KANA_AFTER)) {
        i = spaces(t, on);
    }
    i
}

/// Past the small words after a time that is taken out. `clock`: it ends in an
/// hour, after which "に" is never the start of a word.
fn small_words(t: &[char], mut i: usize, clock: bool) -> usize {
    let hiragana = |at: usize| t.get(at).is_some_and(|c| matches!(c, '\u{3041}'..='\u{3096}'));
    let kana = |i: usize| any_of(t, i, &KANA_AFTER).filter(|on| clock || !hiragana(*on));
    while let Some(on) = any_of(t, i, &AFTER).filter(|on| !(t[*on - 1] == '的' && t.get(*on) == Some(&'士'))).or_else(|| kana(i)) {
        i = on;
    }
    if t.get(i) == Some(&BEFORE) && !within(FRONT, t.get(i + 1)) { i + 1 } else { i }
}

/// A part of the day and the time in it, or the time alone. `alone`: the part
/// of the day will do.
fn time(t: &[char], i: usize, of_day: Option<Part>, led: bool, alone: bool) -> Found<Clock> {
    if let Some(((part, hour), end)) = one_of(t, i, &PARTS).filter(|_| starts(t, i)) {
        if let Some(found) = clock(t, links(t, end), Some(part), true) {
            return Some(found);
        }
        let hour = hour.filter(|_| alone)?;
        return Some((Clock { minute: hour * 60, either: false }, end));
    }
    clock(t, i, of_day, led)
}

/// What the English reader calls this day and this time.
pub(super) fn say(day: Option<i64>, time: Option<Clock>) -> String {
    let over = time.is_some_and(|c| c.minute > DAY_MIN);
    let day = day.map(|d| if over { d + 1 } else { d }).map(|d| match d {
        0 => "today".to_string(),
        1 => "tomorrow".to_string(),
        d => format!("in {d} days"),
    });
    let time = time.map(|c| match (c.minute, c.either) {
        (DAY_MIN, _) => "midnight".to_string(),
        (m, true) => format!("{}:{:02}", m / 60, m % 60),
        (m, false) => {
            let (h, m) = (m % DAY_MIN / 60, m % 60);
            format!("{}:{m:02}{}", (h + 11) % 12 + 1, if h < 12 { "am" } else { "pm" })
        }
    });
    [day, time].into_iter().flatten().collect::<Vec<_>>().join(" ")
}

/// `text` with the first day and the first time in it said in English.
pub fn in_english(text: &str, today: Day) -> String {
    if !text.chars().any(asian) {
        return text.into();
    }
    let typed: Vec<char> = text.trim().chars().collect();
    let t: Vec<char> = typed.iter().map(|c| narrow(*c)).collect();
    // With a time somewhere, a part of the day by itself is only a word.
    let alone = !(0..t.len()).any(|i| time(&t, i, None, false, false).is_some());
    let (mut out, mut has_day, mut has_time) = (String::new(), false, false);
    let mut i = any_of(&t, 0, &LEADS).map_or(0, |end| links(&t, end));
    while i < t.len() {
        let name = any_of(&t, i, &NOT_TIMES).or_else(|| over(&t, i));
        let every = any_of(&t, i, &EVERY).filter(|at| weekday(&t, *at, today).is_some());
        let found = name.is_none().then(|| here(&t, every.unwrap_or(i), today, alone, (has_day, has_time))).flatten();
        let Some(((said, d, c), end)) = found else {
            let end = name.unwrap_or(i + 1);
            out.extend(&typed[i..end]);
            i = end;
            continue;
        };
        (has_day, has_time) = (has_day || d, has_time || c);
        if every.is_some() {
            out.extend(&typed[i..end]);
        }
        if let Some(before) = out.strip_suffix(['在', '于', '於']).filter(|b| b.chars().last().is_none_or(|c| !asian(c) || narrow(c) != c)) {
            out.truncate(before.len());
        }
        out.extend([GLUE, ' ']);
        out.push_str(&said);
        out.extend([' ', GLUE]);
        i = small_words(&t, end, c);
        i = any_of(&t, i, &LEADS).unwrap_or(i);
    }
    out
}

/// A day, a time or both at `i`, in English; which of them it has.
fn here(t: &[char], i: usize, today: Day, alone: bool, (has_day, has_time): (bool, bool)) -> Found<(String, bool, bool)> {
    if !has_day && !has_time && let Some((n, end)) = soon(t, i) {
        return Some(((format!("in {n} minutes"), true, true), end));
    }
    let named = if has_day { None } else { day(t, i, today) };
    let Some(((ahead, part), end)) = named else {
        let (c, end) = if has_time { None } else { time(t, i, None, false, alone) }?;
        return Some(((say(None, Some(c)), false, true), end));
    };
    if !has_time {
        if let Some((c, end)) = time(t, links(t, end), part, true, alone) {
            return Some(((say(Some(ahead), Some(c)), true, true), end));
        }
        if let Some(part) = part.filter(|_| alone) {
            let hour = if part == Morning { 9 } else { 20 };
            return Some(((say(Some(ahead), Some(Clock { minute: hour * 60, either: false })), true, true), end));
        }
    }
    Some(((say(Some(ahead), None), true, false), end))
}
