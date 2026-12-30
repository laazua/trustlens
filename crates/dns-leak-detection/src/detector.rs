use crate::model::{DnsLeakCheck, DnsLeakEvidence, DnsLeakReport, DnsLeakStatus};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn detect(evidence: &DnsLeakEvidence) -> DnsLeakReport {
    let mut checks = Vec::new();
    let mut recommendations = Vec::new();

    // protection enabled check
    let protection_status = if evidence.dns_protection_enabled {
        DnsLeakStatus::Pass
    } else {
        DnsLeakStatus::Unknown
    };
    checks.push(DnsLeakCheck {
        name: "dns_protection_enabled".to_string(),
        status: protection_status,
        detail: if evidence.dns_protection_enabled {
            "DNS 保护已启用".to_string()
        } else {
            "DNS 保护未启用，无法确认受保护路径".to_string()
        },
    });
    if !evidence.dns_protection_enabled {
        recommendations.push("启用 DNS 保护并通过网关接管受保护域名解析".to_string());
    }

    // bypass signal
    let bypass_status = match evidence.bypass_signal_observed {
        Some(true) => DnsLeakStatus::LeakDetected,
        Some(false) => DnsLeakStatus::Pass,
        None => DnsLeakStatus::Unknown,
    };
    checks.push(DnsLeakCheck {
        name: "bypass_signal".to_string(),
        status: bypass_status,
        detail: match evidence.bypass_signal_observed {
            Some(true) => "观测到绕过网关的 DNS 请求信号".to_string(),
            Some(false) => "未观测到绕过信号".to_string(),
            None => "无绕过信号证据，无法确认".to_string(),
        },
    });
    if evidence.bypass_signal_observed == Some(true) {
        recommendations.push("阻断系统直连 DNS，强制受保护域名走网关加密 DNS 路径".to_string());
    } else if evidence.bypass_signal_observed.is_none() {
        recommendations.push("补充绕过检测证据（如系统 DNS 路径自检）".to_string());
    }

    // handled by gateway
    let handled_status = match evidence.protected_query_handled_by_gateway {
        Some(true) => DnsLeakStatus::Pass,
        Some(false) => DnsLeakStatus::LeakDetected,
        None => DnsLeakStatus::Unknown,
    };
    checks.push(DnsLeakCheck {
        name: "protected_query_handled_by_gateway".to_string(),
        status: handled_status,
        detail: match evidence.protected_query_handled_by_gateway {
            Some(true) => "受保护查询由网关受控路径处理".to_string(),
            Some(false) => "受保护查询未由网关受控路径处理".to_string(),
            None => "缺少受保护查询路径证据，无法确认".to_string(),
        },
    });
    if evidence.protected_query_handled_by_gateway == Some(false) {
        recommendations.push("确保受保护域名 DNS 请求被网关接管并使用加密上游".to_string());
    } else if evidence.protected_query_handled_by_gateway.is_none() {
        recommendations.push("补充受保护查询是否经网关处理的证据".to_string());
    }

    let status = overall_status(&checks, evidence);
    // ensure unknown never becomes pass (fail-closed)
    let status = if status == DnsLeakStatus::Pass
        && checks.iter().any(|c| c.status == DnsLeakStatus::Unknown)
    {
        DnsLeakStatus::Unknown
    } else {
        status
    };
    if status == DnsLeakStatus::Unknown && recommendations.is_empty() {
        recommendations.push("证据不足，请补充检测证据后重试".to_string());
    }

    DnsLeakReport {
        status,
        checks,
        recommendations,
        checked_at_unix_ms: now_ms(),
    }
}

fn overall_status(checks: &[DnsLeakCheck], evidence: &DnsLeakEvidence) -> DnsLeakStatus {
    if !evidence.dns_protection_enabled {
        return DnsLeakStatus::Unknown;
    }
    if checks
        .iter()
        .any(|c| c.status == DnsLeakStatus::LeakDetected)
    {
        return DnsLeakStatus::LeakDetected;
    }
    let has_unknown = checks.iter().any(|c| c.status == DnsLeakStatus::Unknown);
    if has_unknown {
        return DnsLeakStatus::Unknown;
    }
    DnsLeakStatus::Pass
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
