//! Select, bind and advertise one service across TCP interfaces.

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::Path;

use akuna_core::config::ServerConfig;
use anyhow::{Context, Result, ensure};
use axum::Router;
use futures_util::future::join_all;
use reqwest::Url;
use socket2::SockRef;
use tokio::net::{TcpListener, TcpSocket, lookup_host};
use tokio_util::sync::CancellationToken;

fn container() -> bool {
    Path::new("/.dockerenv").exists()
        || Path::new("/run/.containerenv").exists()
        || std::env::var_os("container").is_some()
        || ["/proc/1/cgroup", "/proc/self/cgroup"].iter().any(|path| {
            std::fs::read_to_string(path).is_ok_and(|text| {
                [
                    "docker",
                    "libpod",
                    "podman",
                    "containerd",
                    "kubepods",
                    "lxc",
                ]
                .iter()
                .any(|marker| text.contains(marker))
            })
        })
}

async fn resolve(config: &ServerConfig) -> Result<Vec<SocketAddr>> {
    let port = config.port;
    let Some(interfaces) = &config.interfaces else {
        let (v4, v6) = if container() {
            (Ipv4Addr::UNSPECIFIED, Ipv6Addr::UNSPECIFIED)
        } else {
            (Ipv4Addr::LOCALHOST, Ipv6Addr::LOCALHOST)
        };
        return Ok(vec![(v4, port).into(), (v6, port).into()]);
    };
    ensure!(!interfaces.is_empty(), "server.interfaces cannot be empty");
    let mut addresses = Vec::new();
    for interface in interfaces {
        let name = interface.trim();
        ensure!(!name.is_empty(), "empty server interface");
        let resolved = if name.eq_ignore_ascii_case("localhost") {
            vec![
                (Ipv4Addr::LOCALHOST, port).into(),
                (Ipv6Addr::LOCALHOST, port).into(),
            ]
        } else {
            lookup_host((name, port))
                .await
                .with_context(|| {
                    format!("cannot resolve server interface {name}")
                })?
                .collect()
        };
        ensure!(!resolved.is_empty(), "no addresses for {name}");
        for address in resolved {
            if !addresses.contains(&address) {
                addresses.push(address);
            }
        }
    }
    Ok(addresses)
}

fn bind(
    address: SocketAddr,
    automatic: bool,
) -> io::Result<Option<TcpListener>> {
    let socket = if address.is_ipv6() {
        TcpSocket::new_v6()
    } else {
        TcpSocket::new_v4()
    };
    let socket = match socket {
        Ok(socket) => socket,
        Err(error) if automatic && family_unavailable(&error) => {
            tracing::warn!(%address, %error, "address family unavailable");
            return Ok(None);
        }
        Err(error) => return Err(error),
    };
    if address.is_ipv6() {
        SockRef::from(&socket).set_only_v6(true)?;
    }
    #[cfg(unix)]
    socket.set_reuseaddr(true)?;
    if let Err(error) = socket.bind(address) {
        if automatic && error.kind() == io::ErrorKind::AddrNotAvailable {
            tracing::warn!(%address, %error, "default address unavailable");
            return Ok(None);
        }
        return Err(error);
    }
    socket.listen(1024).map(Some)
}

fn family_unavailable(error: &io::Error) -> bool {
    // std has no portable ErrorKind for EAFNOSUPPORT.
    error.kind() == io::ErrorKind::Unsupported
        || match error.raw_os_error() {
            Some(97) => cfg!(target_os = "linux"),
            Some(47) => cfg!(target_vendor = "apple"),
            Some(10047) => cfg!(windows),
            _ => false,
        }
}

pub(super) struct Listeners {
    pub sockets: Vec<TcpListener>,
    pub local: Option<SocketAddr>,
    pub advertised: String,
    pub allowed: Allowed,
}

#[derive(Clone)]
pub(super) struct Allowed {
    pub hosts: Vec<String>,
    pub origins: Vec<String>,
}

impl Listeners {
    pub async fn open(
        config: &ServerConfig,
        listen: Option<SocketAddr>,
        resource: Option<&str>,
    ) -> Result<Self> {
        let automatic = listen.is_none() && config.interfaces.is_none();
        let addresses = match listen {
            Some(address) => vec![address],
            None => resolve(config).await?,
        };
        let mut sockets = Vec::new();
        let mut hosts = Vec::new();
        let mut local = None;
        let mut port = listen.map_or(config.port, |a| a.port());
        for mut address in addresses {
            address.set_port(port);
            let Some(socket) = bind(address, automatic).with_context(|| {
                format!("could not bind service listener {address}")
            })?
            else {
                continue;
            };
            port = socket.local_addr()?.port();
            sockets.push(socket);
            let ip = match address.ip() {
                IpAddr::V4(ip) if ip.is_unspecified() => {
                    Ipv4Addr::LOCALHOST.into()
                }
                IpAddr::V6(ip) if ip.is_unspecified() => {
                    Ipv6Addr::LOCALHOST.into()
                }
                ip => ip,
            };
            if ip.is_loopback() {
                let addr = SocketAddr::new(ip, port);
                local.get_or_insert(addr);
                hosts.push(addr.to_string());
            }
        }
        ensure!(!sockets.is_empty(), "no available service listeners");
        if local.is_some() {
            hosts.push(format!("localhost:{port}"));
            if port == 80 {
                let implicit: Vec<_> = hosts
                    .iter()
                    .map(|h| h.trim_end_matches(":80").to_owned())
                    .collect();
                hosts.extend(implicit);
            }
        }
        let (advertised, allowed) = Allowed::resolve(
            config.host_address.as_deref(),
            resource,
            local,
            hosts,
        )?;
        Ok(Self {
            sockets,
            local,
            advertised,
            allowed,
        })
    }
}

impl Allowed {
    fn resolve(
        configured: Option<&str>,
        resource: Option<&str>,
        local: Option<SocketAddr>,
        mut hosts: Vec<String>,
    ) -> Result<(String, Self)> {
        let mut origins = if resource.is_some() {
            Vec::new()
        } else {
            hosts.iter().map(|host| format!("http://{host}")).collect()
        };
        let configured = configured.map(|s| s.strip_suffix('/').unwrap_or(s));
        if let (Some(origin), Some(resource)) = (configured, resource) {
            ensure!(
                origin == resource,
                "server.host_address must match shared resource"
            );
        }
        if resource.is_none() {
            ensure!(
                local.is_some(),
                "local mode needs a loopback or wildcard listener"
            );
        }
        let advertised = match resource.or(configured) {
            Some(origin) => {
                let url = Url::parse(origin)
                    .context("invalid server.host_address")?;
                ensure!(
                    matches!(url.scheme(), "http" | "https")
                        && url.origin().ascii_serialization() == origin
                        && url.port() != Some(0)
                        && !origin.contains('*')
                        && !matches!(url.host_str(), Some("0.0.0.0" | "[::]")),
                    "expected an exact HTTP(S) origin for server.host_address"
                );
                hosts.push(url.authority().to_owned());
                origins.push(origin.to_owned());
                origin.to_owned()
            }
            None => format!("http://{}", local.context("no local address")?),
        };
        Ok((advertised, Self { hosts, origins }))
    }
}

pub(super) async fn serve(
    sockets: Vec<TcpListener>,
    router: Router,
    shutdown: CancellationToken,
) -> Result<()> {
    let results = join_all(sockets.into_iter().map(|socket| {
        let service = router
            .clone()
            .into_make_service_with_connect_info::<SocketAddr>();
        let shutdown = shutdown.clone();
        async move {
            let result = axum::serve(socket, service)
                .with_graceful_shutdown(shutdown.clone().cancelled_owned())
                .await;
            shutdown.cancel();
            result
        }
    }))
    .await;
    for result in results {
        result.context("service listener failed")?;
    }
    Ok(())
}
