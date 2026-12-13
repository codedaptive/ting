//! `STRUCTURAL_UNSEGMENTED`: the fork's substring structural keywords (`directory.ts` at `4fdda779`), entry for
//! entry. Each entry is a plain, case-sensitive substring.

/// Structural keywords matched as bare SUBSTRINGS, for languages where a boundary can't be relied on: scripts with no
/// word separators (Chinese — simplified AND traditional — Japanese, Thai), Korean (spaced, but particles attach
/// directly to the noun: 구조가/구조를), and Arabic / Farsi / Hebrew (spaced, but proclitics attach to the word:
/// وكيف "and-how", והמבנה "and-the-structure"). A word boundary can never fire between Han characters, which was
/// fork issue #994: an English-only gate silently no-op'd every Chinese prompt. The sets mirror the English intent
/// (如何/怎么/怎麼/どうやって/どのように/어떻게/كيف/چگونه/چطور/איך/อย่างไร/ยังไง=how,
/// 在哪/哪里/哪裡/어디/أين/كجا/איפה/ที่ไหน=where, 流程/流向/流れ/흐름/تدفق/זרימה=flow,
/// 路径/路徑/経路/경로/مسار/مسیر/נתיב/เส้นทาง=path,
/// 调用/調用/呼び出/호출/يستدعي/استدعاء/فراخوان/קורא/เรียกใช้=call,
/// 依赖/依賴/依存/의존/يعتمد/تعتمد/وابسته/תלוי/ขึ้นอยู่กับ=depend,
/// 影响/影響/영향/يؤثر/تأثير/تأثیر/משפיע/ผลกระทบ=impact/affect,
/// 实现/實現/実装/구현=implement,
/// 架构/架構/アーキテクチャ/아키텍처/معماري/معماری/ארכיטקטור/สถาปัตยกรรม=architecture,
/// 结构/結構/構造/구조/بنية/هيكل/ساختار/מבנה/โครงสร้าง=structure,
/// 追踪/跟踪/追蹤/追跡/トレース/추적/تتبع/ติดตาม=trace,
/// يعمل/تعمل/ทำงาน=works) plus structural-overview words with no single clean English equivalent
/// (介绍/介紹/解析/分析/原理/机制/機制/仕組み/説明/설명/動作/동작/작동/اشرح/شرح/توضیح/הסבר/อธิบาย=explain).
///
/// KNOWN, ACCEPTED false-positive class (fork #1140): substring matching cannot see homograph compounds — Korean 구조
/// (structure) also fires inside 구조대 (rescue squad). Word segmentation returns 구조대 and the particle form 구조가
/// (which must keep matching) as equally opaque segments, and a 구조대 denylist would break 구조대로 ("according to
/// the structure"), a structural prompt. Silently no-op'ing every prompt in these languages (#994) costs more than
/// the occasional off-domain fire.
pub(super) const STRUCTURAL_UNSEGMENTED: &[&str] = &[
    "如何", "怎么", "怎麼", "在哪", "哪里", "哪裡", "追踪", "跟踪", "追蹤", "追跡", "トレース", "流程", "流向", "流れ", "路径",
    "路徑", "経路", "调用", "調用", "呼び出", "依赖", "依賴", "依存", "影响", "影響", "实现", "實現", "実装", "架构", "架構",
    "アーキテクチャ", "结构", "結構", "構造", "介绍", "介紹", "解析", "分析", "原理", "机制", "機制", "仕組み", "説明", "動作",
    "どうやって", "どのように", "어떻게", "어디", "호출", "흐름", "경로", "의존", "영향", "구현", "구조", "아키텍처", "추적", "동작",
    "작동", "설명", "كيف", "أين", "اين", "يستدعي", "استدعاء", "يعتمد", "تعتمد", "يؤثر", "تأثير",
    "معماري", "بنية", "هيكل", "تدفق", "مسار", "تتبع", "يعمل", "تعمل", "اشرح", "شرح", "چگونه",
    "چطور", "کجا", "فراخوان", "وابسته", "تأثیر", "معماری", "ساختار", "مسیر", "توضیح", "איך", "איפה",
    "קורא", "תלוי", "משפיע", "ארכיטקטור", "מבנה", "זרימה", "נתיב", "הסבר", "อย่างไร", "ยังไง",
    "ที่ไหน", "เรียกใช้", "ขึ้นอยู่กับ", "ผลกระทบ", "สถาปัตยกรรม", "โครงสร้าง", "เส้นทาง", "ติดตาม",
    "ทำงาน", "อธิบาย",
];
