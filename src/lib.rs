#![doc = include_str!("../README.md")]

use std::{
    env::VarError,
    fmt::{Debug, Display},
    ops::Deref,
    str::FromStr,
    sync::OnceLock,
};

/// dotenvy crate export
pub use dotenvy;

#[macro_export]
macro_rules! lazy_env {
    (
        $vis:vis static ref $ENV:ident: $Type:ty = $value:expr;
        $($rest:tt)*
    ) => {
        $crate::lazy_env!(
            $vis static ref $ENV(::std::stringify!($ENV)): $Type = $value;
            $($rest)*
        );
    };
    (
        $vis:vis static ref $ENV:ident($env_name:expr): $Type:ty = $value:expr;
        $($rest:tt)*
    ) => {
        $vis static $ENV: $crate::LazyEnv<$Type> = $crate::LazyEnv::new(
            $env_name,
            || $value
        );
        $crate::lazy_env!($($rest)*);
    };
    () => {};
}

/// All of your static items are `LazyEnv<T>`, just de-referencing it.
pub struct LazyEnv<T> {
    name: &'static str,
    default_fn: fn() -> T,
    value: OnceLock<T>,
}

impl<T> LazyEnv<T>
where
    T: FromStr + Debug,
{
    pub const fn new(name: &'static str, default_fn: fn() -> T) -> Self {
        Self {
            name,
            default_fn,
            value: OnceLock::new(),
        }
    }

    fn load(this: &Self) -> T {
        let name = this.name;
        match dotenvy::var(name) {
            Ok(value_str) => match value_str.parse::<T>() {
                Ok(value) => {
                    log::info!("Loaded environment variable {name}={value:?}");
                    value
                }
                Err(_) => Self::using_default(
                    this,
                    log::Level::Error,
                    format_args!(
                        "Got environment variable `{name}` but failed to parse it, \
                        given string is {value_str:?}"
                    ),
                ),
            },
            Err(e) => {
                if is_not_found(&e) {
                    Self::using_default(
                        this,
                        log::Level::Info,
                        format_args!("Environment variable `{name}` is not provided"),
                    )
                } else {
                    Self::using_default(
                        this,
                        log::Level::Error,
                        format_args!("Unable to get environment variable `{name}`, error: {e}"),
                    )
                }
            }
        }
    }

    fn using_default(this: &Self, log_level: log::Level, msg: std::fmt::Arguments<'_>) -> T {
        let default_value = (this.default_fn)();
        log::log!(log_level, "{msg}. Using default value: {default_value:?}.");
        default_value
    }
}

fn is_not_found(error: &dotenvy::Error) -> bool {
    error.not_found() || matches!(error, dotenvy::Error::EnvVar(VarError::NotPresent))
}

impl<T> Deref for LazyEnv<T>
where
    T: FromStr + Debug,
{
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.value.get_or_init(|| Self::load(self))
    }
}

impl<T> Display for LazyEnv<T>
where
    T: FromStr + Debug + Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(self.deref(), f)
    }
}

impl<T> Debug for LazyEnv<T>
where
    T: FromStr + Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.deref().fmt(f)
    }
}
