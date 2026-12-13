use cli_host_text::has_structural_keyword;

#[test]
fn structural_phrases_match_across_languages_and_derived_forms() {
    for prompt in [
        "how does article publish work",
        "where is the token validated",
        "trace the request flow",
        "what calls parseToken",
        "介绍文章发布流程",
        "登录是如何实现的",
        "这个函数的调用链",
        "支付模块依赖哪些服务",
        "comment marche la state machine des commandes ?",
        "explique l'architecture du module de stock",
        "qui appelle cette fonction de parsing ?",
        "de quoi dépend le module de paiement ?",
        "où est validé le token ?",
        "d'où vient cette valeur ?",
        "¿cómo funciona la máquina de estados de pedidos?",
        "¿qué rompe este cambio?",
        "como funciona a máquina de estados dos pedidos?",
        "qual é a arquitetura do módulo de estoque?",
        "wie funktioniert die Zustandsmaschine für Bestellungen?",
        "wovon hängt das Zahlungsmodul ab?",
        "come funziona la macchina a stati degli ordini?",
        "spiegami la struttura del modulo ordini",
        "как работает конечный автомат заказов?",
        "от чего зависит модуль оплаты?",
        "注文のステートマシンの仕組みを説明して",
        "この関数の呼び出しの流れは?",
        "주문 상태 머신은 어떻게 작동하나요?",
        "訂單狀態機的架構是怎麼實現的?",
        "explain the architecture of the stock module",
        "what are the dependencies of the parser?",
        "state machine của đơn hàng hoạt động thế nào?",
        "sipariş durum makinesi nasıl çalışıyor?",
        "bu fonksiyonun bağımlılıkları neler?",
        "bagaimana cara kerja mesin status pesanan?",
        "jak działa maszyna stanów zamówień?",
        "co wywołuje tę funkcję?",
        "як працює кінцевий автомат замовлень?",
        "від чого залежить модуль оплати?",
        "hoe werkt de state machine van bestellingen?",
        "jak funguje stavový automat objednávek?",
        "cum funcționează mașina de stări a comenzilor?",
        "hogyan működik a rendelések állapotgépe?",
        "πώς λειτουργεί η μηχανή καταστάσεων παραγγελιών;",
        "hur fungerar orderns tillståndsmaskin?",
        "hvordan fungerer ordrenes tilstandsmaskin?",
        "miten tilausten tilakone toimii?",
        "ऑर्डर स्टेट मशीन कैसे काम करती है?",
        "كيف تعمل آلة حالات الطلبات؟",
        "وكيف يعتمد هذا على قاعدة البيانات؟",
        "ماشین وضعیت سفارش‌ها چگونه کار می‌کند؟",
        "איך עובדת מכונת המצבים של ההזמנות?",
        "สถาปัตยกรรมของระบบทำงานอย่างไร",
        "list the callers of parseToken",
        "what callbacks fire on save",
        "is submitOrder callable from the worker",
        "find every call site of dispose",
        "who called setupRouter",
        "trace the request",
        "we traced it to the cache layer",
        "add tracing to the pipeline",
        "which modules are affected by this change",
        "how do the connections get pooled",
        "the connector registers itself at boot",
    ] {
        assert!(has_structural_keyword(prompt), "{prompt}");
    }
}

#[test]
fn ordinary_prose_and_code_words_do_not_trigger_the_hook() {
    for prompt in [
        "water the flower",
        "修复这个拼写错误",
        "pad the buffer with zeros",
        "declare a var for the count",
        "refresh the token",
        "run the llama model locally",
        "come back to this later",
        "he has a callus on his palm",
        "a lovely calligraphy font",
        "Connecticut is a state",
        "connective tissue damage",
        "she is very affectionate",
        "Tracey went home early",
        "eu como pizza toda sexta",
        "faz como a gente combinou ontem",
        "roda os testes como esta e me diz o resultado",
        "commita isso como fix, nao como feat",
        "hazlo como ayer",
        "mach es wie gestern",
        "COMO combinado ontem",
        "Wie gestern bitte",
        "como JavaScript?",
        "wie MissingService?",
        "run the tests and report back",
    ] {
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
