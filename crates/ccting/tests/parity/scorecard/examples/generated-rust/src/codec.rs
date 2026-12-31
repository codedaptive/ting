use crate::generated::schema::MessageKind;

include!("generated/frame_consts.rs");

pub fn encode(kind: MessageKind, payload: &[u8]) -> Vec<u8> {
    let len = payload.len().min(MAX_PAYLOAD);
    let mut out = Vec::with_capacity(HEADER_LEN + len + 1);
    out.push(kind.to_u8());
    out.extend_from_slice(&(len as u16).to_be_bytes());
    out.extend_from_slice(&payload[..len]);
    out.push(checksum(&out));
    out
}

pub fn decode(frame: &[u8]) -> Option<(MessageKind, &[u8])> {
    if frame.len() < HEADER_LEN + 1 {
        return None;
    }
    let (body, sum) = frame.split_at(frame.len() - 1);
    if checksum(body) != sum[0] {
        return None;
    }
    let kind = MessageKind::from_u8(body[0])?;
    let len = u16::from_be_bytes([body[1], body[2]]) as usize;
    let payload = body.get(HEADER_LEN..HEADER_LEN + len)?;
    Some((kind, payload))
}
