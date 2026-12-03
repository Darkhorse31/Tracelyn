pub(super) const KUBERNETES: &str = "kubernetes";

pub(super) struct Collector {
    pub id: &'static str,
    remote_interval_secs: Option<u64>,
}

impl Collector {
    const fn remote(id: &'static str, interval_secs: u64) -> Self {
        Self {
            id,
            remote_interval_secs: Some(interval_secs),
        }
    }

    const fn local(id: &'static str) -> Self {
        Self {
            id,
            remote_interval_secs: None,
        }
    }
}

// Keep the existing snapshot order, including the two workstation collectors.
pub(super) const COLLECTORS: &[Collector] = &[
    Collector::remote("mysql", 30),
    Collector::remote("postgres", 30),
    Collector::remote("mongo", 30),
    Collector::remote("rabbitmq", 30),
    Collector::remote("kafka", 60),
    Collector::remote("haproxy", 30),
    Collector::remote("nginx_upstreams", 60),
    Collector::remote("traefik", 30),
    Collector::remote("caddy", 30),
    Collector::remote("docker_infra", 30),
    Collector::remote(KUBERNETES, 60),
    Collector::remote("certificates", 3600),
    Collector::local("certificates_pc"),
    Collector::local("uptime"),
    Collector::remote("cron", 300),
    Collector::remote("capacity", 300),
    Collector::remote("ssh_security", 60),
    Collector::remote("ports", 60),
    Collector::remote("updates", 1800),
    Collector::remote("fail2ban", 60),
    Collector::remote("last_logins", 300),
];

pub(super) struct Policy {
    pub kubernetes_enabled: bool,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            kubernetes_enabled: true,
        }
    }
}

impl Policy {
    pub(super) fn is_disabled(&self, id: &str) -> bool {
        id == KUBERNETES && !self.kubernetes_enabled
    }

    pub(super) fn remote_interval_secs(&self, id: &str) -> Option<u64> {
        COLLECTORS
            .iter()
            .find(|collector| collector.id == id && !self.is_disabled(id))
            .and_then(|collector| collector.remote_interval_secs)
    }
}
