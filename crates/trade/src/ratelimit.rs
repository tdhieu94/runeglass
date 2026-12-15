//! Bộ giới hạn tốc độ đọc header của GGG:
//! `X-Rate-Limit-Policy`, `X-Rate-Limit-Rules`, `X-Rate-Limit-{rule}` (max:period:penalty)
//! và `X-Rate-Limit-{rule}-State` (hits:period:đang_phạt), cùng `Retry-After`.
//! Nguyên tắc: thà chờ lâu hơn còn hơn vượt giới hạn.

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleWindow {
    pub max_hits: u32,
    pub period: Duration,
    pub penalty: Duration,
}

impl RuleWindow {
    /// Đọc chuỗi kiểu `5:10:60,15:60:300`.
    pub fn parse_list(s: &str) -> Vec<RuleWindow> {
        s.split(',')
            .filter_map(|part| {
                let mut it = part.trim().split(':').map(|n| n.parse::<u64>().ok());
                Some(RuleWindow {
                    max_hits: it.next()?? as u32,
                    period: Duration::from_secs(it.next()??),
                    penalty: Duration::from_secs(it.next()??),
                })
            })
            .collect()
    }
}

#[derive(Debug, Default)]
struct Policy {
    windows: Vec<RuleWindow>,
    sent: VecDeque<Instant>,
    blocked_until: Option<Instant>,
}

/// Một limiter cho mọi request trade (search, fetch, exchange có policy riêng).
#[derive(Debug, Default)]
pub struct RateLimiter {
    policies: HashMap<String, Policy>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Thời gian cần chờ trước khi gửi request thuộc `policy`. `None` = gửi ngay.
    pub fn wait_time(&self, policy: &str, now: Instant) -> Option<Duration> {
        let p = self.policies.get(policy)?;
        let mut wait = Duration::ZERO;
        if let Some(until) = p.blocked_until {
            if until > now {
                wait = wait.max(until - now);
            }
        }
        for w in &p.windows {
            let in_window: Vec<&Instant> = p
                .sent
                .iter()
                .filter(|t| now.duration_since(**t) < w.period)
                .collect();
            if in_window.len() as u32 >= w.max_hits {
                if let Some(oldest) = in_window.first() {
                    wait = wait.max(w.period - now.duration_since(**oldest));
                }
            }
        }
        (wait > Duration::ZERO).then_some(wait)
    }

    pub fn record_sent(&mut self, policy: &str, now: Instant) {
        let p = self.policies.entry(policy.to_string()).or_default();
        p.sent.push_back(now);
        let longest = p
            .windows
            .iter()
            .map(|w| w.period)
            .max()
            .unwrap_or(Duration::from_secs(600));
        while p
            .sent
            .front()
            .is_some_and(|t| now.duration_since(*t) > longest)
        {
            p.sent.pop_front();
        }
    }

    /// Cập nhật từ header phản hồi. `get` trả về giá trị header theo tên (không phân biệt hoa thường).
    pub fn update_from_headers<'a>(&mut self, now: Instant, get: impl Fn(&str) -> Option<&'a str>) {
        let Some(policy) = get("x-rate-limit-policy") else {
            return;
        };
        let p = self.policies.entry(policy.to_string()).or_default();
        let mut windows = Vec::new();
        let mut block = Duration::ZERO;
        if let Some(rules) = get("x-rate-limit-rules") {
            for rule in rules.split(',').map(str::trim).map(str::to_ascii_lowercase) {
                let limits = get(&format!("x-rate-limit-{rule}"))
                    .map(RuleWindow::parse_list)
                    .unwrap_or_default();
                let states = get(&format!("x-rate-limit-{rule}-state"))
                    .map(RuleWindow::parse_list)
                    .unwrap_or_default();
                for (limit, state) in limits.iter().zip(states.iter()) {
                    // Ở state, trường thứ ba là số giây đang bị phạt.
                    block = block.max(state.penalty);
                    // Server thấy nhiều hit hơn ta đếm (ví dụ app khác cùng IP): coi như đã đầy.
                    if state.max_hits >= limit.max_hits {
                        block = block.max(limit.period);
                    }
                }
                windows.extend(limits);
            }
        }
        if let Some(secs) = get("retry-after").and_then(|v| v.trim().parse::<u64>().ok()) {
            block = block.max(Duration::from_secs(secs));
        }
        p.windows = windows;
        if block > Duration::ZERO {
            p.blocked_until = Some(now + block);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(
        pairs: &'static [(&'static str, &'static str)],
    ) -> impl Fn(&str) -> Option<&'static str> {
        move |k: &str| {
            pairs
                .iter()
                .find(|(n, _)| n.eq_ignore_ascii_case(k))
                .map(|(_, v)| *v)
        }
    }

    #[test]
    fn parses_rule_list() {
        let r = RuleWindow::parse_list("5:10:60,15:60:300");
        assert_eq!(r.len(), 2);
        assert_eq!(r[1].max_hits, 15);
        assert_eq!(r[1].penalty, Duration::from_secs(300));
    }

    #[test]
    fn waits_when_window_full() {
        let mut rl = RateLimiter::new();
        let t0 = Instant::now();
        rl.update_from_headers(
            t0,
            headers(&[
                ("X-Rate-Limit-Policy", "trade-search-request-limit"),
                ("X-Rate-Limit-Rules", "Ip"),
                ("X-Rate-Limit-Ip", "2:10:60"),
                ("X-Rate-Limit-Ip-State", "1:10:0"),
            ]),
        );
        assert_eq!(rl.wait_time("trade-search-request-limit", t0), None);
        rl.record_sent("trade-search-request-limit", t0);
        rl.record_sent("trade-search-request-limit", t0);
        let wait = rl.wait_time("trade-search-request-limit", t0).unwrap();
        assert_eq!(wait, Duration::from_secs(10));
    }

    #[test]
    fn honours_penalty_and_retry_after() {
        let mut rl = RateLimiter::new();
        let t0 = Instant::now();
        rl.update_from_headers(
            t0,
            headers(&[
                ("X-Rate-Limit-Policy", "trade-fetch-request-limit"),
                ("X-Rate-Limit-Rules", "Ip"),
                ("X-Rate-Limit-Ip", "12:4:60"),
                ("X-Rate-Limit-Ip-State", "13:4:60"),
                ("Retry-After", "60"),
            ]),
        );
        assert_eq!(
            rl.wait_time("trade-fetch-request-limit", t0),
            Some(Duration::from_secs(60))
        );
    }
}
