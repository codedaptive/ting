// codechi:test zit
use super::is_mpeg_transport_stream;
use crate::MPEG_TS_SNIFF_BYTES;

const PACKET: usize = 188;

/// The fork's `makeMpegTs`: `packets` x 188 bytes, 0x47 then pseudo-random payload, a zero pointer field.
fn make_mpeg_ts(packets: usize, seed: u32) -> Vec<u8> {
    let mut x = seed;
    let mut buf: Vec<u8> = (0..packets * PACKET)
        .map(|i| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            if i % PACKET == 0 { 0x47 } else { (x >> 24) as u8 }
        })
        .collect();
    buf[4] = 0;
    buf
}

/// The fork's `makeGammaSource`: TypeScript with `G` at the start of each of its first `packets` strides.
fn make_gamma_source(packets: usize, nul: bool) -> String {
    let mut text = String::new();
    for i in 0..packets {
        let line = format!("Gamma{i}();{}", if nul && i == 1 { " // \u{0}" } else { "" });
        text += &format!("{line}{}\n", " ".repeat(PACKET - line.len() - 1));
    }
    for i in 0..packets {
        text += &format!("export function Gamma{i}() {{ return {i}; }}\n");
    }
    text + "export function realFn() { return 1; }\n"
}

#[test]
fn the_sniff_is_sixteen_packets() {
    assert_eq!(MPEG_TS_SNIFF_BYTES, 16 * PACKET);
}

#[test]
fn recognises_a_transport_stream_from_its_head() {
    let ts = make_mpeg_ts(40, 1);
    assert!(is_mpeg_transport_stream(&ts[..MPEG_TS_SNIFF_BYTES]));
    assert!(is_mpeg_transport_stream(&ts));
}

#[test]
fn needs_sixteen_aligned_sync_bytes() {
    let ts = make_mpeg_ts(40, 1);
    assert!(!is_mpeg_transport_stream(&ts[..15 * PACKET]));
    for packet in [2, 15] {
        let mut broken = ts.clone();
        broken[packet * PACKET] = 0x48;
        assert!(!is_mpeg_transport_stream(&broken));
    }
    assert!(!is_mpeg_transport_stream(&[]));
}

#[test]
fn recognises_a_stream_opening_with_stuffed_pat_and_pmt_packets() {
    let mut buf = make_mpeg_ts(40, 7);
    for start in [0, PACKET] {
        buf[start + 4..start + PACKET].fill(0xff);
        buf[start + 1] = 0x40;
        buf[start + 2] = if start == 0 { 0x00 } else { 0x10 };
        buf[start + 3] = 0x10;
    }
    assert!(is_mpeg_transport_stream(&buf[..MPEG_TS_SNIFF_BYTES]));
}

#[test]
fn does_not_take_source_with_g_at_every_stride_for_video() {
    let bytes = make_gamma_source(4, false).into_bytes();
    assert_eq!((bytes[0], bytes[3 * PACKET]), (0x47, 0x47));
    assert!(!is_mpeg_transport_stream(&bytes));
    for packets in [4, 16, 20] {
        let bytes = make_gamma_source(packets, true).into_bytes();
        assert!(bytes.contains(&0));
        assert!(!is_mpeg_transport_stream(&bytes[..bytes.len().min(MPEG_TS_SNIFF_BYTES)]));
    }
}
