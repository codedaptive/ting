// codechi:test zut
//! `node_wire_offset`: NaN sends nothing; an infinity goes out as the nearest finite number; only +Infinity has the
//! reply text put back, and only its past-the-end sentence.

use super::node_wire_offset::node_wire_offset;

const PAST_THE_END: &str =
    "**src/util.ts** has 4 lines — offset 1.7976931348623157e+308 is past the end. 0 deps";

#[test]
fn the_offset_is_sent_as_json_can_carry_it() {
    let rows: [(&str, Option<f64>, Option<f64>, Option<&str>); 8] = [
        ("absent", None, None, None),
        ("NaN", Some(f64::NAN), None, None),
        ("negative zero", Some(-0.0), Some(-0.0), None),
        ("whole", Some(3.0), Some(3.0), None),
        ("fraction", Some(2.5), Some(2.5), None),
        ("-Infinity", Some(f64::NEG_INFINITY), Some(-1.7976931348623157e308), None),
        (
            "+Infinity",
            Some(f64::INFINITY),
            Some(1.7976931348623157e308),
            Some("**src/util.ts** has 4 lines — offset Infinity is past the end. 0 deps"),
        ),
        ("largest finite", Some(f64::MAX), Some(1.7976931348623157e308), None),
    ];
    for (name, offset, sent, restored) in rows {
        let (value, restore) = node_wire_offset(offset);
        // Bits, so -0.0 is told from 0.0.
        let sent_bits = value.and_then(|value| value.as_f64()).map(f64::to_bits);
        assert_eq!(sent_bits, sent.map(f64::to_bits), "{name}: sent");
        let reply = restore.map(|(from, to)| PAST_THE_END.replacen(&from, to, 1));
        assert_eq!(reply.as_deref(), restored, "{name}: reply");
    }
}
