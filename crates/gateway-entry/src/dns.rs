use dns_privacy::{DnsOutcome, DnsQuery, DnsRecordType};
use std::net::IpAddr;
use std::sync::Arc;
use tokio::net::UdpSocket;
use tokio::sync::oneshot;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsRequest {
    pub id: u16,
    pub domain: String,
    pub record_type: DnsRecordType,
}

pub fn parse_query(packet: &[u8]) -> Result<DnsRequest, ()> {
    if packet.len() < 12 {
        return Err(());
    }
    let id = u16::from_be_bytes([packet[0], packet[1]]);
    let flags = u16::from_be_bytes([packet[2], packet[3]]);
    if flags & 0x8000 != 0 {
        return Err(());
    } // QR must be 0
    let qdcount = u16::from_be_bytes([packet[4], packet[5]]);
    if qdcount != 1 {
        return Err(());
    }
    let mut pos = 12usize;
    let mut labels = Vec::new();
    loop {
        if pos >= packet.len() {
            return Err(());
        }
        let len = packet[pos] as usize;
        if len == 0 {
            pos += 1;
            break;
        }
        if len & 0xC0 != 0 {
            return Err(());
        } // no compression in query
        pos += 1;
        if pos + len > packet.len() {
            return Err(());
        }
        let label = std::str::from_utf8(&packet[pos..pos + len]).map_err(|_| ())?;
        labels.push(label.to_ascii_lowercase());
        pos += len;
        if labels.len() > 63 {
            return Err(());
        }
    }
    if pos + 4 > packet.len() {
        return Err(());
    }
    let qtype = u16::from_be_bytes([packet[pos], packet[pos + 1]]);
    let qclass = u16::from_be_bytes([packet[pos + 2], packet[pos + 3]]);
    if qclass != 1 {
        return Err(());
    }
    let record_type = match qtype {
        1 => DnsRecordType::A,
        28 => DnsRecordType::AAAA,
        other => DnsRecordType::Other(other),
    };
    let domain = labels.join(".");
    if domain.is_empty() {
        return Err(());
    }
    Ok(DnsRequest {
        id,
        domain,
        record_type,
    })
}

pub fn build_response(
    req: &DnsRequest,
    outcome: Result<DnsOutcome, dns_privacy::DnsPrivacyError>,
) -> Vec<u8> {
    match outcome {
        Ok(DnsOutcome::Intercepted(res)) => build_answer(req, &res.addresses),
        Ok(DnsOutcome::NotIntercepted) => build_error(req, 5), // REFUSED
        Err(dns_privacy::DnsPrivacyError::InvalidQuery) => build_error(req, 1), // FORMERR
        Err(dns_privacy::DnsPrivacyError::UnsupportedQueryType) => build_error(req, 4), // NOTIMP
        Err(dns_privacy::DnsPrivacyError::NoEgressBinding)
        | Err(dns_privacy::DnsPrivacyError::EgressUnavailable)
        | Err(dns_privacy::DnsPrivacyError::ResolveFailed)
        | Err(dns_privacy::DnsPrivacyError::InvalidPolicy)
        | Err(dns_privacy::DnsPrivacyError::InvalidConfig { .. }) => build_error(req, 2), // SERVFAIL
    }
}

fn build_error(req: &DnsRequest, rcode: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(64);
    push_header(&mut out, req.id, rcode, 1, 0);
    push_question(&mut out, req);
    out
}

fn build_answer(req: &DnsRequest, addresses: &[IpAddr]) -> Vec<u8> {
    // only include matching family
    let filtered: Vec<IpAddr> = addresses
        .iter()
        .copied()
        .filter(|a| match req.record_type {
            DnsRecordType::A => matches!(a, IpAddr::V4(_)),
            DnsRecordType::AAAA => matches!(a, IpAddr::V6(_)),
            DnsRecordType::Other(_) => false,
        })
        .collect();
    if filtered.is_empty() {
        return build_error(req, 2);
    }
    let mut out = Vec::with_capacity(64);
    push_header(&mut out, req.id, 0, 1, filtered.len() as u16);
    push_question(&mut out, req);
    for addr in filtered {
        out.extend_from_slice(&0xC00Cu16.to_be_bytes()); // pointer to qname
        match addr {
            IpAddr::V4(v4) => {
                out.extend_from_slice(&1u16.to_be_bytes());
                out.extend_from_slice(&1u16.to_be_bytes());
                out.extend_from_slice(&60u32.to_be_bytes());
                out.extend_from_slice(&4u16.to_be_bytes());
                out.extend_from_slice(&v4.octets());
            }
            IpAddr::V6(v6) => {
                out.extend_from_slice(&28u16.to_be_bytes());
                out.extend_from_slice(&1u16.to_be_bytes());
                out.extend_from_slice(&60u32.to_be_bytes());
                out.extend_from_slice(&16u16.to_be_bytes());
                out.extend_from_slice(&v6.octets());
            }
        }
    }
    out
}

fn push_header(out: &mut Vec<u8>, id: u16, rcode: u8, qd: u16, an: u16) {
    out.extend_from_slice(&id.to_be_bytes());
    let flags: u16 = 0x8000 | (rcode as u16 & 0x000F); // QR=1, RD not set
    out.extend_from_slice(&flags.to_be_bytes());
    out.extend_from_slice(&qd.to_be_bytes());
    out.extend_from_slice(&an.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
}

fn push_question(out: &mut Vec<u8>, req: &DnsRequest) {
    for label in req.domain.split('.') {
        if label.is_empty() {
            continue;
        }
        out.push(label.len() as u8);
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
    let qtype = match req.record_type {
        DnsRecordType::A => 1u16,
        DnsRecordType::AAAA => 28u16,
        DnsRecordType::Other(v) => v,
    };
    out.extend_from_slice(&qtype.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
}

fn handle_packet(handler: &Arc<dyn crate::model::DnsQueryHandler>, packet: &[u8]) -> Vec<u8> {
    let req = match parse_query(packet) {
        Ok(r) => r,
        Err(_) => return build_formerr(packet),
    };
    let query = DnsQuery {
        domain: req.domain.clone(),
        record_type: req.record_type,
    };
    let outcome = handler.handle(&query);
    build_response(&req, outcome)
}

fn build_formerr(packet: &[u8]) -> Vec<u8> {
    let id = if packet.len() >= 2 {
        u16::from_be_bytes([packet[0], packet[1]])
    } else {
        0
    };
    let mut out = Vec::with_capacity(12);
    push_header(&mut out, id, 1, 0, 0);
    out
}

pub async fn serve_udp_bound(
    socket: UdpSocket,
    handler: Arc<dyn crate::model::DnsQueryHandler>,
    mut shutdown: oneshot::Receiver<()>,
) {
    let mut buf = vec![0u8; 4096];
    loop {
        tokio::select! {
            _ = &mut shutdown => break,
            recv = socket.recv_from(&mut buf) => {
                let Ok((n, peer)) = recv else { break; };
                let packet = buf[..n].to_vec();
                let id = if packet.len() >= 2 { u16::from_be_bytes([packet[0], packet[1]]) } else { 0 };
                let handler = handler.clone();
                let resp = tokio::task::spawn_blocking(move || handle_packet(&handler, &packet))
                    .await
                    .unwrap_or_else(|_| {
                        let mut out = Vec::with_capacity(12);
                        push_header(&mut out, id, 2, 0, 0); // SERVFAIL
                        out
                    });
                let _ = socket.send_to(&resp, peer).await;
            }
        }
    }
}
