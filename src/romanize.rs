//! Romanization lirik port APK v28, versi desktop tanpa ICU:
//! diakritik Latin disederhanakan, Kiril/Yunani/Kana/Hangul
//! ditransliterasi tabel. Hanzi TIDAK diubah (butuh kamus
//! pinyin; jangan karang bacaan). Label UI menyebut cakupan ini.

pub fn romanize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' | 'ǎ' | 'à' => {
                out.push('a')
            }
            'À' | 'Á' | 'Â' | 'Ã' | 'Ä' | 'Å' | 'Ā' | 'Ă' | 'Ą' | 'Ǎ' => out.push('A'),
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => out.push('e'),
            'È' | 'É' | 'Ê' | 'Ë' | 'Ē' | 'Ĕ' | 'Ė' | 'Ę' | 'Ě' => out.push('E'),
            'ì' | 'í' | 'î' | 'ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => out.push('i'),
            'Ì' | 'Í' | 'Î' | 'Ï' | 'Ĩ' | 'Ī' | 'Ĭ' | 'Į' | 'İ' => out.push('I'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ŏ' | 'ő' | 'ǒ' => out.push('o'),
            'Ò' | 'Ó' | 'Ô' | 'Õ' | 'Ö' | 'Ø' | 'Ō' | 'Ŏ' | 'Ő' | 'Ǒ' => out.push('O'),
            'ù' | 'ú' | 'û' | 'ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' | 'ǔ' => {
                out.push('u')
            }
            'Ù' | 'Ú' | 'Û' | 'Ü' | 'Ũ' | 'Ū' | 'Ŭ' | 'Ů' | 'Ű' | 'Ų' | 'Ǔ' => {
                out.push('U')
            }
            'ý' | 'ÿ' | 'ŷ' => out.push('y'),
            'Ý' | 'Ŷ' | 'Ÿ' => out.push('Y'),
            'ñ' | 'ń' | 'ņ' | 'ň' => out.push('n'),
            'Ñ' | 'Ń' | 'Ņ' | 'Ň' => out.push('N'),
            'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => out.push('c'),
            'Ç' | 'Ć' | 'Ĉ' | 'Ċ' | 'Č' => out.push('C'),
            'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => out.push('s'),
            'Ś' | 'Ŝ' | 'Ş' | 'Š' | 'Ș' => out.push('S'),
            'ź' | 'ż' | 'ž' => out.push('z'),
            'Ź' | 'Ż' | 'Ž' => out.push('Z'),
            'ŕ' | 'ř' => out.push('r'),
            'Ŕ' | 'Ř' => out.push('R'),
            'ĺ' | 'ļ' | 'ľ' | 'ł' => out.push('l'),
            'Ĺ' | 'Ļ' | 'Ľ' | 'Ł' => out.push('L'),
            'ĝ' | 'ğ' | 'ġ' | 'ģ' => out.push('g'),
            'Ĝ' | 'Ğ' | 'Ġ' | 'Ģ' => out.push('G'),
            'ĥ' | 'ħ' => out.push('h'),
            'Ĥ' | 'Ħ' => out.push('H'),
            'ĵ' => out.push('j'),
            'Ĵ' => out.push('J'),
            'ķ' => out.push('k'),
            'Ķ' => out.push('K'),
            'ţ' | 'ť' | 'ț' => out.push('t'),
            'Ţ' | 'Ť' | 'Ț' => out.push('T'),
            'ď' | 'đ' | 'ð' => out.push('d'),
            'Ď' | 'Đ' | 'Ð' => out.push('D'),
            'ß' => out.push_str("ss"),
            'æ' => out.push_str("ae"),
            'Æ' => out.push_str("Ae"),
            'œ' => out.push_str("oe"),
            'Œ' => out.push_str("Oe"),
            'þ' => out.push_str("th"),
            'Þ' => out.push_str("Th"),
            // Kiril
            'а' | 'А' => out.push(if c.is_uppercase() { 'A' } else { 'a' }),
            'б' | 'Б' => out.push(if c.is_uppercase() { 'B' } else { 'b' }),
            'в' | 'В' => out.push(if c.is_uppercase() { 'V' } else { 'v' }),
            'г' | 'Г' => out.push(if c.is_uppercase() { 'G' } else { 'g' }),
            'д' | 'Д' => out.push(if c.is_uppercase() { 'D' } else { 'd' }),
            'е' | 'Е' | 'ё' | 'Ё' | 'э' | 'Э' => {
                out.push(if c.is_uppercase() { 'E' } else { 'e' })
            }
            'ж' | 'Ж' => out.push_str(if c.is_uppercase() { "Zh" } else { "zh" }),
            'з' | 'З' => out.push(if c.is_uppercase() { 'Z' } else { 'z' }),
            'и' | 'И' | 'й' | 'Й' | 'і' | 'І' => {
                out.push(if c.is_uppercase() { 'I' } else { 'i' })
            }
            'к' | 'К' => out.push(if c.is_uppercase() { 'K' } else { 'k' }),
            'л' | 'Л' => out.push(if c.is_uppercase() { 'L' } else { 'l' }),
            'м' | 'М' => out.push(if c.is_uppercase() { 'M' } else { 'm' }),
            'н' | 'Н' => out.push(if c.is_uppercase() { 'N' } else { 'n' }),
            'о' | 'О' => out.push(if c.is_uppercase() { 'O' } else { 'o' }),
            'п' | 'П' => out.push(if c.is_uppercase() { 'P' } else { 'p' }),
            'р' | 'Р' => out.push(if c.is_uppercase() { 'R' } else { 'r' }),
            'с' | 'С' => out.push(if c.is_uppercase() { 'S' } else { 's' }),
            'т' | 'Т' => out.push(if c.is_uppercase() { 'T' } else { 't' }),
            'у' | 'У' => out.push(if c.is_uppercase() { 'U' } else { 'u' }),
            'ф' | 'Ф' => out.push(if c.is_uppercase() { 'F' } else { 'f' }),
            'х' | 'Х' => out.push_str(if c.is_uppercase() { "Kh" } else { "kh" }),
            'ц' | 'Ц' => out.push_str(if c.is_uppercase() { "Ts" } else { "ts" }),
            'ч' | 'Ч' => out.push_str(if c.is_uppercase() { "Ch" } else { "ch" }),
            'ш' | 'Ш' => out.push_str(if c.is_uppercase() { "Sh" } else { "sh" }),
            'щ' | 'Щ' => out.push_str(if c.is_uppercase() { "Shch" } else { "shch" }),
            'ъ' | 'Ъ' | 'ь' | 'Ь' => {}
            'ы' | 'Ы' => out.push(if c.is_uppercase() { 'Y' } else { 'y' }),
            'ю' | 'Ю' => out.push_str(if c.is_uppercase() { "Yu" } else { "yu" }),
            'я' | 'Я' => out.push_str(if c.is_uppercase() { "Ya" } else { "ya" }),
            'є' | 'Є' => out.push_str(if c.is_uppercase() { "Ye" } else { "ye" }),
            'ї' | 'Ї' => out.push_str(if c.is_uppercase() { "Yi" } else { "yi" }),
            'ґ' | 'Ґ' => out.push(if c.is_uppercase() { 'G' } else { 'g' }),
            // Yunani
            'α' | 'Α' | 'ά' | 'Ά' => out.push(if c.is_uppercase() { 'A' } else { 'a' }),
            'β' | 'Β' => out.push(if c.is_uppercase() { 'B' } else { 'b' }),
            'γ' | 'Γ' => out.push(if c.is_uppercase() { 'G' } else { 'g' }),
            'δ' | 'Δ' => out.push(if c.is_uppercase() { 'D' } else { 'd' }),
            'ε' | 'Ε' | 'έ' | 'Έ' => out.push(if c.is_uppercase() { 'E' } else { 'e' }),
            'ζ' | 'Ζ' => out.push(if c.is_uppercase() { 'Z' } else { 'z' }),
            'η' | 'Η' | 'ή' | 'Ή' => out.push(if c.is_uppercase() { 'I' } else { 'i' }),
            'θ' | 'Θ' => out.push_str(if c.is_uppercase() { "Th" } else { "th" }),
            'ι' | 'Ι' | 'ί' | 'Ί' | 'ϊ' | 'Ϊ' => {
                out.push(if c.is_uppercase() { 'I' } else { 'i' })
            }
            'κ' | 'Κ' => out.push(if c.is_uppercase() { 'K' } else { 'k' }),
            'λ' | 'Λ' => out.push(if c.is_uppercase() { 'L' } else { 'l' }),
            'μ' | 'Μ' => out.push(if c.is_uppercase() { 'M' } else { 'm' }),
            'ν' | 'Ν' => out.push(if c.is_uppercase() { 'N' } else { 'n' }),
            'ξ' | 'Ξ' => out.push(if c.is_uppercase() { 'X' } else { 'x' }),
            'ο' | 'Ο' | 'ό' | 'Ό' => out.push(if c.is_uppercase() { 'O' } else { 'o' }),
            'π' | 'Π' => out.push(if c.is_uppercase() { 'P' } else { 'p' }),
            'ρ' | 'Ρ' => out.push(if c.is_uppercase() { 'R' } else { 'r' }),
            'σ' | 'Σ' | 'ς' => out.push(if c.is_uppercase() { 'S' } else { 's' }),
            'τ' | 'Τ' => out.push(if c.is_uppercase() { 'T' } else { 't' }),
            'υ' | 'Υ' | 'ύ' | 'Ύ' | 'ϋ' | 'Ϋ' => {
                out.push(if c.is_uppercase() { 'Y' } else { 'y' })
            }
            'φ' | 'Φ' => out.push_str(if c.is_uppercase() { "Ph" } else { "ph" }),
            'χ' | 'Χ' => out.push_str(if c.is_uppercase() { "Ch" } else { "ch" }),
            'ψ' | 'Ψ' => out.push_str(if c.is_uppercase() { "Ps" } else { "ps" }),
            'ω' | 'Ω' | 'ώ' | 'Ώ' => out.push(if c.is_uppercase() { 'O' } else { 'o' }),
            _ => {
                if let Some(r) = kana(c) {
                    out.push_str(r);
                } else if let Some(r) = hangul(c) {
                    out.push_str(&r);
                } else {
                    out.push(c);
                }
            }
        }
    }
    out
}

fn kana(c: char) -> Option<&'static str> {
    Some(match c {
        'あ' | 'ア' => "a",
        'い' | 'イ' => "i",
        'う' | 'ウ' => "u",
        'え' | 'エ' => "e",
        'お' | 'オ' => "o",
        'か' | 'カ' => "ka",
        'き' | 'キ' => "ki",
        'く' | 'ク' => "ku",
        'け' | 'ケ' => "ke",
        'こ' | 'コ' => "ko",
        'が' | 'ガ' => "ga",
        'ぎ' | 'ギ' => "gi",
        'ぐ' | 'グ' => "gu",
        'げ' | 'ゲ' => "ge",
        'ご' | 'ゴ' => "go",
        'さ' | 'サ' => "sa",
        'し' | 'シ' => "shi",
        'す' | 'ス' => "su",
        'せ' | 'セ' => "se",
        'そ' | 'ソ' => "so",
        'ざ' | 'ザ' => "za",
        'じ' | 'ジ' => "ji",
        'ず' | 'ズ' => "zu",
        'ぜ' | 'ゼ' => "ze",
        'ぞ' | 'ゾ' => "zo",
        'た' | 'タ' => "ta",
        'ち' | 'チ' => "chi",
        'つ' | 'ツ' => "tsu",
        'て' | 'テ' => "te",
        'と' | 'ト' => "to",
        'だ' | 'ダ' => "da",
        'ぢ' | 'ヂ' => "ji",
        'づ' | 'ヅ' => "zu",
        'で' | 'デ' => "de",
        'ど' | 'ド' => "do",
        'な' | 'ナ' => "na",
        'に' | 'ニ' => "ni",
        'ぬ' | 'ヌ' => "nu",
        'ね' | 'ネ' => "ne",
        'の' | 'ノ' => "no",
        'は' | 'ハ' => "ha",
        'ひ' | 'ヒ' => "hi",
        'ふ' | 'フ' => "fu",
        'へ' | 'ヘ' => "he",
        'ほ' | 'ホ' => "ho",
        'ば' | 'バ' => "ba",
        'び' | 'ビ' => "bi",
        'ぶ' | 'ブ' => "bu",
        'べ' | 'ベ' => "be",
        'ぼ' | 'ボ' => "bo",
        'ぱ' | 'パ' => "pa",
        'ぴ' | 'ピ' => "pi",
        'ぷ' | 'プ' => "pu",
        'ぺ' | 'ペ' => "pe",
        'ぽ' | 'ポ' => "po",
        'ま' | 'マ' => "ma",
        'み' | 'ミ' => "mi",
        'む' | 'ム' => "mu",
        'め' | 'メ' => "me",
        'も' | 'モ' => "mo",
        'や' | 'ヤ' => "ya",
        'ゆ' | 'ユ' => "yu",
        'よ' | 'ヨ' => "yo",
        'ら' | 'ラ' => "ra",
        'り' | 'リ' => "ri",
        'る' | 'ル' => "ru",
        'れ' | 'レ' => "re",
        'ろ' | 'ロ' => "ro",
        'わ' | 'ワ' => "wa",
        'を' | 'ヲ' => "wo",
        'ん' | 'ン' => "n",
        'ぁ' | 'ァ' => "a",
        'ぃ' | 'ィ' => "i",
        'ぅ' | 'ゥ' => "u",
        'ぇ' | 'ェ' => "e",
        'ぉ' | 'ォ' => "o",
        'ゃ' | 'ャ' => "ya",
        'ゅ' | 'ュ' => "yu",
        'ょ' | 'ョ' => "yo",
        'っ' | 'ッ' => "",
        'ー' => "-",
        'ゎ' | 'ヮ' => "wa",
        _ => return None,
    })
}

fn hangul(c: char) -> Option<String> {
    let code = c as u32;
    if !(0xAC00..=0xD7A3).contains(&code) {
        return None;
    }
    let n = code - 0xAC00;
    let cho = [
        "g", "kk", "n", "d", "tt", "r", "m", "b", "pp", "s", "ss", "", "j", "jj", "ch", "k", "t",
        "p", "h",
    ];
    let jung = [
        "a", "ae", "ya", "yae", "eo", "e", "yeo", "ye", "o", "wa", "wae", "oe", "yo", "u", "wo",
        "we", "wi", "yu", "eu", "ui", "i",
    ];
    let jong = [
        "", "k", "k", "ks", "n", "nj", "nh", "t", "l", "lk", "lm", "lb", "ls", "lt", "lp", "lh",
        "m", "p", "ps", "t", "t", "ng", "t", "t", "k", "t", "p", "t",
    ];
    Some(format!(
        "{}{}{}",
        cho[(n / 588) as usize],
        jung[((n % 588) / 28) as usize],
        jong[(n % 28) as usize]
    ))
}

#[cfg(test)]
mod tests {
    use super::romanize;
    #[test]
    fn latin_kiril_yunani_kana_hangul() {
        assert_eq!(romanize("café naïve"), "cafe naive");
        assert_eq!(romanize("Привет"), "Privet");
        assert_eq!(romanize("αγάπη"), "agapi");
        assert_eq!(romanize("さくら"), "sakura");
        assert_eq!(romanize("사랑"), "sarang");
        // Hanzi tidak dikarang bacaannya.
        assert_eq!(romanize("愛"), "愛");
    }
}
