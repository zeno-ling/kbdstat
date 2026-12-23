//! Pure analysis over per-keycode press counts. No I/O — fully testable.

/// A physical key: display label, finger, and keyboard row (QWERTY positional).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeyInfo {
    pub label: &'static str,
    pub finger: Finger,
    pub row: Row,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Finger {
    LPinky,
    LRing,
    LMiddle,
    LIndex,
    RIndex,
    RMiddle,
    RRing,
    RPinky,
    Thumb,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Row {
    Number,
    Top,
    Home,
    Bottom,
    Special,
}

pub fn keymap() -> &'static std::collections::HashMap<u16, KeyInfo> {
    use {Finger::*, Row::*};
    static MAP: std::sync::OnceLock<std::collections::HashMap<u16, KeyInfo>> =
        std::sync::OnceLock::new();
    MAP.get_or_init(|| {
        type RowKeys = (Row, &'static [(&'static str, u16, Finger)]);
        let rows: &[RowKeys] = &[
            (
                Special,
                &[
                    ("esc", 1, LPinky),
                    ("tab", 15, LPinky),
                    ("caps", 58, LPinky),
                    ("enter", 28, RPinky),
                    ("backspace", 14, RPinky),
                    ("grave", 41, LPinky),
                ],
            ),
            (
                Number,
                &[
                    ("1", 2, LPinky),
                    ("2", 3, LRing),
                    ("3", 4, LMiddle),
                    ("4", 5, LIndex),
                    ("5", 6, LIndex),
                    ("6", 7, RIndex),
                    ("7", 8, RIndex),
                    ("8", 9, RMiddle),
                    ("9", 10, RRing),
                    ("0", 11, RPinky),
                    ("-", 12, RPinky),
                    ("=", 13, RPinky),
                ],
            ),
            (
                Top,
                &[
                    ("q", 16, LPinky),
                    ("w", 17, LRing),
                    ("e", 18, LMiddle),
                    ("r", 19, LIndex),
                    ("t", 20, LIndex),
                    ("y", 21, RIndex),
                    ("u", 22, RIndex),
                    ("i", 23, RMiddle),
                    ("o", 24, RRing),
                    ("p", 25, RPinky),
                    ("[", 26, RPinky),
                    ("]", 27, RPinky),
                    ("\\", 43, RPinky),
                ],
            ),
            (
                Home,
                &[
                    ("a", 30, LPinky),
                    ("s", 31, LRing),
                    ("d", 32, LMiddle),
                    ("f", 33, LIndex),
                    ("g", 34, LIndex),
                    ("h", 35, RIndex),
                    ("j", 36, RIndex),
                    ("k", 37, RMiddle),
                    ("l", 38, RRing),
                    (";", 39, RPinky),
                    ("'", 40, RPinky),
                ],
            ),
            (
                Bottom,
                &[
                    ("z", 44, LPinky),
                    ("x", 45, LRing),
                    ("c", 46, LMiddle),
                    ("v", 47, LIndex),
                    ("b", 48, LIndex),
                    ("n", 49, RIndex),
                    ("m", 50, RIndex),
                    (",", 51, RMiddle),
                    (".", 52, RRing),
                    ("/", 53, RPinky),
                ],
            ),
            (
                Special,
                &[
                    ("lshift", 42, LPinky),
                    ("rshift", 54, RPinky),
                    ("lctrl", 29, LPinky),
                    ("rctrl", 97, RPinky),
                    ("lalt", 56, LPinky),
                    ("ralt", 100, RPinky),
                    ("lsuper", 125, LPinky),
                    ("rsuper", 126, RPinky),
                    ("space", 57, Thumb),
                    ("up", 103, RPinky),
                    ("down", 108, RPinky),
                    ("left", 105, RPinky),
                    ("right", 106, RPinky),
                ],
            ),
        ];
        let mut m = std::collections::HashMap::new();
        for (row, keys) in rows {
            for (label, code, finger) in *keys {
                m.insert(
                    *code,
                    KeyInfo {
                        label,
                        finger: *finger,
                        row: *row,
                    },
                );
            }
        }
        m
    })
}

pub fn label_of(code: u16) -> String {
    keymap()
        .get(&code)
        .map(|k| k.label.to_string())
        .unwrap_or_else(|| format!("code{code}"))
}

/// Share of total presses for one key, in percent.
pub fn pct(counts: &std::collections::HashMap<u16, u64>, code: u16) -> f64 {
    let total: u64 = counts.values().sum();
    if total == 0 {
        return 0.0;
    }
    counts.get(&code).copied().unwrap_or(0) as f64 / total as f64 * 100.0
}

/// Total presses per finger, ordered by Finger.
pub fn finger_loads(counts: &std::collections::HashMap<u16, u64>) -> Vec<(Finger, u64)> {
    use std::collections::HashMap;
    let mut acc: HashMap<Finger, u64> = HashMap::new();
    for (code, info) in keymap() {
        if let Some(n) = counts.get(code) {
            *acc.entry(info.finger).or_insert(0) += *n;
        }
    }
    let all = [
        Finger::LPinky,
        Finger::LRing,
        Finger::LMiddle,
        Finger::LIndex,
        Finger::RIndex,
        Finger::RMiddle,
        Finger::RRing,
        Finger::RPinky,
        Finger::Thumb,
    ];
    all.iter()
        .map(|f| (*f, acc.get(f).copied().unwrap_or(0)))
        .collect()
}

/// All recommendations, each backed by the data that triggered it.
pub fn recommendations(counts: &std::collections::HashMap<u16, u64>) -> Vec<String> {
    let mut out = Vec::new();
    let total: u64 = counts.values().sum();
    if total == 0 {
        return vec!["no data yet — run `kbdstat run` for a while first".into()];
    }
    let esc = pct(counts, 1);
    if esc >= 2.0 {
        out.push(format!(
            "Esc 占 {esc:.1}%,已偏高(阈值 2%)——建议挪到 Caps Lock 位置或加到顺手层"
        ));
    }
    let (ls, rs) = (
        counts.get(&42).copied().unwrap_or(0),
        counts.get(&54).copied().unwrap_or(0),
    );
    if ls + rs > 500 && (rs as f64) < (ls as f64) * 0.1 {
        out.push(format!(
            "左 Shift {ls} 次 vs 右 Shift {rs} 次:右 Shift 基本闲置,反向手指负载可分担"
        ));
    }
    let arrows: u64 = [103u16, 108, 105, 106]
        .iter()
        .map(|c| counts.get(c).copied().unwrap_or(0))
        .sum();
    if arrows as f64 / total as f64 >= 0.05 {
        out.push(format!(
            "方向键占 {:.1}%,值得放进 home row 层",
            arrows as f64 / total as f64 * 100.0
        ));
    }
    let digits: u64 = (2u16..=11)
        .map(|c| counts.get(&c).copied().unwrap_or(0))
        .sum();
    if digits as f64 / total as f64 >= 0.10 {
        out.push(format!(
            "数字行占 {:.1}%,可考虑符号/数字层减少远端移动",
            digits as f64 / total as f64 * 100.0
        ));
    }
    if out.is_empty() {
        out.push("各项指标都在正常范围,暂无需调整".into());
    }
    out
}

/// Full human-readable report.
pub fn print(counts: &std::collections::HashMap<u16, u64>) {
    let total: u64 = counts.values().sum();
    println!("kbdstat — {total} presses total\n");
    if total == 0 {
        return;
    }
    let mut keys: Vec<(u16, u64)> = counts.iter().map(|(c, n)| (*c, *n)).collect();
    keys.sort_by_key(|a| std::cmp::Reverse(a.1));
    println!("== 最常用 15 键 ==");
    for (code, n) in keys.iter().take(15) {
        println!(
            "{:>10}  {:>7}  {:>5.1}%",
            label_of(*code),
            n,
            *n as f64 / total as f64 * 100.0
        );
    }
    println!("\n== 手指负载 ==");
    for (finger, n) in finger_loads(counts) {
        let name = match finger {
            Finger::LPinky => "左小指",
            Finger::LRing => "左无名",
            Finger::LMiddle => "左中指",
            Finger::LIndex => "左食指",
            Finger::RIndex => "右食指",
            Finger::RMiddle => "右中指",
            Finger::RRing => "右无名",
            Finger::RPinky => "右小指",
            Finger::Thumb => "拇指",
        };
        println!(
            "{name}  {:>7}  {:>5.1}%  [{}]",
            n,
            n as f64 / total as f64 * 100.0,
            "█".repeat((n as f64 / total as f64 * 40.0) as usize)
        );
    }
    println!("\n== 建议 ==");
    for r in recommendations(counts) {
        println!("· {r}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn counts(pairs: &[(u16, u64)]) -> HashMap<u16, u64> {
        pairs.iter().copied().collect()
    }

    #[test]
    fn keymap_covers_essential_keys() {
        let m = keymap();
        for code in [1u16, 14, 28, 30, 57, 42, 54, 103] {
            assert!(m.contains_key(&code), "missing {code}");
        }
    }

    #[test]
    fn pct_zero_when_empty() {
        assert_eq!(pct(&counts(&[]), 1), 0.0);
    }

    #[test]
    fn pct_correct() {
        let c = counts(&[(1, 5), (30, 5), (57, 10)]);
        assert_eq!(pct(&c, 1), 25.0);
        assert_eq!(pct(&c, 99), 0.0);
    }

    #[test]
    fn finger_loads_sum_all_and_fill_missing() {
        let c = counts(&[(30, 10), (31, 5), (36, 20), (57, 100)]); // a LPinky, s LRing, j RIndex, space Thumb
        let loads = finger_loads(&c);
        assert_eq!(loads.len(), 9);
        let sum: u64 = loads.iter().map(|(_, n)| n).sum();
        assert_eq!(sum, 135);
        let l_pinky = loads.iter().find(|(f, _)| *f == Finger::LPinky).unwrap().1;
        assert_eq!(l_pinky, 10); // a=10; s 属于 LRing
        let l_ring = loads.iter().find(|(f, _)| *f == Finger::LRing).unwrap().1;
        assert_eq!(l_ring, 5);
    }

    #[test]
    fn recommendation_triggers_on_hot_esc() {
        let c = counts(&[(1, 20), (30, 80)]);
        let r = recommendations(&c);
        assert!(r.iter().any(|s| s.contains("Esc")), "{r:?}");
    }

    #[test]
    fn recommendation_silent_on_cold_esc() {
        let c = counts(&[(1, 1), (30, 999)]);
        let r = recommendations(&c);
        assert!(!r.iter().any(|s| s.contains("Esc")), "{r:?}");
    }

    #[test]
    fn recommendation_flags_shift_imbalance() {
        let c = counts(&[(42, 600), (54, 2), (57, 100)]);
        let r = recommendations(&c);
        assert!(r.iter().any(|s| s.contains("Shift")), "{r:?}");
    }

    #[test]
    fn recommendation_flags_arrow_heavy() {
        let c = counts(&[(103, 50), (108, 50), (30, 900)]);
        let r = recommendations(&c);
        assert!(r.iter().any(|s| s.contains("方向键")), "{r:?}");
    }

    #[test]
    fn recommendation_empty_data() {
        assert!(recommendations(&counts(&[]))[0].contains("no data"));
    }
}
