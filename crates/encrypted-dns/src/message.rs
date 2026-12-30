use dns_privacy::{DnsQuery, DnsRecordType};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageError {
    Invalid,
}

pub fn build_query(id: u16, query: &DnsQuery) -> Result<Vec<u8>, MessageError> {
    let name = normalize_name(&query.domain).ok_or(MessageError::Invalid)?;
    let qtype = match query.record_type {
        DnsRecordType::A => 1u16,
        DnsRecordType::AAAA => 28u16,
        DnsRecordType::Other(_) => return Err(MessageError::Invalid),
    };
    let mut out = Vec::with_capacity(32);
    out.extend_from_slice(&id.to_be_bytes());
    out.extend_from_slice(&0x0100u16.to_be_bytes()); // RD
    out.extend_from_slice(&1u16.to_be_bytes()); // QDCOUNT
    out.extend_from_slice(&0u16.to_be_bytes()); // ANCOUNT
    out.extend_from_slice(&0u16.to_be_bytes()); // NSCOUNT
    out.extend_from_slice(&0u16.to_be_bytes()); // ARCOUNT
    for label in name.split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err(MessageError::Invalid);
        }
        out.push(label.len() as u8);
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
    out.extend_from_slice(&qtype.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes()); // IN
    Ok(out)
}

pub fn parse_addresses(
    expected_id: u16,
    query: &DnsQuery,
    msg: &[u8],
) -> Result<Vec<IpAddr>, MessageError> {
    if msg.len() < 12 {
        return Err(MessageError::Invalid);
    }
    let id = u16::from_be_bytes([msg[0], msg[1]]);
    if id != expected_id {
        return Err(MessageError::Invalid);
    }
    let flags = u16::from_be_bytes([msg[2], msg[3]]);
    if flags & 0x8000 == 0 {
        return Err(MessageError::Invalid);
    } // QR must be 1
    if flags & 0x000F != 0 {
        return Err(MessageError::Invalid);
    } // RCODE must be 0
    let qd = u16::from_be_bytes([msg[4], msg[5]]) as usize;
    let an = u16::from_be_bytes([msg[6], msg[7]]) as usize;
    let mut pos = 12usize;
    let expected_name = normalize_name(&query.domain).ok_or(MessageError::Invalid)?;
    let expected_qtype = match query.record_type {
        DnsRecordType::A => 1u16,
        DnsRecordType::AAAA => 28u16,
        DnsRecordType::Other(_) => return Err(MessageError::Invalid),
    };
    for _ in 0..qd {
        let name = read_name(msg, &mut pos)?;
        let qtype = read_u16(msg, &mut pos)?;
        let qclass = read_u16(msg, &mut pos)?;
        if name != expected_name || qtype != expected_qtype || qclass != 1 {
            return Err(MessageError::Invalid);
        }
    }
    let mut out = Vec::new();
    for _ in 0..an {
        let _name = read_name(msg, &mut pos)?;
        let rtype = read_u16(msg, &mut pos)?;
        let _class = read_u16(msg, &mut pos)?;
        let _ttl = read_u32(msg, &mut pos)?;
        let rdlen = read_u16(msg, &mut pos)? as usize;
        if pos + rdlen > msg.len() {
            return Err(MessageError::Invalid);
        }
        let rdata = &msg[pos..pos + rdlen];
        pos += rdlen;
        match (rtype, rdlen) {
            (1, 4) => out.push(IpAddr::V4(Ipv4Addr::new(
                rdata[0], rdata[1], rdata[2], rdata[3],
            ))),
            (28, 16) => {
                let mut b = [0u8; 16];
                b.copy_from_slice(rdata);
                out.push(IpAddr::V6(Ipv6Addr::from(b)));
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err(MessageError::Invalid);
    }
    Ok(out)
}

fn normalize_name(domain: &str) -> Option<String> {
    let s = domain.trim().trim_end_matches('.').to_ascii_lowercase();
    if s.is_empty() {
        return None;
    }
    Some(s)
}

fn read_u16(msg: &[u8], pos: &mut usize) -> Result<u16, MessageError> {
    if *pos + 2 > msg.len() {
        return Err(MessageError::Invalid);
    }
    let v = u16::from_be_bytes([msg[*pos], msg[*pos + 1]]);
    *pos += 2;
    Ok(v)
}
fn read_u32(msg: &[u8], pos: &mut usize) -> Result<u32, MessageError> {
    if *pos + 4 > msg.len() {
        return Err(MessageError::Invalid);
    }
    let v = u32::from_be_bytes([msg[*pos], msg[*pos + 1], msg[*pos + 2], msg[*pos + 3]]);
    *pos += 4;
    Ok(v)
}
fn read_name(msg: &[u8], pos: &mut usize) -> Result<String, MessageError> {
    let mut labels = Vec::new();
    let mut jumped = false;
    let mut cur = *pos;
    let mut end = *pos;
    let mut guard = 0usize;
    loop {
        guard += 1;
        if guard > msg.len() + 5 {
            return Err(MessageError::Invalid);
        }
        if cur >= msg.len() {
            return Err(MessageError::Invalid);
        }
        let len = msg[cur];
        if len & 0xC0 == 0xC0 {
            if cur + 1 >= msg.len() {
                return Err(MessageError::Invalid);
            }
            let ptr = (((len & 0x3F) as usize) << 8) | (msg[cur + 1] as usize);
            if !jumped {
                end = cur + 2;
            }
            cur = ptr;
            jumped = true;
            continue;
        }
        if len == 0 {
            if !jumped {
                end = cur + 1;
            }
            break;
        }
        let l = len as usize;
        cur += 1;
        if cur + l > msg.len() {
            return Err(MessageError::Invalid);
        }
        let label = std::str::from_utf8(&msg[cur..cur + l]).map_err(|_| MessageError::Invalid)?;
        labels.push(label.to_ascii_lowercase());
        cur += l;
        if !jumped {
            end = cur;
        }
    }
    *pos = end;
    Ok(labels.join("."))
}
