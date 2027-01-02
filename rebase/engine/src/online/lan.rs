//! Games on the local network. Nothing here opens a socket until the player hosts a game or looks at the list.
//! The seeker asks by broadcast; the host answers only who asked from a local address, and never with more bytes than it got.
use super::{room::Budget, PLAYERS};
use std::{net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket}, time::{Duration, Instant}};

/// Where a host listens for the question: the first of these that is free, and all are asked. One port is not enough: on the computer this was written on Windows refuses 43255-47350 as a whole without naming a program (2027-01-02)
pub const PORTS: [u16; 4] = [27_110, 31_110, 38_110, 47_110];
const ASK: &[u8; 16] = b"ReDSF LAN ask 1\n";
const TELL: &[u8; 8] = b"ReDSF 1\n";
const AT_ONCE: usize = 32;

/// Home networks, this computer, and virtual networks (100.64.0.0/10)
pub fn local(a: IpAddr) -> bool {
    let IpAddr::V4(a) = a else { return false };
    let [x, y, ..] = a.octets();
    a.is_private() || a.is_loopback() || a.is_link_local() || x == 100 && y & 0xc0 == 64
}

fn answer(port: u16, players: u8, mark: u32) -> [u8; 16] {
    let mut b = [0; 16];
    b[..8].copy_from_slice(TELL);
    b[8..10].copy_from_slice(&port.to_le_bytes());
    (b[10], b[11]) = (players, PLAYERS as u8);
    b[12..].copy_from_slice(&mark.to_le_bytes());
    b
}
fn read(b: &[u8]) -> Option<(u16, u8, u8, u32)> {
    let b = <&[u8; 16]>::try_from(b).ok().filter(|b| b.starts_with(TELL))?;
    let port = u16::from_le_bytes([b[8], b[9]]);
    (port > 0 && (1..=b[11]).contains(&b[10])).then(|| (port, b[10], b[11], u32::from_le_bytes([b[12], b[13], b[14], b[15]])))
}

/// Tells two games apart, also when one computer answers from two addresses
fn mark() -> u32 {
    use std::hash::{BuildHasher, Hasher};
    std::hash::RandomState::new().build_hasher().finish() as u32
}

/// Of the host: answers who looks for games
pub struct Beacon { udp: UdpSocket, rate: Budget, mark: u32 }
impl Beacon {
    pub fn open(ports: &[u16]) -> Result<Self, String> {
        let all: Vec<SocketAddr> = ports.iter().map(|p| (Ipv4Addr::UNSPECIFIED, *p).into()).collect();
        let udp = UdpSocket::bind(&all[..]).map_err(|e| format!("Network: {e}"))?;
        udp.set_nonblocking(true).map_err(|e| format!("Network: {e}"))?;
        Ok(Self { udp, rate: Budget::new(40.), mark: mark() })
    }
    pub fn turn(&mut self, game: u16, players: u8) {
        let mut b = [0; 32];
        for _ in 0..AT_ONCE {
            // An error can belong to an answer sent before (Windows); the next call goes on
            let Ok((n, from)) = self.udp.recv_from(&mut b) else { break };
            if b[..n] == ASK[..] && local(from.ip()) && self.rate.take(Instant::now()) {
                let _ = self.udp.send_to(&answer(game, players, self.mark), from);
            }
        }
    }
}

/// A game that answered. `id` stays the same while the list around it changes
#[derive(Clone, Copy, Debug)]
pub struct Found { pub id: u32, pub at: SocketAddr, pub players: u8, pub most: u8, mark: u32, heard: Instant }

/// Of the one who looks for a game
pub struct Search { udp: UdpSocket, ports: Vec<u16>, asked: Option<Instant>, next: u32, pub games: Vec<Found> }
impl Search {
    pub fn open(ports: &[u16]) -> Result<Self, String> {
        let udp = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).map_err(|e| format!("Network: {e}"))?;
        udp.set_nonblocking(true).and_then(|_| udp.set_broadcast(true)).map_err(|e| format!("Network: {e}"))?;
        Ok(Self { udp, ports: ports.to_vec(), asked: None, next: 0, games: vec![] })
    }
    pub fn turn(&mut self) {
        let now = Instant::now();
        if self.asked.is_none_or(|t| now - t >= Duration::from_secs(1)) {
            self.asked = Some(now);
            for p in &self.ports { for a in [Ipv4Addr::BROADCAST, Ipv4Addr::LOCALHOST] { let _ = self.udp.send_to(ASK, (a, *p)); } }
        }
        let mut b = [0; 32];
        for _ in 0..AT_ONCE {
            let Ok((n, from)) = self.udp.recv_from(&mut b) else { break };
            let Some((port, players, most, mark)) = read(&b[..n]).filter(|_| local(from.ip())) else { continue };
            let at = SocketAddr::new(from.ip(), port);
            if let Some(g) = self.games.iter_mut().find(|g| g.mark == mark) {
                // not the address of this computer alone, when there is another
                if g.at.ip().is_loopback() { g.at = at; }
                (g.players, g.most, g.heard) = (players, most, now);
            } else if self.games.len() < 16 {
                self.games.push(Found { id: self.next, at, players, most, mark, heard: now });
                self.next += 1;
            }
        }
        self.games.retain(|g| now - g.heard < Duration::from_secs(4));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_local_addresses() {
        for a in ["192.168.1.4", "10.0.0.9", "172.16.3.1", "169.254.2.2", "127.0.0.1", "100.64.0.1"] { assert!(local(a.parse().unwrap()), "{a}"); }
        for a in ["8.8.8.8", "172.32.0.1", "100.128.0.1", "::1", "2001:db8::1"] { assert!(!local(a.parse().unwrap()), "{a}"); }
    }
    #[test]
    fn answers_are_small_and_checked() {
        let a = answer(5000, 2, 7);
        assert!(a.len() <= ASK.len());
        assert_eq!(read(&a), Some((5000, 2, PLAYERS as u8, 7)));
        assert!(read(&a[..15]).is_none() && read(&answer(0, 2, 7)).is_none() && read(&answer(5, 0, 7)).is_none() && read(&answer(5, 99, 7)).is_none());
        assert!(read(b"something else").is_none());
    }
    #[test]
    fn a_game_is_found_and_forgotten() {
        // the first port is taken, so the host goes to the next one
        let taken = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).unwrap().local_addr().unwrap().port();
        let _holds = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, taken)).unwrap();
        let mut b = Beacon::open(&[taken, 0]).unwrap();
        let mut s = Search::open(&[taken, b.udp.local_addr().unwrap().port()]).unwrap();
        // what is not the question gets no answer
        s.udp.send_to(b"hello", (Ipv4Addr::LOCALHOST, s.ports[1])).unwrap();
        let start = Instant::now();
        while s.games.is_empty() { assert!(start.elapsed().as_secs() < 5); s.turn(); b.turn(4321, 3); std::thread::sleep(Duration::from_millis(5)); }
        assert_eq!((s.games[0].at.port(), s.games[0].players, s.games.len()), (4321, 3, 1));
        for g in &mut s.games { g.heard -= Duration::from_secs(5); }
        s.asked = Some(Instant::now());
        s.turn();
        assert!(s.games.is_empty());
    }
}
