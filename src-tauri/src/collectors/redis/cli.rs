use crate::ssh::quote_arg;

/// Builds `redis-cli` command strings for execution on the remote host via SSH.
#[derive(Debug, Clone)]
pub struct RedisCliArgs {
    subcommand: String,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub socket: Option<String>,
    pub username: Option<String>,
    pub docker_container: Option<String>,
    pub tls: bool,
}

impl RedisCliArgs {
    pub fn new(subcommand: impl Into<String>) -> Self {
        Self {
            subcommand: subcommand.into(),
            host: None,
            port: None,
            socket: None,
            username: None,
            docker_container: None,
            tls: false,
        }
    }
}

pub fn build_redis_cli_invocation(
    redis_cli: &str,
    args: &RedisCliArgs,
    password: Option<&str>,
) -> String {
    let mut cli = redis_cli.to_string();
    if args.tls {
        cli.push_str(" --tls");
    }
    if let Some(sock) = &args.socket {
        cli.push_str(" -s ");
        cli.push_str(&quote_arg(sock));
    } else {
        let host = args.host.as_deref().unwrap_or("127.0.0.1");
        cli.push_str(" -h ");
        cli.push_str(&quote_arg(host));
        if let Some(port) = args.port {
            cli.push_str(&format!(" -p {port}"));
        }
    }
    if let Some(user) = &args.username {
        cli.push_str(" --user ");
        cli.push_str(&quote_arg(user));
    }
    cli.push(' ');
    cli.push_str(&args.subcommand);

    let cmd = if let Some(container) = &args.docker_container {
        let mut exec = "docker exec".to_string();
        if let Some(pw) = password {
            exec.push_str(" -e REDISCLI_AUTH=");
            exec.push_str(&quote_arg(pw));
        }
        format!("{exec} -- {} {cli}", quote_arg(container))
    } else if let Some(pw) = password {
        format!("REDISCLI_AUTH={} {cli}", quote_arg(pw))
    } else {
        cli
    };

    format!("timeout 5 {cmd} </dev/null")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_command_without_auth() {
        let cmd = build_redis_cli_invocation(
            "redis-cli",
            &RedisCliArgs::new("INFO all"),
            None,
        );
        assert!(cmd.contains("timeout 5 redis-cli -h '127.0.0.1' INFO all </dev/null"));
        assert!(!cmd.contains("REDISCLI_AUTH"));
        assert!(!cmd.contains("AUTH"));
    }

    #[test]
    fn builds_command_with_auth_env() {
        let mut args = RedisCliArgs::new("PING");
        args.port = Some(6380);
        args.username = Some("app".into());
        let cmd = build_redis_cli_invocation("redis-cli", &args, Some("s3cret"));
        assert!(cmd.contains("REDISCLI_AUTH='s3cret'"));
        assert!(cmd.contains("-h '127.0.0.1'"));
        assert!(cmd.contains("-p 6380"));
        assert!(cmd.contains("</dev/null"));
        assert!(cmd.contains("--user 'app'"));
        assert!(cmd.contains("PING"));
    }

    #[test]
    fn builds_docker_exec_with_socket() {
        let mut args = RedisCliArgs::new("INFO all");
        args.docker_container = Some("redis".into());
        args.socket = Some("/data/redis.sock".into());
        let cmd = build_redis_cli_invocation("redis-cli", &args, Some("pw"));
        assert!(cmd.contains("docker exec -e REDISCLI_AUTH='pw' -- 'redis' redis-cli"));
        assert!(cmd.contains("-s '/data/redis.sock'"));
        assert!(cmd.contains("timeout 5 "));
    }
}
