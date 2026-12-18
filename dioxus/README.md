# Dioxus projects

See their [documentation](https://dioxuslabs.com/learn/). The idea is to write everything in one
typed language (Rust), develop it as a web app on a static site, but have the option to turn this
into an Android or desktop app, too.

## Conditional code

Guard for web-specific code:

```
#[cfg(feature = "web")]
```

Guard for desktop-specific code:

```
#[cfg(feature = "desktop")]
```

## Printf debugging

```
tracing::info!("debug, var is '{}'", var);
```

## Web build, install

This is handled via the `Makefile`, `make run` is debug build, `make install` is the release build.
