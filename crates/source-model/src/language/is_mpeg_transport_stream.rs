//! `is_mpeg_transport_stream`: whether a `.ts` file's head is video rather than TypeScript.

/// The MPEG-TS sync byte every packet opens with (the letter `G`).
const MPEG_TS_SYNC_BYTE: u8 = 0x47;

/// The share of the head that must be control bytes for it to count as binary: compressed audio and video put about
/// one byte in eight there, source text none.
const MPEG_TS_MIN_CONTROL_SHARE: f64 = 1.0 / 64.0;

/// The fork's `isMpegTransportStream`. Golden video fixtures share TypeScript's extension, and a parser takes many
/// seconds over such a clip for no symbols, so this is decided from the head before any parse. Both are required:
/// the sync byte at every 188-byte packet boundary of the first sixteen packets, and at least 1/64 of `head` being
/// control bytes (below 0x20, other than tab through carriage return). The first alone could match source with a
/// `G` at every 188th byte; one NUL in a comment is still TypeScript, while a compressed payload has dozens of control
/// bytes. `head` is the first `MPEG_TS_SNIFF_BYTES` (or fewer) bytes of the file.
pub fn is_mpeg_transport_stream(head: &[u8]) -> bool {
    let last_sync = MPEG_TS_PACKET_SIZE * (MPEG_TS_MIN_PACKETS - 1);
    if head.len() <= last_sync {
        return false;
    }
    if (0..=last_sync)
        .step_by(MPEG_TS_PACKET_SIZE)
        .any(|offset| head[offset] != MPEG_TS_SYNC_BYTE)
    {
        return false;
    }
    let control = head
        .iter()
        .filter(|&&b| b < 0x20 && !(0x09..=0x0d).contains(&b))
        .count();
    control as f64 >= head.len() as f64 * MPEG_TS_MIN_CONTROL_SHARE
}

/// Consecutive packets whose sync byte must line up before a file counts as video: 3 KB of head. A stream shorter
/// than that is cheap to parse anyway; the cost the check exists for comes from clips hundreds of KB long.
pub(super) const MPEG_TS_MIN_PACKETS: usize = 16;

/// An MPEG transport stream is fixed 188-byte packets, each opening with the sync byte.
pub(super) const MPEG_TS_PACKET_SIZE: usize = 188;

/// Bytes of head `is_mpeg_transport_stream` needs: sixteen packets.
pub const MPEG_TS_SNIFF_BYTES: usize = MPEG_TS_PACKET_SIZE * MPEG_TS_MIN_PACKETS;
