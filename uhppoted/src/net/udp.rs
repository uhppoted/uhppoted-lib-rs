use std::io::ErrorKind::{ConnectionReset, Interrupted, TimedOut, WouldBlock};
use std::net::{SocketAddrV4, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use super::Config;
use super::Msg;
use super::Result;
use super::error::ErrorKind;
use super::net::dump;

const WRITE_TIMEOUT: Duration = Duration::from_millis(250);

pub fn broadcast(cfg: &Config, request: &Msg, timeout: Duration) -> Result<Vec<Msg>> {
    // ... validate
    if cfg.bind == cfg.broadcast {
        return Err(ErrorKind::InvalidAddress.into());
    }

    let deadline = Instant::now() + timeout;
    let remaining = || deadline.saturating_duration_since(Instant::now());

    // ... send-to-self
    //
    // If the bind port is 0, retries (up to 5 times) until the OS binds to a port that is not the
    // destination port. The interim sockets are retained to prevent the OS from reusing the invalid
    // port, which it will happily do if the socket is closed immediately.
    //
    // It should really match on both address and port but multiple network cards, etc make it complicated
    // and fragile.
    let mut sockets = Vec::<UdpSocket>::new();

    let socket = loop {
        let sock = UdpSocket::bind(cfg.bind)?;

        if sock.local_addr()?.port() != cfg.broadcast.port() {
            break sock;
        }

        sockets.push(sock);

        if cfg.bind.port() != 0 {
            return Err(ErrorKind::BindToReservedPort.into());
        }

        if sockets.len() >= 5 {
            return Err(ErrorKind::BoundToReservedPort.into());
        }
    };

    socket.set_write_timeout(Some(WRITE_TIMEOUT))?;
    socket.set_broadcast(true)?;
    socket.send_to(request, cfg.broadcast)?;

    dump("UDP", &format!("sent {} bytes to {}", 64, cfg.broadcast), request);

    let mut replies = Vec::<Msg>::new();
    let mut buffer = [0u8; 1024];

    loop {
        let _remaining = remaining();
        if _remaining.is_zero() {
            break;
        }

        socket.set_read_timeout(Some(_remaining))?;

        match socket.recv_from(&mut buffer) {
            Ok((64, from)) => {
                let packet: Msg = buffer[..64].try_into().unwrap();

                dump("UDP", &format!("received {} bytes from {}", 64, from), &packet);

                replies.push(packet);
            }

            Ok((_, _)) => continue,

            Err(e) => match e.kind() {
                WouldBlock => continue,
                TimedOut => continue,
                Interrupted => continue,
                ConnectionReset => continue, //Windows apparently fails with ConnectionReset after an ICMP port-unreachable from an earlier send
                _ => return Err(e.into()),
            },
        }
    }

    Ok(replies)
}

pub fn broadcast_to(cfg: &Config, request: &Msg, timeout: Duration) -> Result<Msg> {
    // ... validate
    if cfg.bind == cfg.broadcast {
        return Err(ErrorKind::InvalidAddress.into());
    }

    let deadline = Instant::now() + timeout;
    let remaining = || deadline.saturating_duration_since(Instant::now());

    // ... send-to-self
    //
    // If the bind port is 0, retries (up to 5 times) until the OS binds to a port that is not the
    // destination port. The interim sockets are retained to prevent the OS from reusing the invalid
    // port, which it will happily do if the socket is closed immediately.
    //
    // It should really match on both address and port but multiple network cards, etc make it complicated
    // and fragile.
    let mut sockets = Vec::<UdpSocket>::new();

    let socket = loop {
        let sock = UdpSocket::bind(cfg.bind)?;

        if sock.local_addr()?.port() != cfg.broadcast.port() {
            break sock;
        }

        sockets.push(sock);

        if cfg.bind.port() != 0 {
            return Err(ErrorKind::BindToReservedPort.into());
        }

        if sockets.len() >= 5 {
            return Err(ErrorKind::BoundToReservedPort.into());
        }
    };

    socket.set_write_timeout(Some(WRITE_TIMEOUT))?;
    socket.set_broadcast(true)?;
    socket.send_to(request, cfg.broadcast)?;

    dump("UDP", &format!("sent {} bytes to {}", 64, cfg.broadcast), request);

    // ... set IPv4 doesn't return anything so fake it
    if request[1] == 0x96 {
        let mut reply = [0x00; 64];

        reply[..4].copy_from_slice(&request[..4]); // header
        reply[4..8].copy_from_slice(&request[4..8]); // controller
        reply[8] = 0x01; // ok

        return Ok(reply);
    }

    let mut buffer = [0u8; 1024];

    loop {
        let _remaining = remaining();
        if _remaining.is_zero() {
            return Err(ErrorKind::Timeout.into());
        }

        socket.set_read_timeout(Some(_remaining))?;

        match socket.recv_from(&mut buffer) {
            Ok((64, from)) => {
                let packet: Msg = buffer[..64].try_into().unwrap();

                dump("UDP", &format!("received {} bytes from {}", 64, from), &packet);

                return Ok(packet);
            }

            Ok((_, _)) => continue,

            Err(e) => match e.kind() {
                WouldBlock => continue,
                TimedOut => continue,
                Interrupted => continue,
                ConnectionReset => continue, // Windows: apparently fails with ConnectionReset after an ICMP port-unreachable from an earlier send
                _ => return Err(e.into()),
            },
        }
    }
}

pub fn send_to(cfg: &Config, dest: SocketAddrV4, request: &Msg, timeout: Duration) -> Result<Msg> {
    // ... validate
    if cfg.bind == dest {
        return Err(ErrorKind::InvalidAddress.into());
    }

    let deadline = Instant::now() + timeout;
    let remaining = || deadline.saturating_duration_since(Instant::now());

    // ... send-to-self
    //
    // If the bind port is 0, retries (up to 5 times) until the OS binds to a port that is not the
    // destination port. The interim sockets are retained to prevent the OS from reusing the invalid
    // port, which it will happily do if the socket is closed immediately.
    //
    // It should really match on both address and port but multiple network cards, etc make it complicated
    // and fragile.
    let mut sockets = Vec::<UdpSocket>::new();

    let socket = loop {
        let sock = UdpSocket::bind(cfg.bind)?;

        if sock.local_addr()?.port() != dest.port() {
            break sock;
        }

        sockets.push(sock);

        if cfg.bind.port() != 0 {
            return Err(ErrorKind::BindToReservedPort.into());
        }

        if sockets.len() >= 5 {
            return Err(ErrorKind::BoundToReservedPort.into());
        }
    };

    socket.set_write_timeout(Some(WRITE_TIMEOUT))?;
    socket.connect(dest)?;
    socket.send(request)?;

    dump("UDP", &format!("sent {} bytes to {}", 64, dest), request);

    // ... set IPv4 doesn't return anything so fake it
    if request[1] == 0x96 {
        let mut reply = [0x00; 64];

        reply[..4].copy_from_slice(&request[..4]); // header
        reply[4..8].copy_from_slice(&request[4..8]); // controller
        reply[8] = 0x01; // ok

        return Ok(reply);
    }

    let mut buffer = [0u8; 1024];

    loop {
        let _remaining = remaining();
        if _remaining.is_zero() {
            return Err(ErrorKind::Timeout.into());
        }

        socket.set_read_timeout(Some(_remaining))?;

        match socket.recv_from(&mut buffer) {
            Ok((64, from)) => {
                let packet: Msg = buffer[..64].try_into().unwrap();

                dump("UDP", &format!("received {} bytes from {}", 64, from), &packet);

                return Ok(packet);
            }

            Ok(_) => continue,

            Err(e) => match e.kind() {
                WouldBlock | TimedOut | Interrupted => continue,
                ConnectionReset => continue, // Windows: apparently fails with ConnectionReset after an ICMP port-unreachable from an earlier send
                _ => return Err(e.into()),
            },
        }
    }
}

/// A UDP listener that can be stopped (apparently this is a luxury).
///
/// <sigh> Rust - fearless concurrency, provided you never want a thread to stop.
/// Happily ensures you can't misuse a socket, mostly by ensuring you can't do a damn
/// thing with it while it's blocked. So here we are in 2026, waking up 10 times a second to
/// ask "are we there yet?" like it's 1985. Memory safe, sanity not included.
pub fn listen<F>(cfg: &Config, handler: F, stop: Arc<AtomicBool>) -> Result<()>
where
    F: Fn(Msg),
{
    let socket = UdpSocket::bind(cfg.listen)?;
    let mut buffer = [0u8; 1024];

    socket.set_read_timeout(Some(Duration::from_millis(100)))?;

    while !stop.load(Ordering::Relaxed) {
        match socket.recv_from(&mut buffer) {
            Ok((64, from)) => {
                let packet: Msg = buffer[..64].try_into().unwrap();

                dump("UDP", &format!("received {} bytes from {}", 64, from), &packet);

                handler(packet);
            }

            Ok(_) => continue,

            Err(e) if cfg!(windows) && e.raw_os_error() == Some(10040) => continue, // Windows: recv_from returns an error on overflow

            Err(e) => match e.kind() {
                WouldBlock | TimedOut | Interrupted => continue,
                _ => return Err(e.into()),
            },
        }
    }

    Ok(())
}
