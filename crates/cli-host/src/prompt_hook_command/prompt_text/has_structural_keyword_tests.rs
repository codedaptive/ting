// codechi:test zut
use super::has_structural_keyword::has_structural_keyword;

#[test]
fn zut_english_keywords_have_word_boundaries() {
    for prompt in ["how does article publish work", "where is the token validated", "trace the request flow", "what calls parseToken"] {
        assert!(has_structural_keyword(prompt), "{prompt}");
    }
    assert!(!has_structural_keyword("water the flower"));
}

#[test]
fn zut_chinese_keywords_match_without_boundaries() {
    for prompt in ["介绍文章发布流程", "登录是如何实现的", "这个函数的调用链", "支付模块依赖哪些服务"] {
        assert!(has_structural_keyword(prompt), "{prompt}");
    }
    assert!(!has_structural_keyword("修复这个拼写错误"));
}

#[test]
fn zut_bare_code_tokens_are_not_keywords() {
    assert!(!has_structural_keyword("看看 get_user 这段逻辑"));
    assert!(!has_structural_keyword("I really love JavaScript"));
}

#[test]
fn zut_french_structural_prompts_match() {
    for prompt in ["comment marche la state machine des commandes ?", "explique l'architecture du module de stock", "qui appelle cette fonction de parsing ?", "de quoi dépend le module de paiement ?"] {
        assert!(has_structural_keyword(prompt), "{prompt}");
    }
}

#[test]
fn zut_accented_keyword_edges_match() {
    assert!(has_structural_keyword("où est validé le token ?"));
    assert!(has_structural_keyword("d'où vient cette valeur ?"));
}

#[test]
fn zut_spanish_portuguese_german_italian_match() {
    for prompt in ["¿cómo funciona la máquina de estados de pedidos?", "¿qué rompe este cambio?", "como funciona a máquina de estados dos pedidos?", "qual é a arquitetura do módulo de estoque?", "wie funktioniert die Zustandsmaschine für Bestellungen?", "wovon hängt das Zahlungsmodul ab?", "come funziona la macchina a stati degli ordini?", "spiegami la struttura del modulo ordini"] {
        assert!(has_structural_keyword(prompt), "{prompt}");
    }
}

#[test]
fn zut_russian_japanese_korean_traditional_chinese_match() {
    for prompt in ["как работает конечный автомат заказов?", "от чего зависит модуль оплаты?", "注文のステートマシンの仕組みを説明して", "この関数の呼び出しの流れは?", "주문 상태 머신은 어떻게 작동하나요?", "訂單狀態機的架構是怎麼實現的?"] {
        assert!(has_structural_keyword(prompt), "{prompt}");
    }
}

#[test]
fn zut_english_derived_forms_match() {
    assert!(has_structural_keyword("explain the architecture of the stock module"));
    assert!(has_structural_keyword("what are the dependencies of the parser?"));
}

#[test]
fn zut_second_tier_languages_match() {
    for prompt in ["state machine của đơn hàng hoạt động thế nào?", "sipariş durum makinesi nasıl çalışıyor?", "bu fonksiyonun bağımlılıkları neler?", "bagaimana cara kerja mesin status pesanan?", "jak działa maszyna stanów zamówień?", "co wywołuje tę funkcję?", "як працює кінцевий автомат замовлень?", "від чого залежить модуль оплати?", "hoe werkt de state machine van bestellingen?", "jak funguje stavový automat objednávek?", "cum funcționează mașina de stări a comenzilor?", "hogyan működik a rendelések állapotgépe?", "πώς λειτουργεί η μηχανή καταστάσεων παραγγελιών;", "hur fungerar orderns tillståndsmaskin?", "hvordan fungerer ordrenes tilstandsmaskin?", "miten tilausten tilakone toimii?", "ऑर्डर स्टेट मशीन कैसे काम करती है?"] {
        assert!(has_structural_keyword(prompt), "{prompt}");
    }
}

#[test]
fn zut_rtl_and_thai_match_proclitics_and_unsegmented_text() {
    for prompt in ["كيف تعمل آلة حالات الطلبات؟", "وكيف يعتمد هذا على قاعدة البيانات؟", "ماشین وضعیت سفارش‌ها چگونه کار می‌کند؟", "איך עובדת מכונת המצבים של ההזמנות?", "สถาปัตยกรรมของระบบทำงานอย่างไร"] {
        assert!(has_structural_keyword(prompt), "{prompt}");
    }
}

#[test]
fn zut_collisions_with_english_and_code_words_are_excluded() {
    for prompt in ["pad the buffer with zeros", "declare a var for the count", "refresh the token", "run the llama model locally", "come back to this later"] {
        assert!(!has_structural_keyword(prompt), "{prompt}");
    }
}

#[test]
fn zut_stems_match_only_at_word_start() {
    for prompt in ["restructure this paragraph", "an independent module", "water the flower"] {
        assert!(!has_structural_keyword(prompt), "{prompt}");
    }
}

#[test]
fn zut_bounded_stems_reject_ordinary_english_completions() {
    for prompt in ["he has a callus on his palm", "a lovely calligraphy font", "Connecticut is a state", "connective tissue damage", "she is very affectionate", "Tracey went home early"] {
        assert!(!has_structural_keyword(prompt), "{prompt}");
    }
}

#[test]
fn zut_bounded_stems_keep_structural_derived_forms() {
    for prompt in ["list the callers of parseToken", "what callbacks fire on save", "is submitOrder callable from the worker", "find every call site of dispose", "who called setupRouter", "trace the request", "we traced it to the cache layer", "add tracing to the pipeline", "which modules are affected by this change", "how do the connections get pooled", "the connector registers itself at boot"] {
        assert!(has_structural_keyword(prompt), "{prompt}");
    }
}

#[test]
fn zut_non_structural_prose_is_not_a_keyword() {
    for prompt in ["corrige cette faute de frappe", "arregla este error tipográfico", "behebe diesen Tippfehler", "исправь эту опечатку", "このタイプミスを直して", "이 오타를 수정해줘", "sửa lỗi chính tả này", "bu yazım hatasını düzelt", "popraw tę literówkę", "صحح هذا الخطأ الإملائي"] {
        assert!(!has_structural_keyword(prompt), "{prompt}");
    }
}

#[test]
fn zut_everyday_portuguese_spanish_and_german_are_not_keywords() {
    for prompt in ["eu como pizza toda sexta", "faz como a gente combinou ontem", "roda os testes como esta e me diz o resultado", "commita isso como fix, nao como feat", "hazlo como ayer", "mach es wie gestern", "COMO combinado ontem", "Wie gestern bitte", "como JavaScript?", "wie MissingService?", "run the tests and report back"] {
        assert!(!has_structural_keyword(prompt), "{prompt}");
    }
}

#[test]
fn zut_combining_marks_do_not_block_keyword_boundaries() {
    assert!(has_structural_keyword("\u{301}how"));
    assert!(has_structural_keyword("how\u{301}"));
    assert!(!has_structural_keyword("xhow"));
    assert!(!has_structural_keyword("howx"));
}

#[test]
fn zut_wo_and_woher_both_match() {
    assert!(has_structural_keyword("wo"));
    assert!(has_structural_keyword("woher"));
}
