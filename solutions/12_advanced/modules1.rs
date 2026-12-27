//! # modules1 — Visibility, paths & re-exports
//!
//! Reference solution.

mod core {
    pub struct Config {
        host: String,
        port: u16,
    }

    impl Config {
        pub fn new(host: &str, port: u16) -> Self {
            Self {
                host: host.to_string(),
                port,
            }
        }

        pub fn endpoint(&self) -> String {
            format!("{}:{}", self.host, self.port)
        }
    }

    mod net {
        use super::Config;

        pub(super) fn default_port() -> u16 {
            8080
        }

        pub fn local_config(host: &str) -> Config {
            Config::new(host, default_port())
        }
    }

    pub fn make_default(host: &str) -> Config {
        net::local_config(host)
    }

    pub fn port_number() -> u16 {
        net::default_port()
    }
}

pub mod api {
    pub use super::core::{Config, make_default, port_number};
}

#[cfg(test)]
mod tests {
    use super::api::{Config, make_default, port_number};

    #[test]
    fn public_api_works() {
        let cfg: Config = make_default("localhost");
        assert_eq!(cfg.endpoint(), "localhost:8080");
        assert_eq!(port_number(), 8080);
    }

    #[test]
    fn direct_constructor_works() {
        let cfg = Config::new("127.0.0.1", 9000);
        assert_eq!(cfg.endpoint(), "127.0.0.1:9000");
    }
}
