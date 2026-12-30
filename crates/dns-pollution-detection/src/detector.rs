use crate::model::{
    DnsPollutionCheck, DnsPollutionEvidence, DnsPollutionReport, DnsPollutionStatus,
};
use std::net::IpAddr;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn detect(evidence: &DnsPollutionEvidence) -> DnsPollutionReport {
    let mut checks = Vec::new();
    let mut recommendations = Vec::new();

    // response check
    let response_status = if evidence.response_received {
        DnsPollutionStatus::Clean
    } else {
        DnsPollutionStatus::Unknown
    };
    checks.push(DnsPollutionCheck {
        name: "response_received".to_string(),
        status: response_status,
        detail: if evidence.response_received {
            "已收到 DNS 响应".to_string()
        } else {
            "未收到有效 DNS 响应".to_string()
        },
    });
    if !evidence.response_received {
        recommendations.push("重试加密 DNS 查询并检查上游可用性".to_string());
        return finalize(DnsPollutionStatus::Unknown, checks, recommendations);
    }

    // observed validity
    let empty = evidence.observed_addresses.is_empty();
    let invalid = evidence
        .observed_addresses
        .iter()
        .any(|a| a.parse::<IpAddr>().is_err());
    let observed_status = if empty || invalid {
        DnsPollutionStatus::Polluted
    } else {
        DnsPollutionStatus::Clean
    };
    checks.push(DnsPollutionCheck {
        name: "observed_addresses_valid".to_string(),
        status: observed_status,
        detail: if empty {
            "解析结果为空".to_string()
        } else if invalid {
            "解析结果包含无效地址".to_string()
        } else {
            "解析结果格式有效".to_string()
        },
    });
    if empty || invalid {
        recommendations.push("阻断该解析结果并切换到可信加密 DNS 上游".to_string());
        return finalize(DnsPollutionStatus::Polluted, checks, recommendations);
    }

    // baseline comparison
    match &evidence.trusted_baseline_addresses {
        Some(baseline) if !baseline.is_empty() => {
            let baseline_valid = baseline.iter().all(|a| a.parse::<IpAddr>().is_ok());
            if !baseline_valid {
                checks.push(DnsPollutionCheck {
                    name: "baseline_comparison".to_string(),
                    status: DnsPollutionStatus::Unknown,
                    detail: "可信基线包含无效地址，无法确认".to_string(),
                });
                recommendations.push("修正可信基线后重新检测".to_string());
                return finalize(DnsPollutionStatus::Unknown, checks, recommendations);
            }
            let mut obs: Vec<String> = evidence
                .observed_addresses
                .iter()
                .map(|s| s.trim().to_string())
                .collect();
            let mut base: Vec<String> = baseline.iter().map(|s| s.trim().to_string()).collect();
            obs.sort();
            obs.dedup();
            base.sort();
            base.dedup();
            let matches = obs == base;
            checks.push(DnsPollutionCheck {
                name: "baseline_comparison".to_string(),
                status: if matches {
                    DnsPollutionStatus::Clean
                } else {
                    DnsPollutionStatus::Polluted
                },
                detail: if matches {
                    "解析结果与可信基线一致".to_string()
                } else {
                    "解析结果与可信基线不一致".to_string()
                },
            });
            if matches {
                return finalize(DnsPollutionStatus::Clean, checks, recommendations);
            }
            recommendations.push("使用可信加密 DNS 上游重新解析并阻断异常结果".to_string());
            return finalize(DnsPollutionStatus::Polluted, checks, recommendations);
        }
        _ => {
            checks.push(DnsPollutionCheck {
                name: "baseline_comparison".to_string(),
                status: DnsPollutionStatus::Unknown,
                detail: "缺少可信基线，无法确认是否污染".to_string(),
            });
            recommendations.push("提供可信基线后重新检测".to_string());
            return finalize(DnsPollutionStatus::Unknown, checks, recommendations);
        }
    }
}

fn finalize(
    status: DnsPollutionStatus,
    checks: Vec<DnsPollutionCheck>,
    mut recommendations: Vec<String>,
) -> DnsPollutionReport {
    // fail-closed guard: unknown must not be reported as clean
    let status = if status == DnsPollutionStatus::Clean
        && checks
            .iter()
            .any(|c| c.status == DnsPollutionStatus::Unknown)
    {
        DnsPollutionStatus::Unknown
    } else {
        status
    };
    if status == DnsPollutionStatus::Unknown && recommendations.is_empty() {
        recommendations.push("证据不足，请补充检测证据后重试".to_string());
    }
    DnsPollutionReport {
        status,
        checks,
        recommendations,
        checked_at_unix_ms: now_ms(),
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
