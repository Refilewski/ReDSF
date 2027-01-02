//! TCP supplies a return path before we reply and keeps connections distinct.
//! No DNS, accounts, port mapping or background network service.
//! Each peer has a single partial write. Drop new snapshots under backpressure.
use super::{blow::{self, Blow}, race::{Seen, State}, skills::{Ask, Say}, Car, History, Identity, Reader, Snapshot, LIMIT, MAX, PLAYERS};
use crate::math::*;
use std::{io::{self, Read, Write}, net::{SocketAddr, TcpListener, TcpStream}, time::{Duration, Instant}};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Endpoint { Host(SocketAddr), Join(SocketAddr) }

impl Endpoint {
    pub fn parse(args: &[String]) -> Result<Option<Self>, String> {
        let mut endpoint = None;
        for (i, flag) in args.iter().enumerate() {
            if !matches!(flag.as_str(), "--host" | "--join") { continue; }
            if endpoint.is_some() { return Err("choose one of --host or --join".into()); }
            let a = args.get(i + 1).and_then(|s| s.parse::<SocketAddr>().ok()).ok_or("expected numeric IP:PORT")?;
            if a.port() == 0 || a.ip().is_multicast() || matches!(a, SocketAddr::V4(v) if v.ip().is_broadcast()) ||
                flag == "--join" && a.ip().is_unspecified() { return Err("invalid game address".into()); }
            endpoint = Some(if flag == "--host" { Self::Host(a) } else { Self::Join(a) });
        }
        Ok(endpoint)
    }
}

type ResultOf<T> = Result<T, String>;
fn io_error(e: io::Error) -> String { format!("Network: {e}") }

pub(super) struct Budget { credit: f64, last: Instant, rate: f64 }
impl Budget {
    pub(super) fn new(rate: f64) -> Self { Self { credit: rate, last: Instant::now(), rate } }
    pub(super) fn take(&mut self, now: Instant) -> bool {
        self.credit = (self.credit + now.saturating_duration_since(self.last).as_secs_f64() * self.rate).min(self.rate);
        self.last = now;
        if self.credit < 1. { return false; }
        self.credit -= 1.;
        true
    }
}

#[derive(PartialEq)]
enum Stage { Hello, Playing, Refused }

struct Peer {
    tcp: TcpStream,
    slot: u8,
    stage: Stage,
    input: Box<[u8; MAX + 2]>,
    used: usize,
    output: Vec<u8>,
    sent: usize,
    rate: Budget,
    heard: Instant,
    history: History,
    latest: Option<Car>,
    /// What the host said last about the race, and when
    told: (u32, Option<State>),
    /// Blows that came and were not looked at yet
    blows: Vec<Blow>,
    often: Budget,
    /// Of a guest: what he asks for. Of the host: what he says
    asks: Vec<Ask>,
    says: Vec<Say>,
}
/// More is not kept for one who does not read
const HELD: usize = 4 * MAX;
impl Peer {
    fn new(tcp: TcpStream, slot: u8) -> ResultOf<Self> {
        tcp.set_nonblocking(true).map_err(io_error)?;
        tcp.set_nodelay(true).map_err(io_error)?;
        Ok(Self { tcp, slot, stage: Stage::Hello, input: Box::new([0; MAX + 2]), used: 0,
            output: Vec::with_capacity(MAX + 2), sent: 0, rate: Budget::new(120.), heard: Instant::now(),
            history: History::default(), latest: None, told: (0, None), blows: vec![], often: Budget::new(60.), asks: vec![], says: vec![] })
    }

    fn send(&mut self, data: &[u8]) -> ResultOf<()> {
        if self.output.is_empty() {
            if data.is_empty() || data.len() > MAX { return Err("invalid outgoing frame".into()); }
            self.output.extend((data.len() as u16).to_le_bytes());
            self.output.extend(data);
        }
        self.flush()
    }
    /// The same behind what still waits: for a message of which there is no newer one. Too much of it is left out
    fn queue(&mut self, data: &[u8]) -> ResultOf<()> {
        if data.is_empty() || data.len() > MAX { return Err("invalid outgoing frame".into()); }
        if self.output.len() + data.len() + 2 <= HELD {
            self.output.extend((data.len() as u16).to_le_bytes());
            self.output.extend(data);
        }
        self.flush()
    }

    fn flush(&mut self) -> ResultOf<()> {
        if self.output.is_empty() { return Ok(()); }
        match self.tcp.write(&self.output[self.sent..]) {
            Ok(0) => return Err("connection closed".into()),
            Ok(n) => self.sent += n,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Ok(()),
            Err(e) => return Err(io_error(e)),
        }
        if self.sent == self.output.len() { self.output.clear(); self.sent = 0; }
        Ok(())
    }

    fn receive(&mut self, now: Instant, ms: u32, id: &Identity, host: bool) -> ResultOf<()> {
        self.flush()?;
        if now.saturating_duration_since(self.heard) > Duration::from_secs(8) { return Err("connection timed out".into()); }
        if self.stage == Stage::Refused {
            return if self.output.is_empty() { Err("incompatible client".into()) } else { Ok(()) };
        }
        // Includes partial reads. A connection cannot occupy the whole game loop.
        for _ in 0..16 {
            let end = if self.used < 2 { 2 } else {
                let n = u16::from_le_bytes([self.input[0], self.input[1]]) as usize;
                if !(1..=MAX).contains(&n) { return Err("invalid frame length".into()); }
                n + 2
            };
            match self.tcp.read(&mut self.input[self.used..end]) {
                Ok(0) => return Err("connection closed".into()),
                Ok(n) => self.used += n,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(io_error(e)),
            }
            if end == 2 || self.used < end { continue; }
            self.used = 0;
            if !self.rate.take(now) { return Err("message rate exceeded".into()); }
            let body = &self.input[2..end];
            if self.stage == Stage::Hello {
                let (slot, other) = Identity::parse(body).ok_or("invalid game version or mod list")?;
                let diff = if host { other.differences(id) } else { id.differences(&other) };
                if host {
                    if slot != 0 { return Err("invalid join request".into()); }
                    self.send(&id.hello(if diff.is_empty() { self.slot } else { 0 }))?;
                    if !diff.is_empty() { self.stage = Stage::Refused; break; }
                } else {
                    if !diff.is_empty() { return Err(format!("Incompatible game: {}", diff.join(", "))); }
                    if slot == 0 { return Err("join refused".into()); }
                    self.slot = slot;
                }
                self.stage = Stage::Playing;
                self.heard = now;
            } else if body[0] == 3 {
                // only the host knows how the race stands
                if host { return Err("a guest told of a race".into()); }
                let (ms, state) = told(body).ok_or("invalid race")?;
                if ms >= self.told.0 { self.told = (ms, state); }
            } else if body[0] == 5 {
                if !host { return Err("the host asked a guest".into()); }
                let a = Ask::parse(body).ok_or("invalid wish")?;
                if self.often.take(now) && self.asks.len() < 16 { self.asks.push(a); }
            } else if matches!(body[0], 6 | 7) {
                if host { return Err("a guest gave an answer".into()); }
                let s = Say::parse(body).ok_or("invalid answer")?;
                if self.says.len() < 64 { self.says.push(s); }
            } else if body[0] == 4 {
                let b = Blow::parse(body).ok_or("invalid blow")?;
                if self.often.take(now) && self.blows.len() < 64 { self.blows.push(b); }
            } else {
                let snap = Snapshot::parse(body, if host { self.slot } else { 0 }).ok_or("invalid car update")?;
                let car = snap.cars[0];
                if self.history.push(snap, ms) {
                    self.latest = Some(car);
                    self.heard = now;
                }
            }
        }
        Ok(())
    }
}

/// The race as the host tells it: 3, his clock, the state
fn tells(ms: u32, state: Option<&State>) -> Vec<u8> {
    let mut b = vec![3];
    b.extend(ms.to_le_bytes());
    match state { Some(s) => s.write(&mut b), None => b.push(0) }
    b
}
fn told(b: &[u8]) -> Option<(u32, Option<State>)> {
    let mut r = Reader(b);
    if r.byte()? != 3 { return None; }
    let all = (r.word()?, State::read(&mut r)?);
    r.0.is_empty().then_some(all)
}

pub struct Room {
    listener: Option<TcpListener>,
    peers: Vec<Peer>,
    identity: Identity,
    admissions: Budget,
    start: Instant,
    next: u32,
    /// Set for a game on the local network: nobody else is let in
    pub near: bool,
    /// Of the host: what is played, told to all ten times a second
    pub race: Option<State>,
    tell: u32,
    /// For the own car; `other` is who struck it
    pub blows: Vec<Blow>,
}

impl Room {
    pub fn open(endpoint: Endpoint, identity: Identity) -> ResultOf<Self> {
        let mut peers = Vec::with_capacity(PLAYERS - 1);
        let listener = match endpoint {
            Endpoint::Host(a) => {
                let l = TcpListener::bind(a).map_err(io_error)?;
                l.set_nonblocking(true).map_err(io_error)?;
                Some(l)
            }
            Endpoint::Join(a) => {
                let s = TcpStream::connect_timeout(&a, Duration::from_secs(4)).map_err(io_error)?;
                let mut p = Peer::new(s, 0)?;
                p.send(&identity.hello(0))?;
                peers.push(p);
                None
            }
        };
        Ok(Self { listener, peers, identity, admissions: Budget::new(12.), start: Instant::now(), next: 0, near: false, race: None, tell: 0, blows: vec![] })
    }

    pub fn host(&self) -> bool { self.listener.is_some() }
    pub fn bound(&self) -> Option<SocketAddr> { self.listener.as_ref()?.local_addr().ok() }
    pub fn slot(&self) -> Option<u8> {
        if self.host() { Some(0) } else { self.peers.first().filter(|p| p.stage == Stage::Playing).map(|p| p.slot) }
    }
    pub fn connected(&self) -> usize { self.peers.iter().filter(|p| p.stage == Stage::Playing).count() }

    /// What the host told of the race. None: nothing is played
    /// The first number: when he said it
    pub fn told(&self) -> Option<(u32, &State)> { let t = &self.peers.first().filter(|_| !self.host())?.told; Some((t.0, t.1.as_ref()?)) }
    /// Where the host saw the guests last, by their numbers; 0 is his own and stays empty
    pub fn seen(&self) -> [Option<Seen>; PLAYERS] {
        let mut all = [None; PLAYERS];
        for p in self.peers.iter().filter(|p| p.stage == Stage::Playing) {
            all[p.slot as usize] = p.latest.map(|c| Seen { at: c.pos, car: c.drives as u32 });
        }
        all
    }
    /// Of the host: that guest's car as he told it last
    pub fn latest(&self, slot: u8) -> Option<Car> { self.peers.iter().find(|p| p.slot == slot && p.stage == Stage::Playing)?.latest }
    /// The own car struck another player's. An error means that the connection ends, which the next turn sees too
    pub fn strike(&mut self, b: Blow) {
        let Some(me) = self.slot().filter(|k| *k != b.other) else { return };
        let (to, b) = if self.host() { (b.other, Blow { other: me, ..b }) } else { (0, b) };
        // a guest has only the host
        if let Some(p) = self.peers.iter_mut().find(|p| p.stage == Stage::Playing && (me != 0 || p.slot == to)) { let _ = p.queue(&b.packet()); }
    }
    /// Of a guest: a wish for the host
    pub fn ask(&mut self, a: Ask) { if !self.host() { if let Some(p) = self.peers.iter_mut().find(|p| p.stage == Stage::Playing) { let _ = p.queue(&a.packet()); } } }
    /// Of the host: what the guests asked for, and who
    pub fn asked(&mut self) -> Vec<(u8, Ask)> { self.peers.iter_mut().filter(|p| p.stage == Stage::Playing).flat_map(|p| { let k = p.slot; p.asks.drain(..).map(move |a| (k, a)).collect::<Vec<_>>() }).collect() }
    /// Of the host: to that guest
    pub fn say(&mut self, to: u8, s: Say) { if self.host() { if let Some(p) = self.peers.iter_mut().find(|p| p.slot == to && p.stage == Stage::Playing) { let _ = p.queue(&s.packet()); } } }
    /// Of a guest: what the host said
    pub fn said(&mut self) -> Vec<Say> { self.peers.iter_mut().flat_map(|p| std::mem::take(&mut p.says)).collect() }
    /// The host hands blows on, when the two are near enough to each other. `own`: his own car
    fn share(&mut self, own: V3) {
        let mut all = vec![];
        for p in &mut self.peers { let from = p.slot; all.extend(p.blows.drain(..).map(|b| (from, b))); }
        if !self.host() { self.blows.extend(all.into_iter().map(|a| a.1)); return; }
        let at = |k: u8| if k == 0 { Some(own) } else { self.peers.iter().find(|p| p.slot == k)?.latest.map(|c| c.pos) };
        let all: Vec<_> = all.into_iter().filter(|(from, b)| *from != b.other
            && matches!((at(*from), at(b.other)), (Some(a), Some(c)) if len(sub(a, c)) < blow::NEAR)).collect();
        for (from, b) in all {
            let (to, b) = (b.other, Blow { other: from, ..b });
            if to == 0 { self.blows.push(b); }
            else if let Some(p) = self.peers.iter_mut().find(|p| p.slot == to && p.stage == Stage::Playing) { let _ = p.queue(&b.packet()); }
        }
    }

    fn accept(&mut self, now: Instant) -> ResultOf<()> {
        let Some(l) = &self.listener else { return Ok(()) };
        for _ in 0..4 {
            match l.accept() {
                Ok((s, from)) => {
                    if self.near && !super::lan::local(from.ip()) { continue; }
                    if !self.admissions.take(now) { break; }
                    if let Some(slot) = (1..PLAYERS as u8).find(|k| self.peers.iter().all(|p| p.slot != *k)) {
                        if let Ok(p) = Peer::new(s, slot) { self.peers.push(p); }
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == io::ErrorKind::ConnectionAborted => continue,
                Err(e) => return Err(io_error(e)),
            }
        }
        Ok(())
    }

    /// The caller provides one local player and optionally the host's traffic.
    /// Returned cars never include the local player. Send at most 20 updates/s.
    pub fn turn(&mut self, mut own: Car, traffic: &[Car]) -> ResultOf<Vec<Car>> {
        let now = Instant::now();
        let ms = u32::try_from(self.start.elapsed().as_millis()).map_err(|_| "session expired")?;
        let joining = self.slot().is_none();
        self.accept(now)?;
        let host = self.host();
        let mut i = 0;
        while i < self.peers.len() {
            if let Err(e) = self.peers[i].receive(now, ms, &self.identity, host) {
                if !host { return Err(e); }
                self.peers.swap_remove(i);
            } else { i += 1; }
        }
        self.share(own.pos);
        let Some(slot) = self.slot() else { return Ok(vec![]) };
        if host && ms >= self.tell {
            self.tell = ms.saturating_add(100);
            let b = tells(ms, self.race.as_ref());
            // who cannot be reached is found out below
            for p in self.peers.iter_mut().filter(|p| p.stage == Stage::Playing) { let _ = p.send(&b); }
        }
        // Give the caller one turn to place a newly assigned guest.
        if !joining && ms >= self.next {
            self.next = ms.saturating_add(50);
            own.id = slot as u32;
            let mut cars = vec![own];
            if host {
                cars.extend(self.peers.iter().filter_map(|p| p.latest));
                cars.extend(traffic.iter().take(LIMIT - cars.len()).copied());
            }
            let data = Snapshot { ms, cars }.packet().ok_or("cannot send game state")?;
            if Snapshot::parse(&data, slot).is_none() { return Err("invalid local car state".into()); }
            let mut i = 0;
            while i < self.peers.len() {
                let p = &mut self.peers[i];
                if p.stage == Stage::Playing {
                    if let Err(e) = p.send(&data) {
                        if !host { return Err(e); }
                        self.peers.swap_remove(i);
                        continue;
                    }
                }
                i += 1;
            }
        }
        Ok(self.peers.iter().flat_map(|p| p.history.sample(ms)).filter(|c| c.id != slot as u32).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_explicit_endpoints() {
        let read = |s: &str| Endpoint::parse(&s.split_whitespace().map(str::to_owned).collect::<Vec<_>>());
        assert_eq!(read("--go").unwrap(), None);
        for bad in ["--join", "--join host:10", "--join 0.0.0.0:5", "--host 127.0.0.1:0",
            "--host 127.0.0.1:1 --join 127.0.0.1:2", "--join 224.1.1.1:3000"] { assert!(read(bad).is_err()); }
        assert!(read("--join [::1]:4000").unwrap().is_some());
        let mut budget = Budget::new(5.);
        let now = Instant::now();
        for _ in 0..5 { assert!(budget.take(now)); }
        assert!(!budget.take(now));
        assert!(budget.take(now + Duration::from_millis(210)));
    }
}
