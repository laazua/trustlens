use crate::egress::EgressConnector;
use crate::model::TargetAddr;
use domain_egress_policy::{DomainEgressPolicy, DomainPolicyResolver};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

pub async fn handle_connection<C: EgressConnector + 'static>(
    mut stream: TcpStream,
    connectors: Arc<HashMap<String, Arc<C>>>,
    policy: DomainEgressPolicy,
    allowlist: Option<domain_egress_policy::TargetAllowlist>,
    failover: Option<crate::model::FailoverConfig>,
    health_view: Option<Arc<dyn crate::model::HealthView>>,
    candidate_selector: Option<Arc<dyn crate::model::CandidateSelector>>,
    geo_filter: Option<crate::model::GeoFilterConfig>,
    audit: Arc<dyn crate::audit::AuditSink>,
) -> Result<(), ()> {
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 4096];
    let header_end;
    loop {
        let n = stream.read(&mut tmp).await.map_err(|_| ())?;
        if n == 0 {
            return Err(());
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = find_header_end(&buf) {
            header_end = pos;
            break;
        }
        if buf.len() > 64 * 1024 {
            let _ = stream
                .write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n")
                .await;
            return Err(());
        }
    }

    let head = String::from_utf8_lossy(&buf[..header_end]).to_string();
    let mut lines = head.lines();
    let req_line = lines.next().unwrap_or("");
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let uri = parts.next().unwrap_or("");
    let version = parts.next().unwrap_or("HTTP/1.1");

    if method.eq_ignore_ascii_case("CONNECT") {
        return handle_connect(
            stream,
            uri,
            connectors,
            policy,
            allowlist,
            failover,
            health_view,
            candidate_selector,
            geo_filter,
            audit,
        )
        .await;
    }
    handle_http(
        stream,
        buf,
        header_end,
        method,
        uri,
        version,
        &head,
        connectors,
        policy,
        allowlist,
        failover,
        health_view,
        candidate_selector,
        geo_filter,
        audit,
    )
    .await
}

async fn handle_connect<C: EgressConnector + 'static>(
    mut client: TcpStream,
    uri: &str,
    connectors: Arc<HashMap<String, Arc<C>>>,
    policy: DomainEgressPolicy,
    allowlist: Option<domain_egress_policy::TargetAllowlist>,
    failover: Option<crate::model::FailoverConfig>,
    health_view: Option<Arc<dyn crate::model::HealthView>>,
    candidate_selector: Option<Arc<dyn crate::model::CandidateSelector>>,
    geo_filter: Option<crate::model::GeoFilterConfig>,
    audit: Arc<dyn crate::audit::AuditSink>,
) -> Result<(), ()> {
    let target = match TargetAddr::from_host_port(uri) {
        Ok(t) => t,
        Err(_) => {
            let _ = client
                .write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n")
                .await;
            return Err(());
        }
    };

    if let Some((status, msg)) = check_allowlist(&target.host, allowlist.as_ref()) {
        audit.record(crate::audit::EgressAuditRecord::new(
            target.host.clone(),
            crate::audit::AuditOutcome::Denied,
            msg.clone(),
            None,
        ));
        write_error(&mut client, status, &msg).await;
        return Err(());
    }

    let primary = match resolve_primary(&target.host, &policy) {
        Ok(v) => v,
        Err((status, msg)) => {
            audit.record(crate::audit::EgressAuditRecord::new(
                target.host.clone(),
                crate::audit::AuditOutcome::Denied,
                msg.clone(),
                None,
            ));
            write_error(&mut client, status, &msg).await;
            return Err(());
        }
    };

    let (egress_id, mut tunnel, failover_used) = match connect_with_failover(
        &primary,
        &target,
        &connectors,
        failover.as_ref(),
        health_view.as_deref(),
        candidate_selector.as_deref(),
        geo_filter.as_ref(),
    )
    .await
    {
        Ok(v) => v,
        Err(msg) => {
            audit.record(crate::audit::EgressAuditRecord::new(
                target.host.clone(),
                crate::audit::AuditOutcome::Failed,
                msg.clone(),
                Some(primary),
            ));
            write_error(&mut client, 502, &msg).await;
            return Err(());
        }
    };
    let reason = if failover_used {
        "forwarded via failover".to_string()
    } else {
        "forwarded".to_string()
    };
    audit.record(crate::audit::EgressAuditRecord::new(
        target.host.clone(),
        crate::audit::AuditOutcome::Allowed,
        reason,
        Some(egress_id),
    ));
    client
        .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
        .await
        .map_err(|_| ())?;
    let _ = tokio::io::copy_bidirectional(&mut client, &mut tunnel).await;
    Ok(())
}

async fn handle_http<C: EgressConnector + 'static>(
    mut client: TcpStream,
    buf: Vec<u8>,
    header_end: usize,
    method: &str,
    uri: &str,
    version: &str,
    head: &str,
    connectors: Arc<HashMap<String, Arc<C>>>,
    policy: DomainEgressPolicy,
    allowlist: Option<domain_egress_policy::TargetAllowlist>,
    failover: Option<crate::model::FailoverConfig>,
    health_view: Option<Arc<dyn crate::model::HealthView>>,
    candidate_selector: Option<Arc<dyn crate::model::CandidateSelector>>,
    geo_filter: Option<crate::model::GeoFilterConfig>,
    audit: Arc<dyn crate::audit::AuditSink>,
) -> Result<(), ()> {
    let (target, path) = match parse_absolute_uri(uri) {
        Some(v) => v,
        None => {
            let _ = client
                .write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n")
                .await;
            return Err(());
        }
    };

    if let Some((status, msg)) = check_allowlist(&target.host, allowlist.as_ref()) {
        audit.record(crate::audit::EgressAuditRecord::new(
            target.host.clone(),
            crate::audit::AuditOutcome::Denied,
            msg.clone(),
            None,
        ));
        write_error(&mut client, status, &msg).await;
        return Err(());
    }

    let primary = match resolve_primary(&target.host, &policy) {
        Ok(v) => v,
        Err((status, msg)) => {
            audit.record(crate::audit::EgressAuditRecord::new(
                target.host.clone(),
                crate::audit::AuditOutcome::Denied,
                msg.clone(),
                None,
            ));
            write_error(&mut client, status, &msg).await;
            return Err(());
        }
    };

    let (egress_id, mut tunnel, failover_used) = match connect_with_failover(
        &primary,
        &target,
        &connectors,
        failover.as_ref(),
        health_view.as_deref(),
        candidate_selector.as_deref(),
        geo_filter.as_ref(),
    )
    .await
    {
        Ok(v) => v,
        Err(msg) => {
            audit.record(crate::audit::EgressAuditRecord::new(
                target.host.clone(),
                crate::audit::AuditOutcome::Failed,
                msg.clone(),
                Some(primary),
            ));
            write_error(&mut client, 502, &msg).await;
            return Err(());
        }
    };
    let reason = if failover_used {
        "forwarded via failover".to_string()
    } else {
        "forwarded".to_string()
    };
    audit.record(crate::audit::EgressAuditRecord::new(
        target.host.clone(),
        crate::audit::AuditOutcome::Allowed,
        reason,
        Some(egress_id),
    ));

    let mut new_head = format!(
        "{} {} {}\r\n",
        method,
        path,
        if version.is_empty() {
            "HTTP/1.1"
        } else {
            version
        }
    );
    let mut has_host = false;
    for line in head.lines().skip(1) {
        if line.is_empty() {
            continue;
        }
        let name = line.split(':').next().unwrap_or("").trim();
        if is_stripped_header(name) {
            continue;
        }
        if name.eq_ignore_ascii_case("host") {
            has_host = true;
        }
        new_head.push_str(line);
        new_head.push_str("\r\n");
    }
    if !has_host {
        new_head.push_str(&format!("Host: {}\r\n", target));
    }
    new_head.push_str("\r\n");

    let body_already = &buf[header_end..];
    tunnel
        .write_all(new_head.as_bytes())
        .await
        .map_err(|_| ())?;
    if !body_already.is_empty() {
        tunnel.write_all(body_already).await.map_err(|_| ())?;
    }
    let (mut cr, mut cw) = client.into_split();
    let (mut tr, mut tw) = tokio::io::split(tunnel);
    let c2t = async {
        let _ = tokio::io::copy(&mut cr, &mut tw).await;
        let _ = tw.shutdown().await;
    };
    let t2c = async {
        let _ = tokio::io::copy(&mut tr, &mut cw).await;
        let _ = cw.shutdown().await;
    };
    let _ = tokio::join!(c2t, t2c);
    Ok(())
}

fn check_allowlist(
    domain: &str,
    allowlist: Option<&domain_egress_policy::TargetAllowlist>,
) -> Option<(u16, String)> {
    let Some(allowlist) = allowlist else {
        return None;
    };
    match allowlist.check(domain) {
        Ok(d) if d.allowed => None,
        Ok(d) => Some((403, d.reason)),
        Err(domain_egress_policy::DomainResolutionError::InvalidDomain { .. }) => {
            Some((400, "invalid target domain".to_string()))
        }
        Err(domain_egress_policy::DomainResolutionError::InvalidPolicy { .. }) => {
            Some((403, "allowlist policy invalid".to_string()))
        }
        Err(_) => Some((403, "target not in allowlist".to_string())),
    }
}
fn resolve_primary(domain: &str, policy: &DomainEgressPolicy) -> Result<String, (u16, String)> {
    let resolution = policy.resolve(domain).map_err(|e| match e {
        domain_egress_policy::DomainResolutionError::InvalidDomain { .. } => {
            (400, "invalid target domain".to_string())
        }
        domain_egress_policy::DomainResolutionError::NoMatch { .. } => {
            (403, "egress policy denied: no matching rule".to_string())
        }
        domain_egress_policy::DomainResolutionError::InvalidPolicy { .. } => {
            (403, "egress policy denied: invalid policy".to_string())
        }
    })?;
    Ok(resolution.egress_binding_id)
}

fn apply_geo_filter(
    cfg: &crate::model::GeoFilterConfig,
    candidates: &[String],
) -> Result<Vec<String>, ()> {
    use egress_geo_policy::GeoSelector;
    let selector = egress_geo_policy::DefaultGeoSelector;
    let selection = selector.select(&cfg.nodes, &cfg.rule).map_err(|_| ())?;
    let allowed: std::collections::HashSet<&str> = selection
        .matched_node_ids
        .iter()
        .map(|s| s.as_str())
        .collect();
    let filtered: Vec<String> = candidates
        .iter()
        .filter(|id| allowed.contains(id.as_str()))
        .cloned()
        .collect();
    if filtered.is_empty() {
        return Err(());
    }
    Ok(filtered)
}

fn build_candidates(
    primary: &str,
    failover: Option<&crate::model::FailoverConfig>,
    health_view: Option<&dyn crate::model::HealthView>,
) -> Vec<String> {
    let mut ordered: Vec<String> = Vec::new();
    ordered.push(primary.to_string());
    if let Some(f) = failover {
        if let Some(extra) = f.candidates_by_primary.get(primary) {
            for id in extra {
                if !ordered.iter().any(|x| x == id) {
                    ordered.push(id.clone());
                }
            }
        }
    }
    let Some(hv) = health_view else {
        return ordered;
    };
    let mut healthy = Vec::new();
    let mut unknown = Vec::new();
    for id in ordered {
        match hv.health_status(&id) {
            crate::model::EgressHealthState::Healthy => healthy.push(id),
            crate::model::EgressHealthState::Unknown => unknown.push(id),
            crate::model::EgressHealthState::Unhealthy => {}
        }
    }
    let allow_unknown = failover.map(|f| f.try_unknown).unwrap_or(true);
    if !healthy.is_empty() {
        healthy.extend(unknown); // keep unknown as later fallback
        return healthy;
    }
    if allow_unknown { unknown } else { Vec::new() }
}

async fn connect_with_failover<C: EgressConnector + 'static>(
    primary: &str,
    target: &TargetAddr,
    connectors: &HashMap<String, Arc<C>>,
    failover: Option<&crate::model::FailoverConfig>,
    health_view: Option<&dyn crate::model::HealthView>,
    candidate_selector: Option<&dyn crate::model::CandidateSelector>,
    geo_filter: Option<&crate::model::GeoFilterConfig>,
) -> Result<(String, crate::egress::BoxedTunnel, bool), String> {
    let mut candidates = build_candidates(primary, failover, health_view);
    if let Some(gf) = geo_filter {
        candidates =
            apply_geo_filter(gf, &candidates).map_err(|_| "no available egress".to_string())?;
    }
    if let Some(sel) = candidate_selector {
        candidates = sel.select(primary, &candidates);
    }
    if candidates.is_empty() {
        return Err("no available egress".to_string());
    }
    let mut last_err = "no available egress".to_string();
    for id in candidates {
        let Some(connector) = connectors.get(&id).cloned() else {
            last_err = "egress unavailable".to_string();
            continue;
        };
        match connector.connect(target).await {
            Ok(tunnel) => return Ok((id.clone(), tunnel, id != primary)),
            Err(_) => {
                last_err = "egress connect failed".to_string();
                continue;
            }
        }
    }
    Err(last_err)
}

async fn write_error(client: &mut TcpStream, status: u16, msg: &str) {
    let reason = match status {
        400 => "Bad Request",
        403 => "Forbidden",
        502 => "Bad Gateway",
        _ => "Error",
    };
    let resp = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        msg.len(),
        msg
    );
    let _ = client.write_all(resp.as_bytes()).await;
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n").map(|p| p + 4)
}

fn is_stripped_header(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "x-forwarded-for"
            | "x-real-ip"
            | "forwarded"
            | "via"
            | "client-ip"
            | "true-client-ip"
            | "x-forwarded-host"
            | "x-forwarded-proto"
            | "x-forwarded-port"
            | "proxy-authorization"
            | "proxy-connection"
    )
}

fn parse_absolute_uri(uri: &str) -> Option<(TargetAddr, String)> {
    let without_scheme = uri
        .strip_prefix("http://")
        .or_else(|| uri.strip_prefix("https://"))?;
    let (hostport, path) = match without_scheme.find('/') {
        Some(i) => (&without_scheme[..i], &without_scheme[i..]),
        None => (without_scheme, "/"),
    };
    let port_default = if uri.starts_with("https://") { 443 } else { 80 };
    let target = if hostport.contains(':') {
        TargetAddr::from_host_port(hostport).ok()?
    } else {
        TargetAddr::new(hostport, port_default)
    };
    Some((target, path.to_string()))
}
