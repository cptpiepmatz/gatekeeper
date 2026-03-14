use std::{
    io,
    net::{SocketAddr, TcpStream},
    time::Duration,
};

pub trait TcpListenerExt {
    /// accept(2) with timeout
    ///
    /// * `timeout`
    ///   Timeout for _accept_. If the value is `None`, wait connection indefinitely.
    fn accept_timeout(&self, timeout: Option<Duration>) -> io::Result<(TcpStream, SocketAddr)>;
}

#[cfg(unix)]
mod unix;

#[cfg(windows)]
mod windows;
