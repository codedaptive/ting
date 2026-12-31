// codechi:test zit
use super::VbReceiverType;
use crate::vbnet::types::VbType;

// Fork vbnet-receivers.ts:1185-1200: a bound name whose type the source does not show is `null` (`Unknown`); one
// with a type is that type.
#[test]
fn zut_vb_receiver_type_from_option() {
    let widget = VbType {
        name: "Widget".to_string(),
        ..VbType::default()
    };
    let rows = [
        (None, VbReceiverType::Unknown),
        (Some(widget.clone()), VbReceiverType::Typed(widget)),
    ];
    for (input, want) in rows {
        assert_eq!(VbReceiverType::from(input.clone()), want, "{input:?}");
    }
}
