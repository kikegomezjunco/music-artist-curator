use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub struct RateLimiter {
    limits: Mutex<HashMap<String, RateLimit>>,
}

struct RateLimit {
    max_requests: u32,
    window_duration: Duration,
    requests: Vec<Instant>,
}

impl RateLimiter {
    pub fn new() -> Self {
        let mut limits = HashMap::new();

        // Configure rate limits per API
        limits.insert("unsplash".to_string(), RateLimit {
            max_requests: 50, // 50/hr for demo, 5000/hr for prod
            window_duration: Duration::from_secs(3600),
            requests: Vec::new(),
        });

        limits.insert("pexels".to_string(), RateLimit {
            max_requests: 200,
            window_duration: Duration::from_secs(3600),
            requests: Vec::new(),
        });

        limits.insert("flickr".to_string(), RateLimit {
            max_requests: 3600,
            window_duration: Duration::from_secs(3600),
            requests: Vec::new(),
        });

        limits.insert("wikimedia".to_string(), RateLimit {
            max_requests: 200,  // Reduced for searches
            window_duration: Duration::from_secs(60),
            requests: Vec::new(),
        });

        // Wikimedia downloads - more strict (1 per 2 seconds)
        limits.insert("wikimedia_download".to_string(), RateLimit {
            max_requests: 30,
            window_duration: Duration::from_secs(60),
            requests: Vec::new(),
        });

        // MusicBrainz has a strict rate limit of 1 request/sec
        limits.insert("musicbrainz".to_string(), RateLimit {
            max_requests: 50,
            window_duration: Duration::from_secs(60),
            requests: Vec::new(),
        });

        // Google Custom Search: 100 queries/day free tier
        limits.insert("google".to_string(), RateLimit {
            max_requests: 100,
            window_duration: Duration::from_secs(86400), // 24 hours
            requests: Vec::new(),
        });

        // Fanart.tv: generous rate limit
        limits.insert("fanart_tv".to_string(), RateLimit {
            max_requests: 100,
            window_duration: Duration::from_secs(60),
            requests: Vec::new(),
        });

        // TheAudioDB: 1 request per second (free tier)
        limits.insert("theaudiodb".to_string(), RateLimit {
            max_requests: 60,
            window_duration: Duration::from_secs(60),
            requests: Vec::new(),
        });

        // Muzooka: Generous rate limit
        limits.insert("muzooka".to_string(), RateLimit {
            max_requests: 100,
            window_duration: Duration::from_secs(60),
            requests: Vec::new(),
        });

        // Discogs: 60 requests per minute for authenticated users
        limits.insert("discogs".to_string(), RateLimit {
            max_requests: 60,
            window_duration: Duration::from_secs(60),
            requests: Vec::new(),
        });

        Self {
            limits: Mutex::new(limits),
        }
    }

    /// Check if a request can be made for the given API
    pub fn can_request(&self, api: &str) -> bool {
        let mut limits = self.limits.lock().unwrap();

        if let Some(limit) = limits.get_mut(api) {
            let now = Instant::now();
            let window_start = now - limit.window_duration;

            // Remove old requests outside the window
            limit.requests.retain(|&time| time > window_start);

            limit.requests.len() < limit.max_requests as usize
        } else {
            true // Unknown API, allow
        }
    }

    /// Record a request for the given API
    pub fn record_request(&self, api: &str) {
        let mut limits = self.limits.lock().unwrap();

        if let Some(limit) = limits.get_mut(api) {
            limit.requests.push(Instant::now());
        }
    }

    /// Get remaining requests for the given API
    pub fn remaining_requests(&self, api: &str) -> u32 {
        let mut limits = self.limits.lock().unwrap();

        if let Some(limit) = limits.get_mut(api) {
            let now = Instant::now();
            let window_start = now - limit.window_duration;

            // Remove old requests outside the window
            limit.requests.retain(|&time| time > window_start);

            (limit.max_requests as usize - limit.requests.len()) as u32
        } else {
            u32::MAX
        }
    }

    /// Get time until the next request can be made (if rate limited)
    pub fn time_until_available(&self, api: &str) -> Option<Duration> {
        let mut limits = self.limits.lock().unwrap();

        if let Some(limit) = limits.get_mut(api) {
            let now = Instant::now();
            let window_start = now - limit.window_duration;

            // Remove old requests outside the window
            limit.requests.retain(|&time| time > window_start);

            if limit.requests.len() >= limit.max_requests as usize {
                // Find the oldest request and calculate when it will expire
                if let Some(&oldest) = limit.requests.first() {
                    let expiry = oldest + limit.window_duration;
                    if expiry > now {
                        return Some(expiry - now);
                    }
                }
            }
        }

        None
    }

    /// Update rate limit for an API (e.g., when switching from demo to production)
    pub fn update_limit(&self, api: &str, max_requests: u32) {
        let mut limits = self.limits.lock().unwrap();

        if let Some(limit) = limits.get_mut(api) {
            limit.max_requests = max_requests;
        }
    }

    /// Get status of all rate limits
    pub fn get_status(&self) -> HashMap<String, (u32, u32)> {
        let mut limits = self.limits.lock().unwrap();
        let now = Instant::now();
        let mut status = HashMap::new();

        for (api, limit) in limits.iter_mut() {
            let window_start = now - limit.window_duration;
            limit.requests.retain(|&time| time > window_start);

            let remaining = (limit.max_requests as usize - limit.requests.len()) as u32;
            status.insert(api.clone(), (remaining, limit.max_requests));
        }

        status
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}
