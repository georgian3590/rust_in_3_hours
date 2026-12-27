//! # modules1 — Visibility, paths & re-exports
//!
//! This file does NOT compile yet because of module visibility and path errors.
//! Fix ONLY the `pub` modifiers, `use`/`pub use` re-exports, and internal paths
//! so the tests compile and pass — do NOT modify the `tests` module!

mod core {
    pub struct Config {
        host: String,
        port: u16,
    }

    impl Config {
        fn new(host: &str, port: u16) -> Self {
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
        fn default_port() -> u16 {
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

// Re-export `Config` and `make_default` at the crate root? The tests call
// `crate::api::Config` and `crate::api::make_default` and `crate::api::port_number`.
mod api {
    use core::Config;
    use core::make_default;
    use core::port_number;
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
