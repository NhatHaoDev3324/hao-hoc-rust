use std::{env, sync::LazyLock};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Env {
    pub app_name: String,
    pub app_host: String,
    pub app_port: u16,
}

pub static ENV: LazyLock<Env> = LazyLock::new(|| Env {
    app_name: get_env("APP_NAME", "Rust Backend"),
    app_host: get_env("APP_HOST", "127.0.0.1"),
    app_port: get_env("APP_PORT", "3000"),
});

fn get_env<T>(key: &str, default: &str) -> T
where
    T: std::str::FromStr,
{
    env::var(key)
        .unwrap_or_else(|_| default.to_string())
        .parse::<T>()
        .unwrap_or_else(|_| panic!("Invalid ENV: {}", key))
}
